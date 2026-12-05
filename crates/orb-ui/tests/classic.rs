//! The classic skin (the skins rename, memory/skin-topo-plano.md): the frozen panel of
//! commit 15b3197 — 624 x 625, no 3-M4T1C sampler row — drawn from the SVG set
//! `assets/ui-classic` (`skin::svg::classic`), driven by the one controller.
//! - It has every control of the modern skin but the sampler row's (the fork's additions, which the
//!   original ReBirth's picture has no place for).
//! - Its hit areas are the modern skin's (the same table minus the sampler rows): the step strips,
//!   the instrument selection, the pattern grid, the PCF faders, the knob spans — read in IDA
//!   (docs/ui_spec.md sections 2, 4, 6, 7, 9), shifted by the top strip. The 909's AC box is not a
//!   select hit in this geometry (the old bitmap classic had a `tr909.ac` row; the modern table
//!   selects AC through the legend and name rows, open to the left).
//! - The same input gives the same panel state in the modern and the classic skin, one test per
//!   control kind.
//! - View > Classic / Modern switches the main window's skin and is kept in the settings.
//! - The sampler still plays in the classic skin: only its row is hidden, the engine does not
//!   depend on the skin.
//!
//! The classic skin does not follow the kit: it is the frozen set, the same for every mod.
//! A mod's own panel bitmaps are gone with the bitmap classic.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_cli::mods::Kit;
use orb_ui::app::{App, View};
use orb_ui::behavior;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::menu::Cmd;
use orb_ui::model::{Panel, SELECTOR_808};
use orb_ui::settings::{Settings, Theme};
use orb_ui::skin::{Ctl, Skin};

/// The 808's instrument selector of the original (a knob, span 40, docs/ui_spec.md section 6):
/// it shows `(127 * i + 5) / 11` for the instrument i and selects `(11 * v + 63) / 127` of its
/// value v; it sends nothing to the engine.
#[test]
fn the_808_selector_knob_selects_the_instrument() {
    let mut p = Panel::new();
    for i in 0..12 {
        p.inst808 = i;
        let v = behavior::knob_send(p.knob(SELECTOR_808));
        assert_eq!(v, (127 * i as i32 + 5) / 11, "{i}");
        p.set_knob(SELECTOR_808, p.knob(SELECTOR_808));
        assert_eq!(p.inst808, i);
    }
    p.events.clear();
    p.set_knob(SELECTOR_808, 0);
    assert_eq!(p.inst808, 0);
    p.set_knob(SELECTOR_808, 1000);
    assert_eq!(p.inst808, 11);
    assert!(p.events.is_empty());
}

fn controls(skin: &dyn Skin) -> Vec<Ctl> {
    skin.layout().controls.clone()
}

fn ctl<'a>(cs: &'a [Ctl], id: &str, kind: &str) -> &'a Ctl {
    cs.iter()
        .find(|c| c.id == id && c.kind == kind)
        .unwrap_or_else(|| panic!("{id} {kind}"))
}

