//! The modular rack's runtime layout (Module 5, Passo 1): the modern skin's rows plus
//! one band per extra module, laid out by a Y cursor under the base panel (the base
//! panel ends at 740; each module band is one row high, 115, like the fixed rows).
//!
//! A band is a CLONE of a fixed row: the machine's section and its pattern bar, with
//! the section and the ids retargeted and the rows shifted down by the cursor. The
//! clone filter keeps only what a module band can show without corrupting the fixed
//! machines' state:
//! - the drum machines' step strips and instrument hit areas are left out: a module strip would
//!   write the fixed machine's steps (`controller::drum_strips` reads the section name), and a
//!   module select would set the fixed machine's instrument (`instrument_selection`);
//! - the selection marks are left out: they mirror the fixed machines' instruments (`skin::mark`);
//! - the focus bars and focus areas are left out: module bands never take the keyboard/editor
//!   focus, which stays the five base rows;
//! - the 808's mod window is left out: it belongs to the fixed 808 alone.
//!
//! A module band's knobs, faders and switches are visual only until their sequencer
//! lands (Fase 1): the panel guards their presses (`Panel::press`), so a module key
//! never rewrites a fixed row's pattern.
//!
//! The classic skin has no module bands (its bitmaps cannot split): the builder is
//! only run for the modern skin, and the classic keeps the fixed rack. The sampler
//! and a VSTi have no band yet: the sampler is not addable (one sampler per song)
//! and the VSTi's band lands with its slot (Passo 7).

use std::collections::HashSet;

use orb_engine::rack::{ModuleKind, ModuleSpec};

use crate::layout::PANEL_H;
use crate::skin::Ctl;

/// What a collapse applies to (Module 5, Passo 3): a fixed row, by its focus
/// row (0..=4: the two 303s, the 808, the 909, the 3-M4T1C), or a module, by its
/// session id. Session-only: it never reaches the `.rbse` (§2.1 of the plan).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    Fixed(usize),
    Module(u32),
}

/// One module band of the runtime layout.
#[derive(Clone, Debug)]
pub struct Band {
    /// The module's id in the session.
    pub id: u32,
    /// The module's kind.
    pub kind: ModuleKind,
    /// The band's machine section (`tb303_3`, `tr808_2`, ...).
    pub section: String,
    /// The band's top in skin units.
    pub y: f32,
    /// The band's height in skin units (one row, 115; a collapsed band, 24).
    pub height: f32,
}

/// The runtime layout: the base rows plus the module bands, and the panel's live height.
#[derive(Clone, Debug)]
pub struct RackLayout {
    /// Every row of the skin, base rows first, then the bands in rack order.
    pub rows: Vec<Ctl>,
    /// The panel's live height: the base height (740 modern, 625 classic) plus
    /// 115 per band, minus 91 per collapsed row or band.
    pub height: f32,
    /// The module bands, in rack order.
    pub bands: Vec<Band>,
}

/// A module band's height in skin units: one row, like the fixed rows (`skin::ROW_H`).
pub const BAND_H: f32 = 115.0;

/// A collapsed row or band's height in skin units: only its bar (Module 5,
/// Passo 3) — the bar the plan fixes at 24 px.
pub const COLLAPSED_H: f32 = 24.0;

/// A collapsed bar's background part, by machine kind (Module 5, Passo 3): the
/// 24 px header bar with the kind's name (`orb-ui-art`, `collapse_bar`).
fn bar_part(kind: ModuleKind) -> &'static str {
    match kind {
        ModuleKind::Tb303 => "bar_303",
        ModuleKind::Tr808 => "bar_808",
        ModuleKind::Tr909 => "bar_909",
        ModuleKind::Sampler => "bar_s3m",
        // The dedicated rack's kinds have no band: they never reach the bar; the
        // VSTi has no bar art yet either (its band comes with the slot sizing,
        // Passo 7), so it reuses the 303's bar if it ever gets here.
        ModuleKind::Pcf
        | ModuleKind::Delay
        | ModuleKind::Dist
        | ModuleKind::Comp
        | ModuleKind::Vsti => "bar_303",
    }
}

/// A fixed row's machine section, kind and bar part, by its focus row.
fn fixed_row(row: usize) -> Option<(&'static [&'static str], &'static str, ModuleKind)> {
    match row {
        0 => Some((&["pattern1", "tb303_1"], "tb303_1", ModuleKind::Tb303)),
        1 => Some((&["pattern2", "tb303_2"], "tb303_2", ModuleKind::Tb303)),
        2 => Some((&["pattern3", "tr808"], "tr808", ModuleKind::Tr808)),
        3 => Some((&["pattern4", "tr909"], "tr909", ModuleKind::Tr909)),
        4 => Some((
            &["ondamoler", "mixer5", "s3m_pcf", "s3m_delay"],
            "ondamoler",
            ModuleKind::Sampler,
        )),
        _ => None,
    }
}

