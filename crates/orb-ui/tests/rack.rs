//! The modular rack (Module 5, Passo 1): adding, duplicating and removing instruments,
//! in both skins. Runs with the `rack-modular` flag; without it the rack is the fixed
//! one and these commands do not exist.

#![cfg(feature = "rack-modular")]

use eframe::egui::{self, Event, Modifiers, Pos2, RawInput, Rect, Vec2};
use orb_engine::rack::ModuleKind;
use orb_ui::app::App;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::menu::Cmd;
use orb_ui::model::Panel;
use orb_ui::settings::Theme;

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            time: 0.0,
        };
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.016;
        let mut events = events;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    fn layout_has(&self, id: &str) -> bool {
        self.app.skin().layout().control(id).is_some()
    }

    fn panel_height(&self) -> f32 {
        self.app.skin().layout().size.y
    }
}

#[test]
fn adding_a_303_adds_its_band() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tb303));
    h.frame(vec![]);
    assert_eq!(h.app.modules.len(), 1);
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
    assert!(h.layout_has("tb303_3.cutoff"));
    assert!(h.layout_has("pattern5.pattern1"));
    assert!(h.layout_has("pattern5.on"));
    // the module's knobs start at the fixed machines' demo value, its pattern bar on
    assert_eq!(h.app.panel.knob("tb303_3.cutoff"), 500);
    assert!(h.app.panel.toggle_on("pattern5.on"));
    // the base rack is untouched
    assert!(h.layout_has("tb303_1.cutoff"));
    assert!(h.layout_has("transport.play"));
}

#[test]
fn adding_an_808_adds_no_strip_select_or_mark() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.frame(vec![]);
    assert!(h.layout_has("tr808_2.step1"));
    assert!(h.layout_has("pattern5.pattern1"));
    // the drum machines' strips, hit areas and marks stay the fixed machines' alone
    let layout = h.app.skin().layout();
    assert!(
        layout
            .strips
            .iter()
            .all(|s| s.section == "tr808" || s.section == "tr909")
    );
    assert!(
        layout
            .selects
            .iter()
            .all(|s| s.section == "tr808" || s.section == "tr909")
    );
    // a module pattern button does not select the 909's pattern
    let pattern = h.app.panel.rows[3].pattern;
    h.app.panel.press("pattern5.pattern3", 0.0);
    assert_eq!(h.app.panel.rows[3].pattern, pattern);
}

#[test]
fn duplicating_a_module_puts_the_copy_after_it() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tr808));
    h.app.command(Cmd::DuplicateModule(1));
    h.frame(vec![]);
    assert_eq!(h.app.modules.len(), 2);
    assert_eq!(h.app.modules[0].id, 1);
    assert_eq!(h.app.modules[1].id, 2);
    assert!(h.layout_has("tr808_2.step1"));
    assert!(h.layout_has("tr808_3.step1"));
    assert!(h.layout_has("pattern5.pattern1"));
    assert!(h.layout_has("pattern6.pattern1"));
    assert_eq!(h.panel_height(), PANEL_H + 230.0);
}

#[test]
fn removing_a_module_restores_the_base_rack() {
    let mut h = Harness::new();
    h.app.command(Cmd::AddModule(ModuleKind::Tb303));
    h.app.command(Cmd::AddModule(ModuleKind::Tr909));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H + 230.0);
    h.app.command(Cmd::RemoveModule(1));
    h.frame(vec![]);
    // the remaining 909 renumbers to the first extra 909
    assert!(!h.layout_has("tb303_3.cutoff"));
    assert!(h.layout_has("tr909_2.step1"));
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
    h.app.command(Cmd::RemoveModule(2));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H);
    assert!(!h.layout_has("tr909_2.step1"));
}

#[test]
fn adding_instruments_works_in_both_skins() {
    let mut h = Harness::new();
    // the classic skin has bands too (web-classic-wide): the module's band is
    // there, and the panel grows by one row
    h.app.command(Cmd::SetTheme(Theme::Classic));
    h.frame(vec![]);
    h.app.command(Cmd::AddModule(ModuleKind::Tb303));
    h.frame(vec![]);
    assert_eq!(h.app.modules.len(), 1);
    assert!(h.layout_has("tb303_3.cutoff"));
    assert_eq!(h.panel_height(), 625.0 + 115.0);
    // back to modern: the band is there
    h.app.command(Cmd::SetTheme(Theme::Modern));
    h.frame(vec![]);
    assert!(h.layout_has("tb303_3.cutoff"));
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
}