/// The classic skin has every control of the modern skin but the sampler row's (the fork's
/// 3-M4T1C row with its mixer strip and its own FX plates, `ondamoler.*`, `mixer5.*`,
/// `s3m_pcf.*`, `s3m_delay.*`), the modular rack's (`rack.*`) and the dedicated racks'
/// (`fx_*`, runtime-only bands — neither base table carries them); the ORB-338X clone's
/// 303 rows and MIX columns (`tb303_N.sub`, the `*_lfo`, `*_amt` and `*_lfo_mode` knobs
/// and buttons, the `stepled*` LEDs, `generate` and the `mix303_*` column) are modern-only
/// too, as are the clone's 808/909 rows' FLIP and MUTE/SOLO LEDs and their MIX columns
/// (`tr808.flip`, `tr808.mute*`/`solo*`, `tr909.flip`, `tr909.mute*`/`solo*`, `mix808.*`,
/// `mix909.*`); and the classic skin's own step editor (`tb303_N.edit_step`, `back`, `step`,
/// `rest_led`) and its accent flag (`tb303_N.accent`, the modern skin's `accent_flag`)
/// are classic-only; nothing else differs.
#[test]
fn the_classic_skin_has_the_modern_controls() {
    let modern = controls(&*orb_ui::skin::svg::modern());
    let classic = controls(&*orb_ui::skin::svg::classic());
    let key = |c: &Ctl| (c.id.clone(), c.kind.clone());
    // A 303 control the clone added: the sub-oscillator's level, an LFO knob, an LFO
    // amount knob, an LFO mode button or a step LED; and an 808/909 control the clone
    // added: FLIP, a MUTE/SOLO LED, a MIX column's control, or a FLIP face's
    // control (KIT, PAN, an effects lamp).
    let clone_only = |id: &str| {
        id.starts_with("mix303_")
            || id.starts_with("mix808.")
            || id.starts_with("mix909.")
            || id.starts_with("tr808f.")
            || id.starts_with("tr909f.")
            || id.starts_with("tr808.flip")
            || id.starts_with("tr909.flip")
            || id.starts_with("tr808.mute")
            || id.starts_with("tr909.mute")
            || id.starts_with("tr808.solo")
            || id.starts_with("tr909.solo")
            || id.ends_with(".sub")
            || id.ends_with(".generate")
            || id.ends_with("_lfo")
            || id.ends_with("_amt")
            || id.ends_with("_lfo_mode")
            || id.contains(".stepled")
    };
    let m: std::collections::BTreeSet<_> = modern
        .iter()
        .filter(|c| {
            !c.id.starts_with("ondamoler.")
                && !c.id.starts_with("mixer5.")
                && !c.id.starts_with("s3m_pcf.")
                && !c.id.starts_with("s3m_delay.")
                && !c.id.starts_with("s3m_dist.")
                && !c.id.starts_with("s3m_comp.")
                && !c.id.starts_with("rack.")
                && !c.id.starts_with("fx_")
                && !c.id.ends_with(".fxindex")
                && !clone_only(&c.id)
        })
        .map(|c| {
            // The modern skin's accent flag is `accent_flag`; the classic skin's is
            // `accent`, the knob's id.
            if c.id.ends_with(".accent_flag") {
                (c.id.replace(".accent_flag", ".accent"), c.kind.clone())
            } else {
                key(c)
            }
        })
        .collect();
    let k: std::collections::BTreeSet<_> = classic
        .iter()
        .filter(|c| {
            !matches!(
                c.id.as_str(),
                "tb303_1.edit_step"
                    | "tb303_2.edit_step"
                    | "tb303_1.back"
                    | "tb303_2.back"
                    | "tb303_1.step"
                    | "tb303_2.step"
                    | "tb303_1.rest_led"
                    | "tb303_2.rest_led"
            )
        })
        .map(key)
        .collect();
    assert_eq!(m, k);
}

/// The classic panel is 624 x 625 with no sampler row: its size, no sampler control, and
/// four focus rows (the modern panel has a fifth, the sampler's row 4).
#[test]
fn the_classic_panel_is_624_by_625_with_no_sampler_row() {
    let classic = orb_ui::skin::svg::classic();
    let l = classic.layout();
    assert_eq!(l.size, Vec2::new(624.0, 625.0));
    assert!(l.controls.iter().all(|c| !c.id.starts_with("ondamoler.")
        && !c.id.starts_with("mixer5.")
        && !c.id.starts_with("s3m_pcf.")
        && !c.id.starts_with("s3m_delay.")));
    assert_eq!(l.rows.len(), 4);
    assert!(l.rows.iter().all(|r| r.row() != Some(4)));
}

/// Neither skin stretches to fill a taller window: both keep their base layout
/// and the uniform fit (one scale on both axes, the desk filling the rest).
#[test]
fn the_skins_keep_their_fit_in_a_tall_window() {
    let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(624.0, 1315.0));
    for skin in [orb_ui::skin::svg::classic(), orb_ui::skin::svg::modern()] {
        let size = skin.layout().size;
        let view = View::fit_size(area, 1.0, size);
        assert_eq!(view.scale, 1.0);
        assert_eq!(view.origin.x, 0.0);
        // centered: (1315 - size.y) / 2, snapped to whole pixels
        assert!((view.origin.y - (1315.0 - size.y) / 2.0).abs() <= 0.5);
    }
}

/// The 808's step strip, `(x - 14) / 16` of the step view (14, 90, 256, 20) of the section;
/// the 909's, `(x - 26) / 21` of (26, 85, 336, 18) (`sub_446E4E`, `sub_444FB3`).
fn original_step(machine808: bool, x: i32, y: i32) -> Option<usize> {
    let (vx, vy, w, h, cell) = if machine808 {
        (14, 90, 256, 20, 16)
    } else {
        (26, 85, 336, 18, 21)
    };
    if !(vx..vx + w).contains(&x) || !(vy..vy + h).contains(&y) {
        return None;
    }
    let i = (x - vx) / cell;
    (i < 16).then_some(i as usize)
}