/// The rows of the base table that build the rack: the base panel plus one band per
/// module, in rack order. The band's machine section is numbered after the fixed
/// machines of its kind (the first extra 303 is `tb303_3`, the first extra 808
/// `tr808_2`); its pattern bar is the next `patternN` after the base rack's four.
///
/// A collapsed row or band (Passo 3) shrinks to its 24 px bar: only the bar's
/// background (the kind's name), its collapse button and — for a fixed row — its
/// index and level displays stay in the generated table; every other control of
/// the row is gone, so a click where a knob was reaches nothing of the row. The
/// rows below move up by 91 per collapsed row or band, and the live height falls
/// by the same.
pub fn build(base: &[Ctl], modules: &[ModuleSpec], collapsed: &HashSet<Owner>) -> RackLayout {
    build_with(base, modules, collapsed, 5, crate::layout::PANEL_H)
}

/// The classic skin's rack (web-classic-wide): 4 base rows (no sampler row) and
/// the 625 panel. The classic table has no `rack.add` (its frozen set predates
/// the modular rack), so the builder synthesizes the `+` button at the rack's
/// end, from the classic set's `plus` part.
pub fn build_classic(
    base: &[Ctl],
    modules: &[ModuleSpec],
    collapsed: &HashSet<Owner>,
) -> RackLayout {
    build_with(base, modules, collapsed, 4, crate::layout::CLASSIC_PANEL_H)
}

