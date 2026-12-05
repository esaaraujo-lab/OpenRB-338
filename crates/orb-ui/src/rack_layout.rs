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

/// One dedicated FX band of the runtime layout (Module 5, Passo 5): the
/// instrument's own PCF/Delay/Dist/Comp plates, below its row or band.
#[derive(Clone, Debug)]
pub struct FxBand {
    /// The band's owner: the fixed row or the module it belongs to.
    pub owner: Owner,
    /// The band's top in skin units.
    pub y: f32,
    /// The band's height in skin units (one row, 115).
    pub height: f32,
}

/// The runtime layout: the base rows plus the module bands, and the panel's live height.
#[derive(Clone, Debug)]
pub struct RackLayout {
    /// Every row of the skin, base rows first, then the bands in rack order.
    pub rows: Vec<Ctl>,
    /// The panel's live height: the base 740 plus 115 per module band and per
    /// dedicated FX band, minus 91 per collapsed row or band.
    pub height: f32,
    /// The module bands, in rack order.
    pub bands: Vec<Band>,
    /// The dedicated FX bands, in rack order (Module 5, Passo 5).
    pub fx_bands: Vec<FxBand>,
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
///
/// A dedicated FX rack (Passo 5) adds one 115 band directly below its owner's row
/// or band: the label plate (`FX — <owner>`, `→ MASTER`) and the four plates
/// (PCF, Delay, Dist, Comp), cloned from the top strip — or, for the sampler,
/// its own plates moved down, plus its DIST and COMP. A collapsed row hides its
/// band with it. The band is not a focus row: no pattern section, no mixer strip,
/// no focus bar, no `row` area, so `row_at` finds nothing on it.
pub fn build(
    base: &[Ctl],
    modules: &[ModuleSpec],
    collapsed: &HashSet<Owner>,
    dedicated: &HashSet<Owner>,
) -> RackLayout {
    // the base rows, rebuilt with a Y cursor (the plan's option A): the transport
    // and the top strip stay put, each machine row is 115 expanded or 24 collapsed
    let mut rows: Vec<Ctl> = Vec::with_capacity(base.len());
    let mut fx_bands: Vec<FxBand> = Vec::new();
    let mut cursor = crate::skin::ROW_TOP;
    let mut row_tops = [0.0; 5];
    let sampler_dedicated = dedicated.contains(&Owner::Fixed(4));
    for (r, top) in row_tops.iter_mut().enumerate() {
        let (sections, machine, kind) = fixed_row(r).expect("five base rows");
        // the sampler's own plates move to its dedicated band when it has one:
        // the row keeps only its machine and its mixer strip
        let sections: &[&str] = if r == 4 && sampler_dedicated {
            &["ondamoler", "mixer5"]
        } else {
            sections
        };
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
        if dedicated.contains(&Owner::Fixed(r)) {
            emit_fx_band(
                base,
                &mut rows,
                &mut fx_bands,
                Owner::Fixed(r),
                machine,
                kind,
                cursor,
            );
            cursor += BAND_H;
        }
    }
    // everything that is not a machine row: the transport, the top strip, the
    // wood, the panel and the `+` button (the panel and the wood are resized
    // below, the `+` is repositioned after the bands). The sampler's own plates
    // are not here (they moved to its band), and neither is their foreground
    // (filed under the top strip's section in the base table, it moves with them).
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
        ) && !(sampler_dedicated
            && c.section == "pcf"
            && c.kind == "fg"
            && c.y >= crate::skin::ROW_TOP)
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
            section: section.clone(),
            y: band_y,
            height: BAND_H,
        });
        cursor += BAND_H;
        // the module's dedicated rack (Passo 5): its band below the band, never
        // moving the `+` button (D4: the button stays in the last instrument band)
        if dedicated.contains(&Owner::Module(m.id)) {
            emit_fx_band(
                base,
                &mut rows,
                &mut fx_bands,
                Owner::Module(m.id),
                &section,
                m.kind,
                cursor,
            );
            cursor += BAND_H;
        }
    }
    // the rack's `+` button follows the end of the rack (Module 5, Passo 2): with
    // no modules it stays in the 808 row's free right margin (the 909's is the MIX
    // column's since the ORB-338X 808/909 clone); with modules it moves to the last
    // band's. It is centered in its band (41 into a 115 band, as the
    // base table puts it; a collapsed band's 24 holds it centered, 4 overhanging
    // the band on each side into the margins' empty space). A dedicated band never
    // moves it (D4): it stays in the last instrument band, not below its rack.
    let add_y = if let Some(last) = bands.last() {
        last.y
            + if last.height >= BAND_H {
                41.0
            } else {
                (last.height - 32.0) / 2.0
            }
    } else if collapsed.contains(&Owner::Fixed(2)) {
        row_tops[2] - 4.0
    } else {
        row_tops[2] + 41.0
    };
    for r in &mut rows {
        if r.id == "rack.add" {
            r.y = add_y;
        }
    }
    // the panel row grows to the live height; the wood cheeks grow with it, like the
    // stretched skin's (their grain stretches, as there)
    let scale = cursor / PANEL_H;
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
        fx_bands,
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