/// The 808's selection (`sub_4433EE`): the legend (10, 71)..(274, 85), `(x - 10) / 22` under
/// 12; the upper labels (78, 43)..(184, 55), `(x - 78) / 22 + 3`.
fn original_808(x: i32, y: i32) -> Option<usize> {
    if (10..274).contains(&x) && (71..85).contains(&y) {
        let i = (x - 10) / 22;
        return (i < 12).then_some(i as usize);
    }
    if (78..184).contains(&x) && (43..55).contains(&y) {
        let i = (x - 78) / 22 + 3;
        return (i < 12).then_some(i as usize);
    }
    None
}

/// The 909's selection (`sub_447500`): the legend (4, 4)..(362, 18) and the name row
/// (26, 74)..(362, 84) by `dx`, both open to the left (everything left of the row is AC).
/// The AC box (4, 44)..(26, 62) is not a select hit in this geometry.
fn original_909(x: i32, y: i32) -> Option<usize> {
    if (4..18).contains(&y) && x < 4 {
        return Some(0);
    }
    if (74..84).contains(&y) && x < 26 {
        return Some(0);
    }
    let legend = (4..362).contains(&x) && (4..18).contains(&y);
    let names = (26..362).contains(&x) && (74..84).contains(&y);
    if legend || names {
        let i = if x < 26 {
            0
        } else if x < 236 {
            (x - 26) / 42 + 1
        } else {
            (x - 236) / 21 + 6
        };
        return (i <= 11).then_some(i as usize);
    }
    None
}

