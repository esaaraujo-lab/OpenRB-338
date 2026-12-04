//! The modular rack's collapse (Module 5, Passo 3): a right-click menu item
//! turns a fixed row or a module into its 24 px bar, and the bar's button (or
//! the menu's Expand) turns it back. Session-only: it never marks the song
//! modified, and a new song starts expanded. Both skins collapse
//! (web-classic-wide).

#![cfg(feature = "rack-modular")]

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_engine::rack::ModuleKind;
use orb_ui::app::{App, View};
use orb_ui::layout;
use orb_ui::menu::Cmd;
use orb_ui::model::Panel;
use orb_ui::settings::Theme;
use orb_ui::skin::Skin;

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            time: 0.0,
            pos: Pos2::ZERO,
        };
        h.frame(vec![]);
        h
    }

    /// A frame with the window sized to the skin showing now, so the panel stays
    /// 1:1 as the rack grows (a taller skin needs a taller window).
    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.016;
        let mut events = events;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let size = self.app.skin_size();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// The theme, applied: two frames, so the window resizes to the new skin
    /// before any click (the first frame applies the theme, the second sizes
    /// the window to it).
    fn set_theme(&mut self, theme: Theme) {
        self.app.command(Cmd::SetTheme(theme));
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// The center of a control of the base table, panel pixels = points.
    fn center(id: &str) -> Pos2 {
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
    }

    /// The center of a control of the skin showing now (the runtime layout, so
    /// it follows the `+` button when the rack grows and the bars when it shrinks).
    fn skin_center(&self, id: &str) -> Pos2 {
        let r = self.app.skin_control_rect(id).unwrap();
        r.center()
    }

    /// A point in the fixed row `row`'s free right margin: inside its focus
    /// area (so the menu targets the row), on no control (so the menu opens).
    fn row_menu_point(&self, row: usize) -> Pos2 {
        let r = self
            .app
            .skin()
            .layout()
            .rows
            .iter()
            .find(|r| r.row() == Some(row))
            .unwrap();
        Pos2::new(490.0, r.y + r.h / 2.0)
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        self.frame(vec![Event::PointerMoved(p)]);
    }

    fn down(&mut self, button: PointerButton) {
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn up(&mut self, button: PointerButton) {
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click_at(&mut self, p: Pos2) {
        self.move_to(p);
        self.down(PointerButton::Primary);
        self.up(PointerButton::Primary);
    }

    fn secondary_click_at(&mut self, p: Pos2) {
        self.move_to(p);
        self.down(PointerButton::Secondary);
        self.up(PointerButton::Secondary);
    }

    /// A fixed row's menu, opened by a right-click on its free right margin.
    fn open_fixed_menu(&mut self, row: usize) {
        let p = self.row_menu_point(row);
        self.secondary_click_at(p);
        self.frame(vec![]);
    }

    /// A module band's menu, opened by a right-click on its free right margin
    /// (a band is found by its y alone, so any x in the rack does).
    fn open_band_menu(&mut self, y: f32) {
        self.secondary_click_at(Pos2::new(490.0, y));
        self.frame(vec![]);
    }

    /// A menu item's rect, where the menu drew it last.
    fn menu_hit(&self, label: &str) -> Rect {
        self.app
            .rack_menu_hit(label)
            .unwrap_or_else(|| panic!("no menu item {label}"))
    }

    fn click_menu_item(&mut self, label: &str) {
        let p = self.menu_hit(label).center();
        self.click_at(p);
        self.frame(vec![]);
    }

    /// The panel's live height.
    fn height(&self) -> f32 {
        self.app.skin_size().y
    }
}

/// Collapsing the first 303 hides its controls, shows its bar, moves the rows
/// below up by 91, and leaves the song unmodified; the bar's button expands
/// it back, and so does the menu's Expand.
#[test]
fn collapse_a_fixed_row_hides_its_controls_and_expands_back() {
    let mut h = Harness::new();
    assert_eq!(h.height(), 740.0);
    let cutoff = h.app.panel.knob("tb303_1.cutoff");
    let cutoff2 = h.app.panel.knob("tb303_2.cutoff");
    let below = Harness::center("tb303_2.cutoff");

    h.open_fixed_menu(0);
    h.click_menu_item("Collapse");
    assert_eq!(h.height(), 649.0);
    assert!(h.app.skin_control_rect("tb303_1.cutoff").is_none());
    assert!(h.app.skin_control_rect("tb303_1.collapse").is_some());
    assert!(h.app.skin_control_rect("tb303_1.level").is_some());
    assert!(h.app.skin_control_rect("tb303_1.index").is_some());
    assert_eq!(h.app.panel.display("tb303_1.index"), Some(1));
    assert_eq!(
        h.app.panel.display("tb303_1.level"),
        Some(h.app.panel.fader("mixer1.level"))
    );
    // the rows below moved up by one bar's worth (115 - 24)
    assert_eq!(h.skin_center("tb303_2.cutoff").y, below.y - 91.0);
    // a click where the knob was reaches nothing of the collapsed row: the
    // click lands on the row below's knob, and a click does not drag it
    h.click_at(Harness::center("tb303_1.cutoff"));
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), cutoff);
    assert_eq!(h.app.panel.knob("tb303_2.cutoff"), cutoff2);
    assert!(!h.app.doc.modified);

    // the bar's button expands it back
    h.click_at(h.skin_center("tb303_1.collapse"));
    h.frame(vec![]);
    assert_eq!(h.height(), 740.0);
    assert!(h.app.skin_control_rect("tb303_1.cutoff").is_some());

    // and so does the menu's Expand, from the bar's own menu
    h.open_fixed_menu(0);
    h.click_menu_item("Collapse");
    assert_eq!(h.height(), 649.0);
    h.open_fixed_menu(0);
    h.click_menu_item("Expand");
    assert_eq!(h.height(), 740.0);
    assert!(h.app.skin_control_rect("tb303_1.cutoff").is_some());
}