/// A dedicated rack's label plate part, by machine kind (Module 5, Passo 5):
/// the 264 px plate with the rack's name and `→ MASTER` (`orb-ui-art`, `fx_label`).
/// The top-right corner stays clear for the rack's number display.
fn fx_label_part(kind: ModuleKind) -> &'static str {
    match kind {
        ModuleKind::Tb303 => "bg_fx_label_303",
        ModuleKind::Tr808 => "bg_fx_label_808",
        ModuleKind::Tr909 => "bg_fx_label_909",
        ModuleKind::Sampler => "bg_fx_label_s3m",
        // the dedicated rack's kinds have no band of their own, and the VSTi's
        // band comes with its slot (Passo 7): the 303's label if one ever gets here
        ModuleKind::Pcf
        | ModuleKind::Delay
        | ModuleKind::Dist
        | ModuleKind::Comp
        | ModuleKind::Vsti => "bg_fx_label_303",
    }
}

/// The control kinds a dedicated rack's band keeps from a plate.
const KEPT_FX_KINDS: &[&str] = &[
    "bg", "fg", "knob", "fader", "toggle", "vswitch", "display", "meter", "repeat",
];

/// Clones one plate into a dedicated band: the plate's controls, retargeted to
/// `target` and shifted so the plate's top-left lands at (`x0`, `y0`). With
/// `strip_only`, only the controls above the rows come along (the top strip's
/// plates, whose section also files a foreground below the rows). Returns the
/// shift, so a caller can move a stray control with the same plate.
fn clone_plate(
    base: &[Ctl],
    source: &str,
    target: &str,
    x0: f32,
    y0: f32,
    strip_only: bool,
    out: &mut Vec<Ctl>,
) -> (f32, f32) {
    let src: Vec<&Ctl> = base
        .iter()
        .filter(|c| {
            c.section == source
                && KEPT_FX_KINDS.contains(&c.kind.as_str())
                && (!strip_only || c.y < crate::skin::ROW_TOP)
        })
        .collect();
    let Some(top) = src.iter().map(|c| c.y).reduce(f32::min) else {
        return (0.0, 0.0);
    };
    let Some(left) = src.iter().map(|c| c.x).reduce(f32::min) else {
        return (0.0, 0.0);
    };
    let shift = (x0 - left, y0 - top);
    for c in src {
        let mut c = c.clone();
        c.section = target.into();
        c.id = format!("{target}.{}", c.name());
        c.x += shift.0;
        c.y += shift.1;
        out.push(c);
    }
    shift
}