/// The classic skin's hit areas are the modern skin's, read in IDA (docs/ui_spec.md sections
/// 2, 4, 6, 7, 9): every whole pixel of both drum machines and 30 around them for the step
/// strips and the instrument selection, the pattern grid's buttons, the PCF's faders, the
/// knob spans.
#[test]
fn the_classic_hit_areas_are_the_originals() {
    let skin = orb_ui::skin::svg::classic();
    let l = skin.layout();
    for (section, ox, oy) in [("tr808", 90, 395), ("tr909", 90, 510)] {
        let strip = l.strips.iter().find(|s| s.section == section).unwrap();
        for y in -30..145 {
            for x in -30..396 {
                let p = Pos2::new((ox + x) as f32 + 0.5, (oy + y) as f32 + 0.5);
                let step = strip
                    .contains(p)
                    .then(|| behavior::strip_step(strip.x, strip.cell(), p.x))
                    .flatten();
                assert_eq!(
                    step,
                    original_step(section == "tr808", x, y),
                    "{section} step {x} {y}"
                );
                let want = if section == "tr808" {
                    original_808(x, y)
                } else {
                    original_909(x, y)
                };
                assert_eq!(l.select_hit(section, p), want, "{section} select {x} {y}");
            }
        }
    }
    // the pattern grid: eight 14.6 x 14.6 buttons in a 4 x 2 grid at (20.3, 23.6) of the
    // section, pitch 15.6, and the four bank buttons in a row at y 65.6 of the section;
    // each button's center hits exactly that button, and no two buttons overlap. The
    // places are compared with an epsilon: the table's decimals and the pitch's sums
    // round differently in f32.
    fn rect_near(c: &Ctl, x: f32, y: f32, what: &str) {
        assert!(
            (c.x - x).abs() < 0.01 && (c.y - y).abs() < 0.01,
            "{what}: got ({}, {}), want ({x}, {y})",
            c.x,
            c.y
        );
        assert_eq!((c.w, c.h), (14.6, 14.6), "{what}");
    }
    let cs = &l.controls;
    for r in 0..4 {
        let oy = 165.0 + 115.0 * r as f32;
        let mut rects = Vec::new();
        for n in 1..=8 {
            let col = (n - 1) % 4;
            let row = (n - 1) / 4;
            let c = ctl(cs, &format!("pattern{}.pattern{n}", r + 1), "grid");
            rect_near(
                c,
                20.3 + 15.6 * col as f32,
                oy + 23.6 + 15.6 * row as f32,
                &format!("pattern{} pattern{n}", r + 1),
            );
            rects.push((c.x, c.y, c.w, c.h, c.id.clone()));
        }
        for (i, bank) in ["A", "B", "C", "D"].iter().enumerate() {
            let c = ctl(cs, &format!("pattern{}.bank{bank}", r + 1), "grid");
            rect_near(
                c,
                20.3 + 15.6 * i as f32,
                oy + 65.6,
                &format!("pattern{} bank{bank}", r + 1),
            );
            rects.push((c.x, c.y, c.w, c.h, c.id.clone()));
        }
        for (x, y, w, h, id) in &rects {
            let p = Pos2::new(x + w / 2.0, y + h / 2.0);
            let hit: Vec<_> = cs.iter().filter(|c| c.contains(p)).collect();
            assert_eq!(hit.len(), 1, "{id} center");
            assert_eq!(hit[0].id, *id, "{id} center");
        }
        for (i, a) in rects.iter().enumerate() {
            for b in rects.iter().skip(i + 1) {
                let overlap =
                    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3;
                assert!(!overlap, "{} overlaps {}", a.4, b.4);
            }
        }
    }
    // the faders: CBitmapFaderView is as high as its track (`sub_469240`), so the PCF's are
    // 54 like the others in the top strip, with a travel of 43 and k = 10000 / 43
    // (0x469708); the mixer and master faders the same
    for id in [
        "pcf.freq",
        "pcf.q",
        "pcf.amt",
        "pcf.dec",
        "mixer1.level",
        "mixer4.level",
        "master.fader",
    ] {
        let f = ctl(cs, id, "fader").fader();
        assert_eq!(
            (f.track, f.handle, f.travel(), f.k()),
            (54, 11, 43, 232),
            "{id}"
        );
    }
    // the knob spans (docs/ui_spec.md section 2)
    for c in cs.iter().filter(|c| c.kind == "knob") {
        let want = match c.section.as_str() {
            "tb303_1" | "tb303_2" => 62.0,
            "tr808" => 36.0,
            "tr909" => 41.0,
            _ => 64.0,
        };
        assert_eq!(c.knob_span(), want, "{}", c.id);
    }
    // a sample of the view rectangles of sections 3 to 9 (panel pixels)
    for (id, kind, r) in [
        ("transport.play", "trigger", (112.0, 21.0, 32.0, 25.0)),
        ("transport.loop", "toggle", (333.0, 3.0, 15.0, 18.0)),
        ("pattern1.on", "toggle", (21.0, 169.0, 13.0, 13.6)),
        ("pattern2.bankC", "grid", (51.5, 345.6, 14.6, 14.6)),
        ("tb303_2.key1", "trigger", (152.8, 342.6, 8.4, 15.4)),
        ("tb303_1.step", "trigger", (414.6, 255.0, 25.4, 17.0)),
        ("tr808.slot7_switch", "vswitch", (259.0, 450.0, 11.0, 17.0)),
        ("tr909.flam_button", "toggle", (97.6, 602.6, 14.8, 14.8)),
        ("mixer3.comp", "radio", (193.0, 136.0, 24.0, 11.0)),
        ("master.comp", "radio", (37.0, 142.0, 24.0, 11.0)),
        ("pcf.mode", "vswitch", (315.0, 71.0, 9.0, 18.0)),
        ("delay.steps_down", "repeat", (381.0, 81.0, 11.0, 9.0)),
    ] {
        let c = ctl(cs, id, kind);
        assert_eq!((c.x, c.y, c.w, c.h), r, "{id}");
    }
    let logo = l.logo.as_ref().unwrap();
    assert_eq!((logo.x, logo.y, logo.w, logo.h), (474.0, 1.0, 134.0, 48.0));
}

/// The app headless, the panel at 1:1 in a 624 x 740 window (no menu bar).
struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new(skin: Option<Arc<dyn Skin>>) -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut app = App::new(Panel::new(), None);
        if let Some(s) = skin {
            app.set_skin(s);
        }
        let mut h = Self {
            ctx,
            app,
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
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// The screen point of `p`, a point of the panel's pixels: the app centers the skin's
    /// panel in the window ([`View::fit_size`]), so the classic's 625-high panel sits
    /// 57.5 pixels down, and the tests' layout coordinates need the view's origin and
    /// scale.
    fn at(&self, p: Pos2) -> Pos2 {
        let view = View::fit_size(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H)),
            1.0,
            self.app.skin().layout().size,
        );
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

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.move_to(from);
        self.button(true);
        for k in 1..=4 {
            self.move_to(from + (to - from) * (k as f32 / 4.0));
        }
        self.button(false);
    }
}