/// Collapsing a module band shrinks it to its bar and moves the `+` button to
/// the end of the rack; the band's bar carries its index, not a level (a module
/// has no mixer channel yet).
#[test]
fn collapse_a_module_band_moves_the_plus_button() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tb303));
    h.frame(vec![]);
    assert_eq!(h.height(), 855.0);
    assert_eq!(h.skin_center("rack.add"), Pos2::new(567.0, 797.0));

    h.open_band_menu(797.0);
    h.click_menu_item("Collapse");
    assert_eq!(h.height(), 764.0);
    assert!(h.app.skin_control_rect("tb303_3.cutoff").is_none());
    assert!(h.app.skin_control_rect("tb303_3.collapse").is_some());
    assert!(h.app.skin_control_rect("tb303_3.index").is_some());
    assert_eq!(h.app.panel.display("tb303_3.index"), Some(3));
    assert!(h.app.skin_control_rect("tb303_3.level").is_none());
    assert_eq!(h.skin_center("rack.add"), Pos2::new(567.0, 752.0));

    h.click_at(h.skin_center("tb303_3.collapse"));
    h.frame(vec![]);
    assert_eq!(h.height(), 855.0);
    assert!(h.app.skin_control_rect("tb303_3.cutoff").is_some());
    assert_eq!(h.skin_center("rack.add"), Pos2::new(567.0, 797.0));
}

/// The keyboard focus moves off a collapsed row: to the nearest visible row
/// above, else below; collapsing another row leaves it alone.
#[test]
fn focus_moves_off_a_collapsed_row() {
    let mut h = Harness::new();
    h.app.panel.focus = 2;
    h.open_fixed_menu(2);
    h.click_menu_item("Collapse");
    assert_eq!(h.app.panel.focus, 1);

    let mut h = Harness::new();
    h.app.panel.focus = 0;
    h.open_fixed_menu(0);
    h.click_menu_item("Collapse");
    assert_eq!(h.app.panel.focus, 1);

    let mut h = Harness::new();
    h.app.panel.focus = 2;
    h.open_fixed_menu(0);
    h.click_menu_item("Collapse");
    assert_eq!(h.app.panel.focus, 2);
}

/// The collapse survives a theme switch (the classic collapses too,
/// web-classic-wide) and a new song starts expanded.
#[test]
fn collapse_is_session_only_and_survives_a_theme_switch() {
    let mut h = Harness::new();
    h.open_fixed_menu(0);
    h.click_menu_item("Collapse");
    assert_eq!(h.height(), 649.0);
    assert!(!h.app.doc.modified);

    h.set_theme(Theme::Classic);
    assert_eq!(h.height(), 534.0);
    assert!(h.app.skin_control_rect("tb303_1.collapse").is_some());

    h.set_theme(Theme::Modern);
    assert_eq!(h.height(), 649.0);
    assert!(h.app.skin_control_rect("tb303_1.collapse").is_some());

    h.app.command(Cmd::New);
    h.frame(vec![]);
    assert_eq!(h.height(), 740.0);
    assert!(h.app.skin_control_rect("tb303_1.collapse").is_none());
}

