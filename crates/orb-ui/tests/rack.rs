//! The modular rack (Module 5, Passo 1): duplicating and removing the modules a
//! song already holds, and their dedicated racks, in both skins. Runs with the
//! `rack-modular` flag; without it the rack is the fixed one and these commands
//! do not exist. The rack is fixed: nothing adds a module any more, so the
//! tests put a song's modules in place directly.

#![cfg(feature = "rack-modular")]

use eframe::egui::{self, Event, Modifiers, Pos2, RawInput, Rect, Vec2};
use orb_engine::rack::{ModuleKind, ModuleSpec};
use orb_engine::studio::DedicatedOwner;
use orb_ui::app::App;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::menu::Cmd;
use orb_ui::model::Panel;
use orb_ui::rack_layout::Owner;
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

/// A module a song already holds: pushed straight into the rack, the way a song
/// load leaves it (the rack is fixed: nothing adds modules any more).
fn present_module(h: &mut Harness, kind: ModuleKind, id: u32) {
    h.app.modules.push(ModuleSpec {
        kind,
        id,
        kit: Default::default(),
        plugin: None,
    });
    h.app.reset_next_module_id();
}

#[test]
fn a_303_a_song_holds_has_its_band() {
    let mut h = Harness::new();
    present_module(&mut h, ModuleKind::Tb303, 1);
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
fn an_808_a_song_holds_has_no_strip_select_or_mark() {
    let mut h = Harness::new();
    present_module(&mut h, ModuleKind::Tr808, 1);
    h.frame(vec![]);
    assert!(h.layout_has("tr808_2.step1"));
    assert!(h.layout_has("pattern5.pattern1"));
    // the drum machines' strips, hit areas and marks stay the fixed machines' alone:
    // the 808's, the 909's and the sampler's own (a module adds none of its own)
    let layout = h.app.skin().layout();
    assert!(
        layout
            .strips
            .iter()
            .all(|s| s.section == "tr808" || s.section == "tr909" || s.section == "ondamoler")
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
    present_module(&mut h, ModuleKind::Tr808, 1);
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
    present_module(&mut h, ModuleKind::Tb303, 1);
    present_module(&mut h, ModuleKind::Tr909, 2);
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
fn a_module_a_song_holds_shows_only_in_the_modern_skin() {
    let mut h = Harness::new();
    // the classic skin keeps the fixed rack: no module band
    h.app.command(Cmd::SetTheme(Theme::Classic));
    h.frame(vec![]);
    present_module(&mut h, ModuleKind::Tb303, 1);
    h.frame(vec![]);
    assert_eq!(h.app.modules.len(), 1);
    assert!(!h.layout_has("tb303_3.cutoff"));
    assert_eq!(h.panel_height(), 625.0);
    // back to modern: the band is there
    h.app.command(Cmd::SetTheme(Theme::Modern));
    h.frame(vec![]);
    assert!(h.layout_has("tb303_3.cutoff"));
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
}

#[test]
fn adding_a_dedicated_rack_adds_its_band() {
    let mut h = Harness::new();
    present_module(&mut h, ModuleKind::Tb303, 1);
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Module(1)));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H + 230.0);
    assert!(h.layout_has("fx_tb303_3.label"));
    assert!(h.layout_has("fx_tb303_3.fxindex"));
    assert!(h.layout_has("fx_tb303_3_pcf.freq"));
    assert!(h.layout_has("fx_tb303_3_delay.feedback"));
    assert!(h.layout_has("fx_tb303_3_dist.amount"));
    assert!(h.layout_has("fx_tb303_3_comp.ratio"));
    // the rack's knobs start at the plates' demo values, every effect off
    assert_eq!(h.app.panel.knob("fx_tb303_3_dist.amount"), 500);
    assert_eq!(h.app.panel.knob("fx_tb303_3_delay.feedback"), 420);
    assert!(!h.app.panel.toggle_on("fx_tb303_3_pcf.on"));
    assert!(h.app.doc.modified);
}

