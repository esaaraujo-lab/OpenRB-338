//! The standalone fit (ROADMAP §5.11, task-339): a tall window keeps the panel's
//! proportions instead of stretching it, through the same `App::show` the web page
//! and the standalone share. The fit is uniform (`View::fit_size`): one scale on
//! both axes, the panel centered, the desk filling the rest above and below —
//! the instruments never deform, at any window shape. This file proves it: a
//! click on a row's control lands where the base layout says, in both skins,
//! on a tall window and on a tall phone.

use std::sync::Arc;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, View};
use orb_ui::model::Panel;
use orb_ui::skin::Skin;

/// A tall window: the panel is 624 wide, the window 1315 high (twice the
/// modern panel's 740, less the transport and the top strip).
const TALL: Vec2 = Vec2::new(624.0, 1315.0);

/// A tall phone window: 390 x 844, about 19.5:9.
const PHONE: Vec2 = Vec2::new(390.0, 844.0);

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

    /// The screen point of `p`, a point of the panel's pixels: the panel keeps
    /// its base size at any window height, so the mapping follows the base
    /// layout's uniform fit.
    fn at(&self, p: Pos2) -> Pos2 {
        let size = self.app.skin().layout().size;
        let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, self.size), 1.0, size);
        Pos2::new(
            view.origin.x + p.x * view.scale,
            view.origin.y + p.y * view.scale,
        )
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        let at = self.at(p);
        self.frame(vec![Event::PointerMoved(at)]);
    }

    fn button(&mut self, pressed: bool) {
        let pos = self.at(self.pos);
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
}

/// The 909's first step of its current instrument: 0 off, 1 on.
fn step909(h: &Harness) -> u8 {
    h.app.panel.steps909[h.app.panel.inst909][0]
}

fn center(skin: &dyn Skin, id: &str) -> Pos2 {
    let c = skin.layout().control(id).unwrap();
    Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
}

/// A tall window keeps the modern panel's proportions: the fit is uniform
/// (scale 1.0, the 624 x 740 panel centered with the desk above and below)
/// and the 909's first step toggles at its base place.
#[test]
fn a_tall_window_keeps_the_modern_panel() {
    let modern = orb_ui::skin::svg::modern();
    let size = modern.layout().size;
    assert_eq!(size, Vec2::new(624.0, 740.0));
    let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, TALL), 1.0, size);
    assert_eq!(view.scale, 1.0);
    assert_eq!(view.origin.x, 0.0);
    // centered: (1315 - 740) / 2 = 287.5, snapped to whole pixels
    assert!((view.origin.y - 287.5).abs() <= 0.5);
    let mut h = Harness::new(None, TALL);
    let base = center(&*modern, "tr909.step1");
    let other = center(&*modern, "tr808.step1");
    assert_ne!(base, other);
    assert_eq!(step909(&h), 0);
    // another row's step is not the 909's: no 909 step toggles there
    h.click_at(other);
    assert_eq!(step909(&h), 0);
    // the base place cycles the step (a plain click goes 0 -> 1 -> 2 -> 0)
    h.click_at(base);
    assert_eq!(step909(&h), 1);
    h.click_at(base);
    assert_eq!(step909(&h), 2);
    h.click_at(base);
    assert_eq!(step909(&h), 0);
}

/// A tall phone window fits the panel uniformly: the width binds (390 / 624),
/// the same scale on both axes, the panel centered with the desk above and
/// below, and the 909's first step toggles at its base place.
#[test]
fn a_tall_phone_window_fits_the_panel_uniformly() {
    let modern = orb_ui::skin::svg::modern();
    let size = modern.layout().size;
    let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, PHONE), 1.0, size);
    assert!((view.scale - 390.0 / 624.0).abs() < 1e-6);
    assert_eq!(view.origin.x, 0.0);
    // centered: (844 - 740 * 0.625) / 2 = 190.75, snapped to whole pixels
    assert!((view.origin.y - (844.0 - 740.0 * view.scale) / 2.0).abs() <= 0.5);
    let mut h = Harness::new(None, PHONE);
    let base = center(&*modern, "tr909.step1");
    assert_eq!(step909(&h), 0);
    h.click_at(base);
    assert_eq!(step909(&h), 1);
    h.click_at(base);
    assert_eq!(step909(&h), 2);
    h.click_at(base);
    assert_eq!(step909(&h), 0);
}

/// A tall window keeps the classic panel too: the 909's first step stays at
/// its base place, and a click there toggles it.
#[test]
fn a_tall_window_keeps_the_classic_panel() {
    let classic = orb_ui::skin::svg::classic();
    let size = classic.layout().size;
    let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, TALL), 1.0, size);
    assert_eq!(view.scale, 1.0);
    assert_eq!(view.origin, Pos2::new(0.0, (1315.0 - size.y) / 2.0));
    let mut h = Harness::new(Some(classic.clone()), TALL);
    let base = center(&*classic, "tr909.step1");
    assert_eq!(step909(&h), 0);
    h.click_at(base);
    assert_eq!(step909(&h), 1);
    h.click_at(base);
    assert_eq!(step909(&h), 2);
    h.click_at(base);
    assert_eq!(step909(&h), 0);
}