fn build_with(
    base: &[Ctl],
    modules: &[ModuleSpec],
    collapsed: &HashSet<Owner>,
    row_count: usize,
    base_h: f32,
) -> RackLayout {
    // the base rows, rebuilt with a Y cursor (the plan's option A): the transport
    // and the top strip stay put, each machine row is 115 expanded or 24 collapsed
    let mut rows: Vec<Ctl> = Vec::with_capacity(base.len());
    let mut cursor = crate::skin::ROW_TOP;
    let mut row_tops = vec![0.0; row_count];
    for (r, top) in row_tops.iter_mut().enumerate() {
        let (sections, machine, kind) = fixed_row(r).expect("the base rows");
        let orig_top = crate::skin::ROW_TOP + BAND_H * r as f32;
        *top = cursor;
        if collapsed.contains(&Owner::Fixed(r)) {
            emit_bar(&mut rows, machine, kind, cursor, true);
            // the row's focus area stays, resized to the bar, so the row is still
            // found by a right-click (`target_at` -> `row_at`); only the focus bar
            // itself goes away with the plate
            for c in base
                .iter()
                .filter(|c| sections.contains(&c.section.as_str()) && c.kind == "row")
            {
                let mut c = c.clone();
                c.y = cursor;
                c.h = COLLAPSED_H;
                rows.push(c);
            }
            cursor += COLLAPSED_H;
            continue;
        }
        let shift = cursor - orig_top;
        for c in base
            .iter()
            .filter(|c| sections.contains(&c.section.as_str()))
        {
            let mut c = c.clone();
            c.y += shift;
            rows.push(c);
        }
        cursor += BAND_H;
    }
    // everything that is not a machine row: the transport, the top strip, the
    // wood, the panel and the `+` button (the panel and the wood are resized
    // below, the `+` is repositioned after the bands)
    for c in base.iter().filter(|c| {
        !matches!(
            c.section.as_str(),
            "pattern1"
                | "pattern2"
                | "pattern3"
                | "pattern4"
                | "tb303_1"
                | "tb303_2"
                | "tr808"
                | "tr909"
                | "ondamoler"
                | "mixer5"
                | "s3m_pcf"
                | "s3m_delay"
        )
    }) {
        rows.push(c.clone());
    }
    let mut bands = Vec::new();
    let mut seen_303 = 0;
    let mut seen_808 = 0;
    let mut seen_909 = 0;
    let mut pattern_n = 4;
    for m in modules {
        let (machine, pattern, section) = match m.kind {
            ModuleKind::Tb303 => {
                seen_303 += 1;
                ("tb303_1", "pattern1", format!("tb303_{}", 2 + seen_303))
            }
            ModuleKind::Tr808 => {
                seen_808 += 1;
                ("tr808", "pattern3", format!("tr808_{}", 1 + seen_808))
            }
            ModuleKind::Tr909 => {
                seen_909 += 1;
                ("tr909", "pattern4", format!("tr909_{}", 1 + seen_909))
            }
            // no band: the sampler is not addable (one sampler per song), and the
            // effect kinds are the dedicated rack's (Passo 5), not instrument bands;
            // the VSTi has no band yet either — its band comes with the slot sizing
            // (Passo 7), when the plugin editor defines its size — so it sounds
            // through the engine slot (Passo 4) without a panel row for now
            ModuleKind::Sampler
            | ModuleKind::Pcf
            | ModuleKind::Delay
            | ModuleKind::Dist
            | ModuleKind::Comp
            | ModuleKind::Vsti => continue,
        };
        pattern_n += 1;
        let pattern_section = format!("pattern{pattern_n}");
        let band_y = cursor;
        if collapsed.contains(&Owner::Module(m.id)) {
            emit_bar(&mut rows, &section, m.kind, band_y, false);
            bands.push(Band {
                id: m.id,
                kind: m.kind,
                section,
                y: band_y,
                height: COLLAPSED_H,
            });
            cursor += COLLAPSED_H;
            continue;
        }
        clone_section(
            base,
            machine,
            &section,
            KEPT_MACHINE_KINDS,
            band_y,
            &mut rows,
        );
        clone_section(
            base,
            pattern,
            &pattern_section,
            KEPT_PATTERN_KINDS,
            band_y,
            &mut rows,
        );
        bands.push(Band {
            id: m.id,
            kind: m.kind,
            section,
            y: band_y,
            height: BAND_H,
        });
        cursor += BAND_H;
    }
    // the rack's `+` button follows the end of the rack (Module 5, Passo 2): with
    // no modules it stays in the 909 row's free right margin; with modules it moves
    // to the last band's. It is centered in its band (41 into a 115 band, as the
    // base table puts it; a collapsed band's 24 holds it centered, 4 overhanging
    // the band on each side into the margins' empty space).
    let add_y = if let Some(last) = bands.last() {
        last.y
            + if last.height >= BAND_H {
                41.0
            } else {
                (last.height - 32.0) / 2.0
            }
    } else if collapsed.contains(&Owner::Fixed(3)) {
        row_tops[3] - 4.0
    } else {
        row_tops[3] + 41.0
    };
    for r in &mut rows {
        if r.id == "rack.add" {
            r.y = add_y;
        }
    }
    // The classic table has no `rack.add`: synthesize the `+` button at the
    // rack's end (the same geometry as the modern table's row, 551, 32 x 32),
    // so the classic skin has the same visible affordance as the modern one.
    if !rows.iter().any(|r| r.id == "rack.add") {
        rows.push(Ctl {
            id: "rack.add".into(),
            section: "rack".into(),
            kind: "trackadd".into(),
            part: "plus".into(),
            x: 551.0,
            y: add_y,
            w: 32.0,
            h: 32.0,
            params: Default::default(),
        });
    }
    // the panel row grows to the live height; the wood cheeks grow with it, like the
    // stretched skin's (their grain stretches, as there)
    let scale = cursor / base_h;
    for r in &mut rows {
        if r.kind == "panel" {
            r.h = cursor;
        } else if r.section.starts_with("wood") {
            r.y *= scale;
            r.h *= scale;
        }
    }
    RackLayout {
        rows,
        height: cursor,
        bands,
    }
}

/// A collapsed row or band's bar (Module 5, Passo 3): the background with the
/// kind's name, the collapse button (16 x 16, at the bar's left) and — for a
/// fixed row — the index display (the row's number, next to the name) and the
/// level display (the row's mixer fader value, at the bar's right). A module
/// has no mixer channel yet (Fase 1), so its bar carries no level display.
fn emit_bar(out: &mut Vec<Ctl>, section: &str, kind: ModuleKind, y: f32, fixed: bool) {
    let ctl = |id: String, kind: &str, part: &str, x: f32, y: f32, w: f32, h: f32| Ctl {
        id,
        section: section.to_string(),
        kind: kind.to_string(),
        part: part.to_string(),
        x,
        y,
        w,
        h,
        params: Default::default(),
    };
    out.push(ctl(
        format!("{section}.bar"),
        "bg",
        bar_part(kind),
        16.0,
        y,
        592.0,
        COLLAPSED_H,
    ));
    out.push(ctl(
        format!("{section}.collapse"),
        "collapse",
        "collapse_arrow",
        20.0,
        y + 4.0,
        16.0,
        16.0,
    ));
    if section != "ondamoler" {
        out.push(ctl(
            format!("{section}.index"),
            "display",
            "seg_0..9,seg_blank",
            100.0,
            y + 4.0,
            9.0,
            16.0,
        ));
    }
    if fixed {
        out.push(ctl(
            format!("{section}.level"),
            "display",
            "seg_0..9,seg_blank",
            520.0,
            y + 4.0,
            27.0,
            16.0,
        ));
    }
}