/// Whether the harness shows the classic skin (its panel is 625 high, the modern's 740).
fn classic_on(h: &Harness) -> bool {
    h.app.skin().layout().size == Vec2::new(PANEL_W, 625.0)
}

/// The panel's state, in a form two panels can be compared by (the model's maps print in no
/// fixed order): every control's value, the selections, the rows, the 303s, the events.
fn state(p: &Panel) -> String {
    let mut s = String::new();
    for c in controls(&*orb_ui::skin::svg::modern()) {
        let id = &c.id;
        s += &format!(
            "{id} k{} f{} s{} t{} d{:?} v{:?}\n",
            p.knob(id),
            p.fader(id),
            p.switch(id),
            p.toggle_on(id),
            p.display(id),
            p.value(id),
        );
    }
    // the focus is not compared here: it is checked on its own below
    s += &format!(
        "{:?} {:?} {} {} {:?} {:?} {:?} {:?}",
        p.transport, p.rows, p.inst808, p.inst909, p.steps808, p.steps909, p.synth, p.events
    );
    s
}

/// One input on the control `id` of kind `kind`, done the same way in each skin at the
/// control's own place.
#[derive(Clone, Copy)]
enum Act {
    Click,
    /// A drag from the center, `dy` units up.
    DragUp(f32),
    /// A press `dy` units under the top, then a drag `up` units up (a fader's jump and drag).
    Fader(f32, f32),
}

fn act(h: &mut Harness, c: &Ctl, a: Act) {
    let center = Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0);
    match a {
        Act::Click => h.click_at(center),
        Act::DragUp(dy) => h.drag(center, center - Vec2::new(0.0, dy)),
        Act::Fader(dy, up) => {
            let p = Pos2::new(center.x, c.y + dy);
            h.drag(p, p - Vec2::new(0.0, up));
        }
    }
}

