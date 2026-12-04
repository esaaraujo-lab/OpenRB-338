//! The landscape mode (Elton, 2026-12-04): a phone turned sideways pages the
//! modern rack, one module per screen (the header plus the row), and a vertical
//! swipe or the wheel changes the module. The classic skin never pages, and
//! neither does a portrait window nor a desktop browser. The skin-level page
//! is `skin.rs`'s `the_page_is_the_header_plus_one_row`; this file proves the
//! behavior through the same `App::show` the web page runs.

use std::sync::Arc;

use eframe::egui::{
    self, Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect,
    TouchPhase, Vec2,
};
use orb_ui::app::{App, View, tall_height};
use orb_ui::model::Panel;
use orb_ui::skin::Skin;

/// A landscape phone window: 960 x 432 points.
const LANDSCAPE: Vec2 = Vec2::new(960.0, 432.0);
/// A portrait phone window.
const PORTRAIT: Vec2 = Vec2::new(432.0, 960.0);
/// The page: the header (165) plus one row (115).
const PAGE: Vec2 = Vec2::new(624.0, 280.0);
/// A row's height.
const ROW_H: f32 = 115.0;

struct Harness {
    ctx: egui::Context,
    app: App,
    size: Vec2,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new(skin: Option<Arc<dyn Skin>>, size: Vec2) -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = App::new(Panel::new(), None);
        if let Some(s) = skin {
            app.set_skin(s);
        }
        let mut h = Self {
            ctx,
            app,
            size,
            time: 0.0,
            pos: Pos2::ZERO,
        };
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, mut events: Vec<Event>) {
        self.time += 0.016;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// The screen point of `p`, a point of the rack's panel pixels: the app stretches the skin when
    /// the window is taller than the panel, so the mapping follows the stretched size — the
    /// stretched height is the panel's tall height for the window, not the window's height (a
    /// portrait phone 432 wide stretches the 624-wide panel to 1387 high) — or the base size
    /// when the skin does not stretch (the classic).
    fn at_rack(&self, p: Pos2) -> Pos2 {
        let skin = self.app.skin();
        let size = skin
            .stretched(tall_height(self.size, skin.layout().size))
            .map(|s| s.layout().size)
            .unwrap_or_else(|| skin.layout().size);
        let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, self.size), 1.0, size);
        Pos2::new(
            view.origin.x + p.x * view.scale,
            view.origin.y + p.y * view.scale,
        )
    }

    /// The screen point of `p`, a point of the page's pixels (the header plus
    /// one row).
    fn at_page(&self, p: Pos2) -> Pos2 {
        let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, self.size), 1.0, PAGE);
        Pos2::new(
            view.origin.x + p.x * view.scale,
            view.origin.y + p.y * view.scale,
        )
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        self.frame(vec![Event::PointerMoved(p)]);
    }

    fn button(&mut self, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos: self.pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click_at(&mut self, p: Pos2) {
        self.move_to(p);
        self.button(true);
        self.button(false);
    }

    fn wheel(&mut self, dy: f32) {
        self.frame(vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: Vec2::new(0.0, dy),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        }]);
    }

    /// A swipe up on the page's wood cheek (no control there): the next module.
    fn swipe_up(&mut self) {
        self.move_to(self.at_page(Pos2::new(8.0, 200.0)));
        self.button(true);
        self.move_to(self.at_page(Pos2::new(8.0, 140.0)));
        self.button(false);
    }
}

/// The 909's first step of its current instrument: 0 off, 1 on.
fn step909(h: &Harness) -> u8 {
    h.app.panel.steps909[h.app.panel.inst909][0]
}

fn center(skin: &dyn Skin, id: &str) -> Pos2 {
    let c = skin.layout().control(id).unwrap();
    Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
}

/// The row a control's section belongs to (the skin's `row_of_section`): the
/// header's controls have none.
fn row_of(id: &str) -> Option<usize> {
    match id.split('.').next().unwrap_or("") {
        "pattern1" | "focus1" | "tb303_1" => Some(0),
        "pattern2" | "focus2" | "tb303_2" => Some(1),
        "pattern3" | "focus3" | "tr808" => Some(2),
        "pattern4" | "focus4" | "tr909" => Some(3),
        "ondamoler" | "mixer5" | "s3m_pcf" | "s3m_delay" => Some(4),
        _ => None,
    }
}

/// The page point of a control: the header's controls stay put, a row's move
/// up with the page's row.
fn page_point(skin: &dyn Skin, id: &str, row: usize) -> Pos2 {
    let p = center(skin, id);
    match row_of(id) {
        Some(r) if r == row => Pos2::new(p.x, p.y - ROW_H * row as f32),
        _ => p,
    }
}

