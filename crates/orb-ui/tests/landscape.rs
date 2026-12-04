//! The landscape mode (Elton 2026-12-04): a phone turned sideways shows one
//! module per screen, the row filling the area like a fullscreen video, and a
//! vertical swipe shows the next module. This file proves the stretched hit
//! areas and the swipe: a click on the shown row's control lands where the
//! stretched layout says, and a swipe on empty space moves to the next row.
//! The focus mode is separate: it stays on its row alone, with no swipe.

use std::sync::Arc;

use eframe::egui::{
    self, Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect,
    TouchPhase, Vec2,
};
use orb_ui::app::{App, View};
use orb_ui::model::Panel;
use orb_ui::skin::{Layout, Skin};

/// A landscape phone window: 844 wide, 390 high.
const LANDSCAPE: Vec2 = Vec2::new(844.0, 390.0);
/// A portrait phone window, for the rack's control test.
const PORTRAIT: Vec2 = Vec2::new(390.0, 844.0);

struct Harness {
    ctx: egui::Context,
    app: App,
    size: Vec2,
    landscape: bool,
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
        // the landscape mode engages when the area is wider than the panel's aspect
        let landscape = size.x / size.y > 624.0 / 625.0;
        let mut h = Self {
            ctx,
            app,
            size,
            landscape,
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

    /// The screen point of `p`, a point of the shown row's base layout: the row
    /// is stretched to the area's height at the width's scale, so the mapping
    /// follows the stretch, not the base layout.
    fn at(&self, p: Pos2) -> Pos2 {
        let row = self.app.landscape_row;
        let row_skin = self
            .app
            .skin()
            .focused(row)
            .expect("the landscape row focuses");
        let size = row_skin.layout().size;
        let scale = self.size.x / size.x;
        let k = (self.size.y / scale) / size.y;
        Pos2::new(p.x * scale, p.y * k * scale)
    }

    /// The screen point of `p`, a point of the whole rack's layout (the portrait
    /// window, where the rack shows).
    fn rack_at(&self, p: Pos2) -> Pos2 {
        let size = self.app.skin().layout().size;
        let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, self.size), 1.0, size);
        Pos2::new(
            view.origin.x + p.x * view.scale,
            view.origin.y + p.y * view.scale,
        )
    }

    fn map(&self, p: Pos2) -> Pos2 {
        if self.landscape {
            self.at(p)
        } else {
            self.rack_at(p)
        }
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        let at = self.map(p);
        self.frame(vec![Event::PointerMoved(at)]);
    }

    fn button(&mut self, pressed: bool) {
        let pos = self.map(self.pos);
        self.frame(vec![Event::PointerButton {
            pos,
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

    /// The screen point of `p` without the row's vertical stretch: a click there
    /// hits what the base layout has at that place, not the stretched step.
    fn raw_at(&self, p: Pos2) -> Pos2 {
        let row = self.app.landscape_row;
        let row_skin = self
            .app
            .skin()
            .focused(row)
            .expect("the landscape row focuses");
        let scale = self.size.x / row_skin.layout().size.x;
        Pos2::new(p.x * scale, p.y * scale)
    }

    /// A click at `p`'s unstretched place (the base layout's place, not the
    /// stretched one).
    fn click_raw_at(&mut self, p: Pos2) {
        let at = self.raw_at(p);
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    /// A vertical swipe from `p`, `dy` panel units (negative: up; 30 units is
    /// about 100 screen points, past the 48-point threshold).
    fn swipe(&mut self, p: Pos2, dy: f32) {
        self.move_to(p);
        self.button(true);
        self.move_to(Pos2::new(p.x, p.y + dy));
        self.button(false);
    }

    /// The wheel, one notch (negative `dy`: the content moves up, next row).
    fn wheel(&mut self, dy: f32) {
        self.frame(vec![Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: Vec2::new(0.0, dy),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        }]);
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

/// A point of the row's layout on no control, strip or select: a swipe starts
/// there, never on a control.
fn empty_point(layout: &Layout) -> Pos2 {
    let mut x = 0.0;
    while x < layout.size.x {
        let mut y = 0.0;
        while y < layout.size.y {
            let p = Pos2::new(x, y);
            let on = layout.controls.iter().any(|c| c.contains(p))
                || layout.strips.iter().any(|c| c.contains(p))
                || layout.selects.iter().any(|c| c.contains(p));
            if !on {
                return p;
            }
            y += 4.0;
        }
        x += 4.0;
    }
    panic!("no empty point in the row")
}

fn row_layout(h: &Harness) -> Arc<dyn Skin> {
    h.app
        .skin()
        .focused(h.app.landscape_row)
        .expect("the landscape row focuses")
}

/// A landscape classic shows one module fullscreen: the 909's first step is at
/// its stretched place, and a click there toggles it, while a click at its base
/// place does not.
#[test]
fn a_landscape_classic_shows_one_module_fullscreen() {
    let classic = orb_ui::skin::svg::classic();
    let mut h = Harness::new(Some(classic.clone()), LANDSCAPE);
    assert_eq!(h.app.landscape_row, 0);
    // three swipes up reach the 909, the last row
    for _ in 0..3 {
        let empty = empty_point(row_layout(&h).layout());
        h.swipe(empty, -30.0);
    }
    assert_eq!(h.app.landscape_row, 3);
    let row = row_layout(&h);
    let base = center(&*row, "tr909.step1");
    assert_eq!(step909(&h), 0);
    // the base place, without the stretch, is inside the stretched knobs: no
    // 909 step toggles there (the hit areas follow the stretch, not the base)
    h.click_raw_at(base);
    assert_eq!(step909(&h), 0);
    // the stretched place is the base point mapped through the stretch: a click
    // there cycles the step (a plain click goes 0 -> 1 -> 2 -> 0)
    h.click_at(base);
    assert_eq!(step909(&h), 1);
    h.click_at(base);
    assert_eq!(step909(&h), 2);
    h.click_at(base);
    assert_eq!(step909(&h), 0);
}

/// A landscape swipe moves to the next row (up) or the previous one (down),
/// and stops at the ends; a tap switches nothing.
#[test]
fn a_landscape_swipe_moves_between_rows() {
    let classic = orb_ui::skin::svg::classic();
    let mut h = Harness::new(Some(classic.clone()), LANDSCAPE);
    assert_eq!(h.app.landscape_row, 0);
    for _ in 0..3 {
        let empty = empty_point(row_layout(&h).layout());
        h.swipe(empty, -30.0);
    }
    assert_eq!(h.app.landscape_row, 3);
    // the last row: another swipe up stays
    let empty = empty_point(row_layout(&h).layout());
    h.swipe(empty, -30.0);
    assert_eq!(h.app.landscape_row, 3);
    for _ in 0..3 {
        let empty = empty_point(row_layout(&h).layout());
        h.swipe(empty, 30.0);
    }
    assert_eq!(h.app.landscape_row, 0);
    // the first row: another swipe down stays
    let empty = empty_point(row_layout(&h).layout());
    h.swipe(empty, 30.0);
    assert_eq!(h.app.landscape_row, 0);
    // a tap on empty space switches nothing
    h.click_at(empty);
    assert_eq!(h.app.landscape_row, 0);
}

/// The wheel moves between rows, one per notch.
#[test]
fn a_landscape_wheel_moves_between_rows() {
    let classic = orb_ui::skin::svg::classic();
    let mut h = Harness::new(Some(classic.clone()), LANDSCAPE);
    h.wheel(-50.0);
    assert_eq!(h.app.landscape_row, 1);
    h.wheel(-50.0);
    assert_eq!(h.app.landscape_row, 2);
    h.wheel(50.0);
    assert_eq!(h.app.landscape_row, 1);
    h.wheel(50.0);
    assert_eq!(h.app.landscape_row, 0);
    h.wheel(50.0);
    assert_eq!(h.app.landscape_row, 0);
}

/// A swipe that starts on a control is the control's drag, never a row switch:
/// dragging up from the 909's first step toggles it and stays on its row.
#[test]
fn a_swipe_from_a_control_is_the_controls_drag() {
    let classic = orb_ui::skin::svg::classic();
    let mut h = Harness::new(Some(classic.clone()), LANDSCAPE);
    for _ in 0..3 {
        let empty = empty_point(row_layout(&h).layout());
        h.swipe(empty, -30.0);
    }
    assert_eq!(h.app.landscape_row, 3);
    assert_eq!(step909(&h), 0);
    let step = center(&*row_layout(&h), "tr909.step1");
    h.swipe(step, -30.0);
    assert_eq!(h.app.landscape_row, 3);
    assert_eq!(step909(&h), 1);
}

/// A portrait classic shows the rack: the 909's first step is at its base place
/// and a click there toggles it.
#[test]
fn a_portrait_classic_shows_the_rack() {
    let classic = orb_ui::skin::svg::classic();
    let mut h = Harness::new(Some(classic.clone()), PORTRAIT);
    assert_eq!(h.app.landscape_row, 0);
    let base = center(&*classic, "tr909.step1");
    assert_eq!(step909(&h), 0);
    h.click_at(base);
    assert_eq!(step909(&h), 1);
}