/// The control kinds a module band keeps from its source row.
const KEPT_MACHINE_KINDS: &[&str] = &[
    "bg", "fg", "knob", "fader", "toggle", "hswitch", "vswitch", "radio", "trigger", "grid",
    "display", "led", "meter", "area", "steps",
];

/// The control kinds a module band keeps from its pattern bar: the background, the on
/// switch and the pattern buttons (the focus area and the focus bar stay with the base
/// rack: a module band never takes the focus).
const KEPT_PATTERN_KINDS: &[&str] = &["bg", "toggle", "grid"];

/// The rows of `source` kept by `kinds`, retargeted to `target` and shifted so the
/// source band's top lands at `y`.
fn clone_section(
    base: &[Ctl],
    source: &str,
    target: &str,
    kinds: &[&str],
    y: f32,
    out: &mut Vec<Ctl>,
) {
    let src: Vec<&Ctl> = base
        .iter()
        .filter(|c| c.section == source && kinds.contains(&c.kind.as_str()))
        .collect();
    let Some(top) = src.iter().map(|c| c.y).reduce(f32::min) else {
        return;
    };
    let shift = y - top;
    for c in src {
        let mut c = c.clone();
        c.section = target.into();
        c.id = format!("{target}.{}", c.name());
        c.y += shift;
        out.push(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout;

    fn specs(kinds: &[ModuleKind]) -> Vec<ModuleSpec> {
        kinds
            .iter()
            .enumerate()
            .map(|(i, k)| ModuleSpec {
                kind: *k,
                id: i as u32 + 1,
                kit: Default::default(),
                plugin: None,
            })
            .collect()
    }

    #[test]
    fn no_modules_is_the_base_panel() {
        let base = layout::rows();
        let l = build(&base, &[], &HashSet::new());
        assert_eq!(l.height, PANEL_H);
        assert!(l.bands.is_empty());
        assert_eq!(l.rows.len(), base.len());
    }

    #[test]
    fn a_303_band_clones_the_first_303() {
        let l = build(
            &layout::rows(),
            &specs(&[ModuleKind::Tb303]),
            &HashSet::new(),
        );
        assert_eq!(l.height, PANEL_H + BAND_H);
        assert_eq!(l.bands.len(), 1);
        assert_eq!(l.bands[0].section, "tb303_3");
        assert_eq!(l.bands[0].y, PANEL_H);
        // the machine's knobs and the pattern bar's buttons, retargeted and shifted
        // (the source band's top is 165, so the shift is 740 - 165)
        let c = l
            .rows
            .iter()
            .find(|c| c.id == "tb303_3.cutoff")
            .expect("the module's cutoff knob");
        assert_eq!((c.x, c.y), (195.0, 752.0));
        assert!(l.rows.iter().any(|c| c.id == "pattern5.pattern1"));
        // no focus area, no strip, no select, no mark, no mod window in the band
        assert!(!l.rows.iter().any(|c| c.section == "tb303_3"
            && ["row", "focus", "strip", "select", "mark", "modview"].contains(&c.kind.as_str())));
    }

    #[test]
    fn the_add_button_follows_the_last_band() {
        let base = layout::rows();
        // no modules: where the base table puts it, the 909 row's free right margin
        let l = build(&base, &[], &HashSet::new());
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, 551.0));
        // one module: after the last band, centered in its free right margin
        let l = build(&base, &specs(&[ModuleKind::Tb303]), &HashSet::new());
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, PANEL_H + 41.0));
        // two modules: after the second band, not the first
        let l = build(
            &base,
            &specs(&[ModuleKind::Tb303, ModuleKind::Tr808]),
            &HashSet::new(),
        );
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, PANEL_H + BAND_H + 41.0));
    }

    #[test]
    fn a_collapsed_row_is_only_its_bar() {
        let base = layout::rows();
        let collapsed: HashSet<Owner> = [Owner::Fixed(0)].into_iter().collect();
        let l = build(&base, &[], &collapsed);
        assert_eq!(l.height, PANEL_H - (BAND_H - COLLAPSED_H));
        assert!(l.bands.is_empty());
        // the bar, its button and its displays stay; the plate's controls go
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.bar"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.collapse"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.level"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.index"));
        assert!(!l.rows.iter().any(|c| c.id == "tb303_1.cutoff"));
        // the row's focus area stays, resized to the bar, so the menu still
        // finds the row
        let row = l
            .rows
            .iter()
            .find(|c| c.kind == "row" && c.row() == Some(0))
            .expect("row 0's focus area");
        assert_eq!((row.y, row.h), (165.0, COLLAPSED_H));
        // the rows below moved up by 91
        let c = l
            .rows
            .iter()
            .find(|c| c.id == "tb303_2.cutoff")
            .expect("the second 303's cutoff knob");
        assert_eq!((c.x, c.y), (195.0, 201.0));
    }

    #[test]
    fn a_collapsed_band_is_only_its_bar() {
        let base = layout::rows();
        let collapsed: HashSet<Owner> = [Owner::Module(1)].into_iter().collect();
        let l = build(&base, &specs(&[ModuleKind::Tb303]), &collapsed);
        assert_eq!(l.height, PANEL_H + COLLAPSED_H);
        assert_eq!(l.bands.len(), 1);
        assert_eq!(l.bands[0].height, COLLAPSED_H);
        assert!(l.rows.iter().any(|c| c.id == "tb303_3.bar"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_3.collapse"));
        assert!(!l.rows.iter().any(|c| c.id == "tb303_3.cutoff"));
        // the `+` button follows the collapsed band, centered in it
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, PANEL_H - 4.0));
    }

    #[test]
    fn classic_no_modules_is_the_base_panel() {
        let base = layout::classic_rows();
        let l = build_classic(&base, &[], &HashSet::new());
        assert_eq!(l.height, crate::layout::CLASSIC_PANEL_H);
        assert!(l.bands.is_empty());
        // the `+` button is synthesized (the classic table has none) in the
        // 909 row's free right margin, as the modern table's
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, 551.0));
        assert_eq!(add.part, "plus");
        // four rows, no sampler row
        assert!(!l.rows.iter().any(|c| c.section == "ondamoler"));
        assert_eq!(
            l.rows.iter().filter(|c| c.kind == "row").count(),
            4
        );
    }

    #[test]
    fn classic_band_clones_the_first_303() {
        let l = build_classic(
            &layout::classic_rows(),
            &specs(&[ModuleKind::Tb303]),
            &HashSet::new(),
        );
        assert_eq!(l.height, crate::layout::CLASSIC_PANEL_H + BAND_H);
        assert_eq!(l.bands.len(), 1);
        assert_eq!(l.bands[0].section, "tb303_3");
        assert_eq!(l.bands[0].y, crate::layout::CLASSIC_PANEL_H);
        // the machine's cutoff knob, retargeted and shifted (the source band's
        // top is 165, so the shift is 625 - 165); the widened classic plate puts
        // the cutoff at 238.61, not the original's 195.0
        let c = l
            .rows
            .iter()
            .find(|c| c.id == "tb303_3.cutoff")
            .expect("the module's cutoff knob");
        assert_eq!((c.x, c.y), (238.61, 637.0));
        // the `+` button follows the band
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, crate::layout::CLASSIC_PANEL_H + 41.0));
    }

    #[test]
    fn classic_collapsed_row_is_only_its_bar() {
        let base = layout::classic_rows();
        let collapsed: HashSet<Owner> = [Owner::Fixed(0)].into_iter().collect();
        let l = build_classic(&base, &[], &collapsed);
        assert_eq!(
            l.height,
            crate::layout::CLASSIC_PANEL_H - (BAND_H - COLLAPSED_H)
        );
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.bar"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.collapse"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.level"));
        assert!(l.rows.iter().any(|c| c.id == "tb303_1.index"));
        assert!(!l.rows.iter().any(|c| c.id == "tb303_1.cutoff"));
        // the row's focus area stays, resized to the bar
        let row = l
            .rows
            .iter()
            .find(|c| c.kind == "row" && c.row() == Some(0))
            .expect("row 0's focus area");
        assert_eq!((row.y, row.h), (165.0, COLLAPSED_H));
        // the rows below moved up by 91; the widened classic plate puts the
        // cutoff at 238.61, not the original's 195.0
        let c = l
            .rows
            .iter()
            .find(|c| c.id == "tb303_2.cutoff")
            .expect("the second 303's cutoff knob");
        assert_eq!((c.x, c.y), (238.61, 201.0));
    }
}