/// The same input gives the same panel state in the modern and the classic skin, for every
/// control kind: a trigger, a toggle, a radio, the mode switch, a two-position switch either
/// way, a repeat and a wind button, a pattern and a bank button, a knob of each span, a
/// fader's jump and drag, both step strips, both drum machines' instrument selection and a
/// row's focus.
#[test]
fn the_same_input_gives_the_same_state_in_both_skins() {
    let classic: Arc<dyn Skin> = orb_ui::skin::svg::classic();
    let mut m = Harness::new(None);
    let mut c = Harness::new(Some(classic.clone()));
    let mc = controls(&*orb_ui::skin::svg::modern());
    let cc = controls(&*classic);
    let probes: &[(&str, &str, Act)] = &[
        ("transport.play", "trigger", Act::Click),
        ("transport.stop", "trigger", Act::Click),
        ("transport.mode", "switch", Act::Click),
        ("transport.bar_up", "wind", Act::Click),
        ("transport.loop", "toggle", Act::Click),
        ("transport.tempo_up", "repeat", Act::Click),
        ("pattern2.bankC", "grid", Act::Click),
        ("pattern2.pattern6", "grid", Act::Click),
        ("pattern1.shuffle", "toggle", Act::Click),
        ("tb303_1.wave", "hswitch", Act::Click),
        ("tb303_1.key4", "trigger", Act::Click),
        ("tb303_1.accent_flag", "trigger", Act::Click),
        ("tb303_1.cutoff", "knob", Act::DragUp(20.0)),
        ("tb303_2.accent", "knob", Act::DragUp(-10.0)),
        ("tr808.bd_tone", "knob", Act::DragUp(12.0)),
        ("tr808.slot4_switch", "vswitch", Act::Click),
        ("tr909.sd_level", "knob", Act::DragUp(15.0)),
        ("tr909.flam_button", "toggle", Act::Click),
        ("mixer2.mute", "toggle", Act::Click),
        ("mixer2.pcf", "radio", Act::Click),
        ("mixer3.pan", "knob", Act::DragUp(30.0)),
        ("mixer1.level", "fader", Act::Fader(5.0, 12.0)),
        ("master.fader", "fader", Act::Fader(40.0, 7.0)),
        ("delay.triplet", "vswitch", Act::Click),
        ("pcf.pattern_up", "repeat", Act::Click),
        ("comp.on", "toggle", Act::Click),
    ];
    for &(id, kind, a) in probes {
        let before = state(&m.app.panel);
        act(&mut m, ctl(&mc, id, kind), a);
        // The modern skin's accent flag is `accent_flag`; the classic skin's flag
        // (and the knob) is `accent`.
        let cid = id.replace("accent_flag", "accent");
        act(&mut c, ctl(&cc, &cid, kind), a);
        assert_ne!(
            state(&m.app.panel),
            before,
            "{id} {kind}: the input changes the state"
        );
        assert_eq!(state(&m.app.panel), state(&c.app.panel), "{id} {kind}");
    }
    // the step strips: a drag over steps 3..6 of each machine, at the middle of its cells
    for section in ["tr808", "tr909"] {
        let mut ends = Vec::new();
        for h in [&mut m, &mut c] {
            let l = h.app.skin().layout().clone();
            let s = l.strips.iter().find(|s| s.section == section).unwrap();
            let at = |i: f32| Pos2::new(s.x + s.cell() * (i + 0.5), s.y + s.h / 2.0);
            ends.push((at(2.0), at(5.0)));
        }
        let before = state(&m.app.panel);
        m.drag(ends[0].0, ends[0].1);
        c.drag(ends[1].0, ends[1].1);
        assert_ne!(state(&m.app.panel), before, "{section} strip");
        assert_eq!(state(&m.app.panel), state(&c.app.panel), "{section} strip");
    }
    // the instrument selection: the 808's CP on its legend, the 909's SD on its legend, in
    // each skin's row (the columns are the original's in both)
    for (section, x, inst) in [("tr808", 100.0 + 22.0 * 7.5, 7), ("tr909", 116.0 + 63.0, 2)] {
        for h in [&mut m, &mut c] {
            let l = h.app.skin().layout().clone();
            let a = l.selects.iter().find(|s| s.section == section).unwrap();
            h.click_at(Pos2::new(x, a.y + a.h / 2.0));
        }
        let (pm, pc) = (&m.app.panel, &c.app.panel);
        let got = if section == "tr808" {
            (pm.inst808, pc.inst808)
        } else {
            (pm.inst909, pc.inst909)
        };
        assert_eq!(got, (inst, inst), "{section}");
        assert_eq!(state(pm), state(pc), "{section} select");
    }
    // a row's focus: a press in the 808's row away from its controls — each harness clicks
    // in its own skin's 808 row (the rows sit at the same height in both skins now, the
    // sampler row is below them)
    for h in [&mut m, &mut c] {
        let l = h.app.skin().layout().clone();
        let row = l
            .rows
            .iter()
            .find(|r| r.section == "pattern3")
            .expect("the 808's row");
        h.click_at(Pos2::new(450.0, row.y + row.h / 2.0));
    }
    assert_eq!(m.app.panel.focus, 2);
    assert_eq!(c.app.panel.focus, 2);
    assert_eq!(state(&m.app.panel), state(&c.app.panel), "focus");
}

fn temp_settings(text: Option<&str>) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("ui.toml");
    if let Some(t) = text {
        std::fs::write(&file, t).unwrap();
    }
    (dir, file)
}

/// View > Classic / Modern switches the main window's skin, saves the choice (`theme`) and the
/// next run takes it; Modern is the default; the classic skin does not follow the kit (it is
/// the frozen set). The menu has the two radio items directly in View (the user's review,
/// 2026-11-21): no Themes submenu.
#[test]
fn view_menu_switches_and_is_kept() {
    let (_dir, file) = temp_settings(None);
    let mut h = Harness::new(None);
    h.app.settings = Settings::load_from(&file);
    assert_eq!(h.app.theme(), Theme::Modern);
    let modern_ptr = Arc::as_ptr(h.app.skin()) as *const u8;
    h.app.command(Cmd::SetTheme(Theme::Classic));
    h.frame(vec![]);
    assert!(classic_on(&h), "the classic skin");
    assert_eq!(Settings::load_from(&file).theme, Theme::Classic);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("theme = \"classic\""), "{text}");
    // a click where the modern panel's sampler row is changes nothing: the classic skin
    // has no row there
    let before = state(&h.app.panel);
    h.click_at(Pos2::new(200.0, 680.0));
    assert_eq!(state(&h.app.panel), before, "the sampler row is not there");
    // another kit: the classic skin stays the same one
    let before = Arc::as_ptr(h.app.skin()) as *const u8;
    h.app.doc.kit = Kit::Mod(PathBuf::from("/no/such/mod.rbm"));
    h.frame(vec![]);
    assert_eq!(Arc::as_ptr(h.app.skin()) as *const u8, before);
    h.app.doc.kit = Kit::Standard;
    h.frame(vec![]);
    h.app.command(Cmd::SetTheme(Theme::Modern));
    h.frame(vec![]);
    assert_eq!(Arc::as_ptr(h.app.skin()) as *const u8, modern_ptr);
    assert_eq!(Settings::load_from(&file).theme, Theme::Modern);
    // a new run with Classic saved starts classic
    let mut s = Settings::load_from(&file);
    s.set_theme(Theme::Classic);
    s.save().unwrap();
    let mut h = Harness::new(None);
    h.app.settings = Settings::load_from(&file);
    h.frame(vec![]);
    assert!(classic_on(&h));
}