/// The classic skin collapses too (web-classic-wide): its menu's Collapse
/// hides the row's controls behind the 24 px bar, and the bar's button brings
/// them back.
#[test]
fn the_classic_skin_collapses_too() {
    let mut h = Harness::new();
    h.set_theme(Theme::Classic);
    h.open_fixed_menu(0);
    h.click_menu_item("Collapse");
    assert_eq!(h.height(), 534.0);
    assert!(h.app.skin_control_rect("tb303_1.collapse").is_some());
    assert!(h.app.skin_control_rect("tb303_1.cutoff").is_none());
    let p = h.skin_center("tb303_1.collapse");
    h.click_at(p);
    h.frame(vec![]);
    assert_eq!(h.height(), 625.0);
    assert!(h.app.skin_control_rect("tb303_1.cutoff").is_some());
}

/// A tall phone window: the panel of a collapsed rack keeps its letterbox
/// instead of stretching — the 909's step toggles at its collapsed place, not
/// at the place the stretched skin would put it.
#[test]
fn a_tall_window_does_not_stretch_a_collapsed_rack() {
    /// A tall phone window: the panel is 624 wide, the window 1315 high.
    const TALL: Vec2 = Vec2::new(624.0, 1315.0);

    struct Tall {
        ctx: egui::Context,
        app: App,
        time: f64,
        pos: Pos2,
    }

    impl Tall {
        fn frame(&mut self, mut events: Vec<Event>) {
            self.time += 0.016;
            events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, TALL)),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let app = &mut self.app;
            let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
            out.textures_delta.clear();
        }

        /// The screen point of `p`, a point of the panel's pixels: the panel
        /// keeps its letterbox when the rack is collapsed, so the mapping
        /// follows the current skin's size, never a stretched one.
        fn at(&self, p: Pos2) -> Pos2 {
            let size = self.app.skin().layout().size;
            let view = View::fit_size(Rect::from_min_size(Pos2::ZERO, TALL), 1.0, size);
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

        fn secondary_click_at(&mut self, p: Pos2) {
            self.move_to(p);
            let pos = self.at(self.pos);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }]);
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Secondary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }]);
        }

        fn click_menu_item(&mut self, label: &str) {
            // the menu item's rect is already in screen points
            let p = self
                .app
                .rack_menu_hit(label)
                .unwrap_or_else(|| panic!("no menu item {label}"))
                .center();
            self.frame(vec![Event::PointerMoved(p)]);
            self.frame(vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }]);
            self.frame(vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }]);
            self.frame(vec![]);
        }
    }

    /// The 909's first step of its current instrument: 0 off, 1 on.
    fn step909(h: &Tall) -> u8 {
        h.app.panel.steps909[h.app.panel.inst909][0]
    }

    fn center(skin: &dyn Skin, id: &str) -> Pos2 {
        let c = skin.layout().control(id).unwrap();
        Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
    }

    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    let mut h = Tall {
        ctx,
        app: App::new(Panel::new(), None),
        time: 0.0,
        pos: Pos2::ZERO,
    };
    h.frame(vec![]);
    h.secondary_click_at(Pos2::new(490.0, 222.0));
    h.frame(vec![]);
    h.click_menu_item("Collapse");
    assert_eq!(h.app.skin_size().y, 649.0);

    let base = center(h.app.skin().as_ref(), "tr909.step1");
    let stretched = h.app.skin().stretched(TALL.y).expect("the skin stretches");
    let grown = center(&*stretched, "tr909.step1");
    assert_ne!(base, grown);
    assert_eq!(step909(&h), 0);
    // the stretched place is inside the stretched 808 row: no 909 step toggles there
    h.click_at(grown);
    assert_eq!(step909(&h), 0);
    // the collapsed place cycles the step (a plain click goes 0 -> 1 -> 2 -> 0)
    h.click_at(base);
    assert_eq!(step909(&h), 1);
    h.click_at(base);
    assert_eq!(step909(&h), 2);
    h.click_at(base);
    assert_eq!(step909(&h), 0);
}