/// One owner's dedicated FX band (Module 5, Passo 5): the label plate and the
/// four plates, at `y` (one row, 115). `section` is the owner's machine section
/// (`tb303_1`, `tr808`, `tb303_3`, `ondamoler` for the sampler); the plates'
/// sections are `fx_<section>_pcf|delay|dist|comp` — except the sampler's, whose
/// own plates keep their `s3m_*` ids and only move down, gaining `s3m_dist` and
/// `s3m_comp`.
fn emit_fx_band(
    base: &[Ctl],
    out: &mut Vec<Ctl>,
    fx_bands: &mut Vec<FxBand>,
    owner: Owner,
    section: &str,
    kind: ModuleKind,
    y: f32,
) {
    let ctl =
        |id: String, section: String, kind: &str, part: &str, x: f32, y: f32, w: f32, h: f32| Ctl {
            id,
            section,
            kind: kind.to_string(),
            part: part.to_string(),
            x,
            y,
            w,
            h,
            params: Default::default(),
        };
    let label_section = format!("fx_{section}");
    // the label plate: 264 px with the rack's name and `→ MASTER`
    out.push(ctl(
        format!("{label_section}.label"),
        label_section.clone(),
        "bg",
        fx_label_part(kind),
        16.0,
        y,
        264.0,
        BAND_H,
    ));
    // the owner's number, at the label's top-right below the header — the
    // sampler has none, like its bar
    if kind != ModuleKind::Sampler {
        out.push(ctl(
            format!("{label_section}.fxindex"),
            label_section.clone(),
            "display",
            "seg_0..9,seg_blank",
            240.0,
            y + 24.0,
            9.0,
            16.0,
        ));
    }
    if kind == ModuleKind::Sampler {
        // the sampler's own plates move down, ids unchanged, and gain DIST/COMP
        let shift = clone_plate(base, "s3m_pcf", "s3m_pcf", 280.0, y, false, out);
        // the s3m_pcf plate's foreground lives under the top strip's section in
        // the base table (a table quirk): it moves with the plate, retargeted
        for c in base
            .iter()
            .filter(|c| c.section == "pcf" && c.kind == "fg" && c.y >= crate::skin::ROW_TOP)
        {
            let mut c = c.clone();
            c.section = "s3m_pcf".into();
            c.id = "s3m_pcf.fg".into();
            c.x += shift.0;
            c.y += shift.1;
            out.push(c);
        }
        clone_plate(base, "s3m_delay", "s3m_delay", 362.0, y, false, out);
        clone_plate(base, "dist", "s3m_dist", 444.0, y, true, out);
        clone_plate(base, "comp", "s3m_comp", 526.0, y, true, out);
    } else {
        clone_plate(
            base,
            "pcf",
            &format!("{label_section}_pcf"),
            280.0,
            y,
            true,
            out,
        );
        clone_plate(
            base,
            "delay",
            &format!("{label_section}_delay"),
            362.0,
            y,
            true,
            out,
        );
        clone_plate(
            base,
            "dist",
            &format!("{label_section}_dist"),
            444.0,
            y,
            true,
            out,
        );
        clone_plate(
            base,
            "comp",
            &format!("{label_section}_comp"),
            526.0,
            y,
            true,
            out,
        );
    }
    fx_bands.push(FxBand {
        owner,
        y,
        height: BAND_H,
    });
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
        let l = build(&base, &[], &HashSet::new(), &HashSet::new());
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
            &HashSet::new(),
        );
        assert_eq!(l.height, PANEL_H + BAND_H);
        assert_eq!(l.bands.len(), 1);
        assert_eq!(l.bands[0].section, "tb303_3");
        assert_eq!(l.bands[0].y, PANEL_H);
        // the machine's knobs and the pattern bar's buttons, retargeted and shifted
        // (the source band's top is 165, so the shift is 740 - 165; the clone's
        // cutoff knob is the second knob of the row, at x 254.5, y 174)
        let c = l
            .rows
            .iter()
            .find(|c| c.id == "tb303_3.cutoff")
            .expect("the module's cutoff knob");
        assert_eq!((c.x, c.y), (254.5, 749.0));
        assert!(l.rows.iter().any(|c| c.id == "pattern5.pattern1"));
        // no focus area, no strip, no select, no mark, no mod window in the band
        assert!(!l.rows.iter().any(|c| c.section == "tb303_3"
            && ["row", "focus", "strip", "select", "mark", "modview"].contains(&c.kind.as_str())));
    }

    #[test]
    fn the_add_button_follows_the_last_band() {
        let base = layout::rows();
        // no modules: where the base table puts it, the 808 row's free right margin
        // (the 909's is the MIX column's since the ORB-338X 808/909 clone)
        let l = build(&base, &[], &HashSet::new(), &HashSet::new());
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (481.0, 436.0));
        // one module: after the last band, in its free right margin
        let l = build(
            &base,
            &specs(&[ModuleKind::Tb303]),
            &HashSet::new(),
            &HashSet::new(),
        );
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (481.0, PANEL_H + 41.0));
        // two modules: after the second band, not the first
        let l = build(
            &base,
            &specs(&[ModuleKind::Tb303, ModuleKind::Tr808]),
            &HashSet::new(),
            &HashSet::new(),
        );
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (481.0, PANEL_H + BAND_H + 41.0));
    }

    #[test]
    fn a_collapsed_row_is_only_its_bar() {
        let base = layout::rows();
        let collapsed: HashSet<Owner> = [Owner::Fixed(0)].into_iter().collect();
        let l = build(&base, &[], &collapsed, &HashSet::new());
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
        assert_eq!((c.x, c.y), (254.5, 198.0));
    }

    #[test]
    fn a_dedicated_rack_adds_a_band_below_its_row() {
        let base = layout::rows();
        let dedicated: HashSet<Owner> = [Owner::Fixed(2)].into_iter().collect();
        let l = build(&base, &[], &HashSet::new(), &dedicated);
        assert_eq!(l.height, PANEL_H + BAND_H);
        assert_eq!(l.fx_bands.len(), 1);
        assert_eq!(l.fx_bands[0].owner, Owner::Fixed(2));
        assert_eq!((l.fx_bands[0].y, l.fx_bands[0].height), (510.0, BAND_H));
        // the label plate and the owner's number, then the four plates cloned
        // from the top strip (the pcf plate lands at x 280, the comp ends at 608)
        let label = l
            .rows
            .iter()
            .find(|c| c.id == "fx_tr808.label")
            .expect("the rack's label plate");
        assert_eq!(
            (label.x, label.y, label.w, label.h),
            (16.0, 510.0, 264.0, 115.0)
        );
        assert!(l.rows.iter().any(|c| c.id == "fx_tr808.fxindex"));
        let freq = l
            .rows
            .iter()
            .find(|c| c.id == "fx_tr808_pcf.freq")
            .expect("the rack's pcf freq fader");
        assert_eq!((freq.x, freq.y), (284.0, 560.0));
        let comp = l
            .rows
            .iter()
            .find(|c| c.id == "fx_tr808_comp.ratio")
            .expect("the rack's comp ratio knob");
        assert_eq!((comp.x, comp.y), (536.0 + 2.0, 510.0 + 57.0));
        // 36 controls per rack (11 + 8 + 4 + 13: the pcf plate's foreground rides
        // with it) plus the 4 plate backgrounds, the label plate and the number display
        assert_eq!(
            l.rows
                .iter()
                .filter(|c| c.section.starts_with("fx_tr808"))
                .count(),
            42
        );
        // the band is not a focus row: no `row` area inside it
        assert!(
            !l.rows
                .iter()
                .any(|c| c.kind == "row" && c.y >= 510.0 && c.y < 625.0)
        );
        // the rows below moved down by one band
        assert!(
            l.rows
                .iter()
                .filter(|c| c.section == "tr909")
                .all(|c| c.y >= 625.0)
        );
    }

    #[test]
    fn a_collapsed_row_hides_its_dedicated_band() {
        let base = layout::rows();
        let dedicated: HashSet<Owner> = [Owner::Fixed(0)].into_iter().collect();
        let collapsed: HashSet<Owner> = [Owner::Fixed(0)].into_iter().collect();
        let l = build(&base, &[], &collapsed, &dedicated);
        assert_eq!(l.height, PANEL_H - (BAND_H - COLLAPSED_H));
        assert!(l.fx_bands.is_empty());
        assert!(!l.rows.iter().any(|c| c.section.starts_with("fx_tb303_1")));
    }

    #[test]
    fn the_samplers_dedicated_rack_moves_its_plates_to_the_band() {
        let base = layout::rows();
        let dedicated: HashSet<Owner> = [Owner::Fixed(4)].into_iter().collect();
        let l = build(&base, &[], &HashSet::new(), &dedicated);
        assert_eq!(l.height, PANEL_H + BAND_H);
        assert_eq!(l.fx_bands.len(), 1);
        assert_eq!((l.fx_bands[0].y, l.fx_bands[0].height), (740.0, BAND_H));
        // the sampler's own plates moved down, ids unchanged
        let freq = l
            .rows
            .iter()
            .find(|c| c.id == "s3m_pcf.freq")
            .expect("the sampler's pcf freq fader");
        assert_eq!((freq.x, freq.y), (284.0, 790.0));
        // the foreground filed under the top strip's section moved with its plate
        let fg = l
            .rows
            .iter()
            .find(|c| c.id == "s3m_pcf.fg")
            .expect("the sampler's pcf foreground");
        assert_eq!((fg.x, fg.y), (284.0, 843.0));
        assert!(!l.rows.iter().any(|c| c.id == "pcf.fg" && c.y >= 165.0));
        // and it gains DIST and COMP, cloned from the top strip
        assert!(l.rows.iter().any(|c| c.id == "s3m_dist.amount"));
        assert!(l.rows.iter().any(|c| c.id == "s3m_comp.ratio"));
        // nothing of the sampler's plates stays in the row
        assert!(
            !l.rows
                .iter()
                .any(|c| (c.section == "s3m_pcf" || c.section == "s3m_delay")
                    && c.y >= 625.0
                    && c.y < 740.0)
        );
    }

    #[test]
    fn a_modules_dedicated_rack_adds_a_band_below_its_band() {
        let base = layout::rows();
        let dedicated: HashSet<Owner> = [Owner::Module(1)].into_iter().collect();
        let l = build(
            &base,
            &specs(&[ModuleKind::Tb303]),
            &HashSet::new(),
            &dedicated,
        );
        assert_eq!(l.height, PANEL_H + 2.0 * BAND_H);
        assert_eq!(l.fx_bands.len(), 1);
        assert_eq!(l.fx_bands[0].owner, Owner::Module(1));
        assert_eq!((l.fx_bands[0].y, l.fx_bands[0].height), (855.0, BAND_H));
        let freq = l
            .rows
            .iter()
            .find(|c| c.id == "fx_tb303_3_pcf.freq")
            .expect("the module rack's pcf freq fader");
        assert_eq!((freq.x, freq.y), (284.0, 905.0));
        // the `+` button stays in the last instrument band, not below the rack
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (481.0, PANEL_H + 41.0));
    }
}