/// A landscape phone pages the modern rack: the page fills the screen, the
/// 909's step is not at its rack place on the first page, and after three
/// swipes up it is at its page place and a click there toggles it.
#[test]
fn a_landscape_phone_pages_the_modern_rack() {
    let modern = orb_ui::skin::svg::modern();
    let mut h = Harness::new(None, LANDSCAPE);
    h.app.web_mobile = true;
    h.frame(vec![]);
    assert_eq!(h.app.page, Some(0));
    // the page fills the screen (the header plus one row is the phone's aspect,
    // to a pixel of rounding: 624x280 is 2.23, the phone 2.22, so the fit
    // leaves at most a 1 px rounding offset, no black bar)
    let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, LANDSCAPE), 1.0, PAGE);
    assert!(view.origin.x.abs() <= 1.0 && view.origin.y.abs() <= 1.0);
    assert!((view.scale * PAGE.x - LANDSCAPE.x).abs() < 1.0);
    assert!((view.scale * PAGE.y - LANDSCAPE.y).abs() < 2.0);
    // the rack's place of the 909's step is not the step on the first page
    let rack = center(&*modern, "tr909.step1");
    assert_eq!(step909(&h), 0);
    h.click_at(h.at_rack(rack));
    assert_eq!(step909(&h), 0);
    // three swipes up: the 909's page
    h.swipe_up();
    assert_eq!(h.app.page, Some(1));
    h.swipe_up();
    assert_eq!(h.app.page, Some(2));
    h.swipe_up();
    assert_eq!(h.app.page, Some(3));
    // the page place cycles the step
    let page = page_point(&*modern, "tr909.step1", 3);
    h.click_at(h.at_page(page));
    assert_eq!(step909(&h), 1);
    h.click_at(h.at_page(page));
    assert_eq!(step909(&h), 2);
    h.click_at(h.at_page(page));
    assert_eq!(step909(&h), 0);
}

/// The header stays on every page: the tempo button works on the 808's page.
#[test]
fn the_header_stays_on_every_page() {
    let modern = orb_ui::skin::svg::modern();
    let mut h = Harness::new(None, LANDSCAPE);
    h.app.web_mobile = true;
    h.frame(vec![]);
    h.swipe_up();
    h.swipe_up();
    assert_eq!(h.app.page, Some(2));
    assert_eq!(h.app.panel.transport.tempo, 140_000);
    let tempo = page_point(&*modern, "transport.tempo_up", 2);
    h.click_at(h.at_page(tempo));
    assert_ne!(h.app.panel.transport.tempo, 140_000);
}

/// The wheel steps one page per gesture: one notch down goes to the next
/// module, one notch up comes back, and the tail steps no further.
#[test]
fn the_wheel_steps_one_page_per_gesture() {
    let mut h = Harness::new(None, LANDSCAPE);
    h.app.web_mobile = true;
    h.frame(vec![]);
    assert_eq!(h.app.page, Some(0));
    h.wheel(-60.0);
    // the wheel's tail settles over a few frames: one notch steps once
    for _ in 0..15 {
        h.frame(vec![]);
    }
    assert_eq!(h.app.page, Some(1));
    h.wheel(60.0);
    for _ in 0..15 {
        h.frame(vec![]);
    }
    assert_eq!(h.app.page, Some(0));
}

/// A landscape desktop browser keeps the rack: the 909's step is at its rack
/// place and no page opens.
#[test]
fn a_landscape_desktop_keeps_the_rack() {
    let modern = orb_ui::skin::svg::modern();
    let mut h = Harness::new(None, LANDSCAPE);
    assert_eq!(step909(&h), 0);
    let rack = center(&*modern, "tr909.step1");
    h.click_at(h.at_rack(rack));
    assert_eq!(step909(&h), 1);
    assert_eq!(h.app.page, None);
}

/// A portrait phone keeps the rack: the 909's step is at its stretched place
/// and no page opens.
#[test]
fn a_portrait_phone_keeps_the_rack() {
    let modern = orb_ui::skin::svg::modern();
    let tall = modern
        .stretched(tall_height(PORTRAIT, modern.layout().size))
        .expect("the modern skin stretches");
    let mut h = Harness::new(None, PORTRAIT);
    h.app.web_mobile = true;
    h.frame(vec![]);
    assert_eq!(step909(&h), 0);
    let rack = center(&*tall, "tr909.step1");
    h.click_at(h.at_rack(rack));
    assert_eq!(step909(&h), 1);
    assert_eq!(h.app.page, None);
}

/// The classic skin never pages in landscape: the 909's step is at its rack
/// place and no page opens.
#[test]
fn the_classic_skin_never_pages_in_landscape() {
    let classic = orb_ui::skin::svg::classic();
    let mut h = Harness::new(Some(classic.clone()), LANDSCAPE);
    h.app.web_mobile = true;
    h.frame(vec![]);
    assert!(classic.page(0).is_none());
    assert_eq!(step909(&h), 0);
    let rack = center(&*classic, "tr909.step1");
    h.click_at(h.at_rack(rack));
    assert_eq!(step909(&h), 1);
    assert_eq!(h.app.page, None);
}