#[test]
fn removing_a_dedicated_rack_removes_its_band() {
    let mut h = Harness::new();
    present_module(&mut h, ModuleKind::Tb303, 1);
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Module(1)));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H + 230.0);
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Module(1)));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
    assert!(!h.layout_has("fx_tb303_3_pcf.freq"));
    assert!(!h.layout_has("fx_tb303_3.label"));
}

#[test]
fn a_dedicated_rack_on_a_fixed_row_adds_a_band_below_it() {
    let mut h = Harness::new();
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Fixed(2)));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
    assert!(h.layout_has("fx_tr808.label"));
    assert!(h.layout_has("fx_tr808_pcf.freq"));
    assert!(h.layout_has("fx_tr808_comp.ratio"));
    // the rack reaches the settings box: one spec, the 808's owner
    let dedicated = h.app.sampler_settings().dedicated;
    assert_eq!(dedicated.len(), 1);
    assert_eq!(dedicated[0].owner, DedicatedOwner::Fixed(2));
    // removing it takes the spec out of the settings box again
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Fixed(2)));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H);
    assert!(h.app.sampler_settings().dedicated.is_empty());
}

#[test]
fn the_samplers_dedicated_rack_moves_its_plates_to_the_band() {
    let mut h = Harness::new();
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Fixed(4)));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H + 115.0);
    // its own plates moved down, ids unchanged, and gained DIST and COMP
    let freq = h
        .app
        .skin()
        .layout()
        .control("s3m_pcf.freq")
        .expect("the sampler's pcf freq fader");
    assert_eq!((freq.x, freq.y), (284.0, 790.0));
    assert!(h.layout_has("s3m_dist.amount"));
    assert!(h.layout_has("s3m_comp.ratio"));
    // its DIST/COMP knobs reach the sampler bus's own inserts
    h.app.panel.set_knob("s3m_dist.amount", 750);
    h.app.panel.set_knob("s3m_comp.ratio", 250);
    let bus = h.app.sampler_settings().sampler_bus;
    assert_eq!(bus.own_dist.amount, 0.75);
    assert_eq!(bus.own_comp.ratio, 0.25);
    assert!(!bus.own_dist.enabled && !bus.own_comp.enabled);
}

#[test]
fn duplicating_a_module_does_not_inherit_its_dedicated_rack() {
    let mut h = Harness::new();
    present_module(&mut h, ModuleKind::Tb303, 1);
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Module(1)));
    h.app.command(Cmd::DuplicateModule(1));
    h.frame(vec![]);
    assert_eq!(h.app.modules.len(), 2);
    // the original keeps its rack; the copy starts without one (like patterns)
    assert!(h.layout_has("fx_tb303_3_pcf.freq"));
    assert!(!h.layout_has("fx_tb303_4_pcf.freq"));
    assert_eq!(h.panel_height(), PANEL_H + 345.0);
    assert_eq!(h.app.sampler_settings().dedicated.len(), 1);
}

#[test]
fn removing_a_module_removes_its_dedicated_rack() {
    let mut h = Harness::new();
    present_module(&mut h, ModuleKind::Tb303, 1);
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Module(1)));
    h.frame(vec![]);
    assert_eq!(h.app.sampler_settings().dedicated.len(), 1);
    h.app.command(Cmd::RemoveModule(1));
    h.frame(vec![]);
    assert_eq!(h.panel_height(), PANEL_H);
    assert!(h.app.sampler_settings().dedicated.is_empty());
}

#[test]
fn a_dedicated_rack_sounds_in_the_classic_without_a_band() {
    let mut h = Harness::new();
    h.app.command(Cmd::SetTheme(Theme::Classic));
    h.frame(vec![]);
    h.app.command(Cmd::ToggleDedicatedFx(Owner::Fixed(2)));
    h.frame(vec![]);
    // no band in the classic skin, but the rack is there: it sounds (the
    // settings box carries it) and persists (the save writes it)
    assert!(!h.layout_has("fx_tr808_pcf.freq"));
    assert_eq!(h.panel_height(), 625.0);
    assert_eq!(h.app.sampler_settings().dedicated.len(), 1);
    assert!(h.app.doc.modified);
}