/// The crossfade (task-268): a switch fades the classic image in or out over the fade's time
/// while the input is already the target skin's; the end state draws one skin; a switch during
/// a fade turns around from the alpha it had.
#[test]
fn the_switch_crossfades_both_ways_and_reverses_from_the_current_alpha() {
    use orb_ui::skin::fade::FADE_SECONDS;
    let (_dir, file) = temp_settings(None);
    let mut h = Harness::new(None);
    h.app.settings = Settings::load_from(&file);
    assert_eq!(h.app.fading(), None);
    assert!(h.app.splash_in_frame(), "the modern panel's mod window");
    // to Classic: the target's layout takes the input at once, the alpha rises from 0
    h.app.command(Cmd::SetTheme(Theme::Classic));
    assert!(classic_on(&h));
    h.frame(vec![]);
    let first = h.app.fading().expect("fading");
    assert!(
        h.app.splash_in_frame(),
        "the modern panel keeps its picture under the fade"
    );
    assert!(first < 0.01, "{first}");
    let mut last = first;
    while h.time < 0.4 * FADE_SECONDS {
        h.frame(vec![]);
        let a = h.app.fading().expect("fading");
        assert!(a >= last);
        last = a;
    }
    assert!(last > 0.0 && last < 1.0, "{last}");
    // reversed in the middle: the alpha falls from where it was, never jumps
    h.app.command(Cmd::SetTheme(Theme::Modern));
    assert!(!classic_on(&h));
    h.frame(vec![]);
    let a = h.app.fading().expect("fading");
    assert!(h.app.splash_in_frame());
    assert!((a - last).abs() < 0.05, "{a} vs {last}");
    let mut prev = a;
    for _ in 0..200 {
        h.frame(vec![]);
        match h.app.fading() {
            Some(a) => {
                assert!(h.app.splash_in_frame());
                assert!(a <= prev);
                prev = a;
            }
            None => break,
        }
    }
    // over: the modern skin alone, the classic one dropped
    assert_eq!(h.app.fading(), None);
    assert!(!classic_on(&h));
    // and back: Modern to Classic runs to alpha 1 and ends with the classic skin alone
    h.app.command(Cmd::SetTheme(Theme::Classic));
    for _ in 0..200 {
        h.frame(vec![]);
        if h.app.fading().is_some() {
            assert!(h.app.splash_in_frame());
        }
        if h.app.fading().is_none() {
            break;
        }
    }
    assert_eq!(h.app.fading(), None);
    assert!(classic_on(&h));
}

/// An old settings file of the Theme Viewer's time (`theme_viewer_filter`) still loads, with
/// its other keys, the theme Modern; a save drops the old key and writes `theme`.
#[test]
fn an_old_settings_file_loads() {
    let (_dir, file) = temp_settings(Some(
        "startup_sound = false\nrecent = []\ntheme_viewer_filter = \"linear\"\n",
    ));
    let mut s = Settings::load_from(&file);
    assert!(!s.startup_sound);
    assert_eq!(s.theme, Theme::Modern);
    s.set_theme(Theme::Classic);
    s.save().unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("theme_viewer_filter"), "{text}");
    let s = Settings::load_from(&file);
    assert_eq!(s.theme, Theme::Classic);
    assert!(!s.startup_sound);
    // a value it does not know is skipped
    let (_dir, file) = temp_settings(Some("theme = \"neon\"\n"));
    assert_eq!(Settings::load_from(&file).theme, Theme::Modern);
}
