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

use orb_engine::rack::{ModuleKind, ModuleSpec};

use crate::layout::PANEL_H;
use crate::skin::Ctl;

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
    /// The band's height in skin units (one row, 115).
    pub height: f32,
}

/// The runtime layout: the base rows plus the module bands, and the panel's live height.
#[derive(Clone, Debug)]
pub struct RackLayout {
    /// Every row of the skin, base rows first, then the bands in rack order.
    pub rows: Vec<Ctl>,
    /// The panel's live height: the base 740 plus 115 per band.
    pub height: f32,
    /// The module bands, in rack order.
    pub bands: Vec<Band>,
}

/// A module band's height in skin units: one row, like the fixed rows (`skin::ROW_H`).
pub const BAND_H: f32 = 115.0;

/// The control kinds a module band keeps from its source row.
const KEPT_MACHINE_KINDS: &[&str] = &[
    "bg", "fg", "knob", "fader", "toggle", "hswitch", "vswitch", "radio", "trigger", "grid",
    "display", "led", "meter", "area", "steps",
];

/// The control kinds a module band keeps from its pattern bar: the background, the on
/// switch and the pattern buttons (the focus area and the focus bar stay with the base
/// rack: a module band never takes the focus).
const KEPT_PATTERN_KINDS: &[&str] = &["bg", "toggle", "grid"];

/// The rows of the base table that build the rack: the base panel plus one band per
/// module, in rack order. The band's machine section is numbered after the fixed
/// machines of its kind (the first extra 303 is `tb303_3`, the first extra 808
/// `tr808_2`); its pattern bar is the next `patternN` after the base rack's four.
pub fn build(base: &[Ctl], modules: &[ModuleSpec]) -> RackLayout {
    let mut rows: Vec<Ctl> = base.to_vec();
    let mut bands = Vec::new();
    let mut cursor = PANEL_H;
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
            // effect kinds are the dedicated rack's (Passo 5), not instrument bands
            // (the VSTi kind itself lands with its slot, Passo 4)
            ModuleKind::Sampler
            | ModuleKind::Pcf
            | ModuleKind::Delay
            | ModuleKind::Dist
            | ModuleKind::Comp => continue,
        };
        pattern_n += 1;
        let pattern_section = format!("pattern{pattern_n}");
        let band_y = cursor;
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
    // no modules it stays where the base table puts it, at the 909 row's free
    // right margin (551 = 510 + 41); with modules it moves to the last band's,
    // so it is always after the last instrument
    if let Some(last) = bands.last() {
        let y = last.y + 41.0;
        for r in &mut rows {
            if r.id == "rack.add" {
                r.y = y;
            }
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
    }
}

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
            })
            .collect()
    }

    #[test]
    fn no_modules_is_the_base_panel() {
        let base = layout::rows();
        let l = build(&base, &[]);
        assert_eq!(l.height, PANEL_H);
        assert!(l.bands.is_empty());
        assert_eq!(l.rows.len(), base.len());
    }

    #[test]
    fn a_303_band_clones_the_first_303() {
        let l = build(&layout::rows(), &specs(&[ModuleKind::Tb303]));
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
        let l = build(&base, &[]);
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, 551.0));
        // one module: after the last band, centered in its free right margin
        let l = build(&base, &specs(&[ModuleKind::Tb303]));
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, PANEL_H + 41.0));
        // two modules: after the second band, not the first
        let l = build(&base, &specs(&[ModuleKind::Tb303, ModuleKind::Tr808]));
        let add = l
            .rows
            .iter()
            .find(|c| c.id == "rack.add")
            .expect("rack.add");
        assert_eq!((add.x, add.y), (551.0, PANEL_H + BAND_H + 41.0));
    }
}
