//! The standalone fit (ROADMAP §5.11, task-339): a tall window stretches the
//! panel's rows instead of letterboxing, through the same `App::show` the web page
//! and the standalone share. The skin-level stretch is `skin.rs`'s
//! `the_tall_panel_grows_its_rows`; this file proves the stretched hit areas: a
//! click on a row's control lands where the stretched layout says, not where the
//! base layout says. The classic skin never stretches, so its controls stay where
//! the base layout says at any height.

use std::sync::Arc;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, View};
use orb_ui::model::Panel;
use orb_ui::skin::Skin;

/// A tall phone window: the panel is 624 wide, the window 1315 high (twice the
/// modern panel's 740, less the transport and the top strip).
const TALL: Vec2 = Vec2::new(624.0, 1315.0);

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

    /// The screen point of `p`, a point of the panel's pixels: the app stretches
    /// the skin when the window is taller than the panel ([`View::fit_size`] of the
    /// stretched layout), so the mapping follows the stretched size, or the base
    /// size when the skin does not stretch (the classic).
    fn at(&self, p: Pos2) -> Pos2 {
        let skin = self.app.skin();
        let size = skin
            .stretched(self.size.y)
            .map(|s| s.layout().size)
            .unwrap_or_else(|| skin.layout().size);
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

/// A tall window stretches the modern panel's rows: the 909's first step is at its
/// stretched place, and a click there toggles it, while a click at its base place
/// does not.
#[test]
fn a_tall_window_stretches_the_modern_panel() {
    let modern = orb_ui::skin::svg::modern();
    let tall = modern.stretched(TALL.y).expect("the modern skin stretches");
    let mut h = Harness::new(None, TALL);
    let base = center(&*modern, "tr909.step1");
    let grown = center(&*tall, "tr909.step1");
    assert_ne!(base, grown);
    assert_eq!(step909(&h), 0);
    // the base place is inside the stretched 808 row: no 909 step toggles there
    h.click_at(base);
    assert_eq!(step909(&h), 0);
    // the stretched place cycles the step (a plain click goes 0 -> 1 -> 2 -> 0)
    h.click_at(grown);
    assert_eq!(step909(&h), 1);
    h.click_at(grown);
    assert_eq!(step909(&h), 2);
    h.click_at(grown);
    assert_eq!(step909(&h), 0);
}

/// A tall window does not stretch the classic panel: the 909's first step stays at
/// its base place, and a click there toggles it.
#[test]
fn a_tall_window_keeps_the_classic_panel() {
    let classic = orb_ui::skin::svg::classic();
    assert!(classic.stretched(TALL.y).is_none());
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
