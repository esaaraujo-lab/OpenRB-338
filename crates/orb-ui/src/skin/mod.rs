//! The skin layer (task-266, docs/ui_spec.md section 22): a skin is one look of the main
//! window's panel. It gives
//! - its [`Layout`]: the panel's size in its own units, its controls (the ids every skin shares, so
//!   the model, the keys and the status line are shared too; the kind; the rectangle; the kind's
//!   geometry as parameters) and the areas the controller tests that are no single control's (the
//!   rows' focus areas, the logo, the drum machines' step strips and instrument hit areas);
//! - a renderer ([`Skin::paint`]) that draws the panel's state ([`Frame`]) at a screen place.
//!
//! One controller (`controller.rs`) runs all the input on whatever layout the current skin
//! gives; a skin has no input code. A skin may move controls, add some and lack others: a
//! control's keyboard shortcuts work whatever the skin shows. The desk and the panel's shadows
//! (`backdrop`) are drawn around any skin.
//!
//! The modern panel is [`svg::modern`]: the generic SVG renderer over one layout table
//! (`assets/ui/layout.tsv`) and one part set (the embedded `assets/ui`). The classic panel is
//! [`svg::classic`]: the same renderer over `assets/ui/classic.tsv` and the frozen
//! `assets/ui-classic` parts (the modern skin of the original build, no sampler row).

pub mod fade;
pub mod svg;
pub mod table;

use std::sync::Arc;

use egui::{Pos2, Ui, Vec2};

pub use table::{Ctl, Params};

use crate::app::View;
use crate::embed::{LIT_808, LIT_909, Lit};
use crate::model::Panel;

/// What a skin gives the controller: everything in the skin's units.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    /// The panel's size (624 x 740: the original's 624:510 plus the fork's 3-M4T1C row and
    /// the top effects strip).
    pub size: Vec2,
    /// The controls, in the order they take input and are drawn.
    pub controls: Vec<Ctl>,
    /// The drum machines' step strips (`strip`; the section names the machine).
    pub strips: Vec<Ctl>,
    /// The drum machines' instrument hit areas (`select`), in the order they are tested.
    pub selects: Vec<Ctl>,
    /// The rows' focus click areas (`row`).
    pub rows: Vec<Ctl>,
    /// The logo's click area (`logo`): it plays the mod's startup sound.
    pub logo: Option<Ctl>,
}

impl Layout {
    /// The layout of a table's rows: the `panel` row's size (required), the controls and the
    /// controller's areas.
    pub fn from_rows(rows: &[Ctl]) -> Result<Self, String> {
        let panel = rows
            .iter()
            .find(|r| r.kind == "panel")
            .ok_or("the table has no panel row (the skin's size)")?;
        let of =
            |kind: &str| -> Vec<Ctl> { rows.iter().filter(|r| r.kind == kind).cloned().collect() };
        Ok(Self {
            size: Vec2::new(panel.w, panel.h),
            controls: rows
                .iter()
                .filter(|r| table::is_control(&r.kind))
                .cloned()
                .collect(),
            strips: of("strip"),
            selects: of("select"),
            rows: of("row"),
            logo: rows.iter().find(|r| r.kind == "logo").cloned(),
        })
    }

    /// The row (0..=3) whose focus area holds `p`.
    pub fn row_at(&self, p: Pos2) -> Option<usize> {
        self.rows.iter().find(|r| r.contains(p)).and_then(Ctl::row)
    }

    /// The layout stretched to a panel `height` units high (None: no taller than this
    /// one, or not the five-row rack — the classic skin's four rows never stretch):
    /// the tall panel of the web's portrait phones, whose rows grow to fill the
    /// height instead of letterboxing — the header stays put, each row stretches
    /// vertically to `(height - ROW_TOP) / ROW_COUNT`, the wood cheeks grow to the
    /// full height.
    pub fn stretched(&self, height: f32) -> Option<Self> {
        if height <= self.size.y || self.rows.len() != ROW_COUNT {
            return None;
        }
        let row_h = (height - ROW_TOP) / ROW_COUNT as f32;
        let mut l = self.clone();
        grow_rows(&mut l.controls, row_h, height, self.size.y);
        grow_rows(&mut l.strips, row_h, height, self.size.y);
        grow_rows(&mut l.selects, row_h, height, self.size.y);
        grow_rows(&mut l.rows, row_h, height, self.size.y);
        if let Some(logo) = l.logo.as_mut() {
            grow_rows(std::slice::from_mut(logo), row_h, height, self.size.y);
        }
        l.size.y = height;
        Some(l)
    }

    /// The focused skin's layout stretched to a `height` units high (None: no taller
    /// than this one): the focused module's one row grows vertically to fill a
    /// fullscreen focus — every rectangle scales in y and h by `height / size.y`,
    /// so the module fills the window with no letterbox bands above and below it.
    /// The x positions and widths stay put (the width's scale already rules).
    pub fn stretched_focus(&self, height: f32) -> Option<Self> {
        if height <= self.size.y {
            return None;
        }
        let k = height / self.size.y;
        let mut l = self.clone();
        let grow = |rows: &mut [Ctl]| {
            for c in rows.iter_mut() {
                c.y *= k;
                c.h *= k;
            }
        };
        grow(&mut l.controls);
        grow(&mut l.strips);
        grow(&mut l.selects);
        grow(&mut l.rows);
        if let Some(logo) = l.logo.as_mut() {
            logo.y *= k;
            logo.h *= k;
        }
        l.size.y = height;
        Some(l)
    }

    /// Whether `p` is on the logo.
    pub fn on_logo(&self, p: Pos2) -> bool {
        self.logo.as_ref().is_some_and(|l| l.contains(p))
    }

    /// The instrument of the drum machine `section` (`tr808`, `tr909`) under `p`.
    pub fn select_hit(&self, section: &str, p: Pos2) -> Option<usize> {
        let areas: Vec<_> = self
            .selects
            .iter()
            .filter(|s| s.section == section)
            .map(Ctl::select_area)
            .collect();
        crate::behavior::select_hit(&areas, p.x, p.y)
    }

    /// The first control `id`.
    pub fn control(&self, id: &str) -> Option<&Ctl> {
        self.controls.iter().find(|c| c.id == id)
    }
}

/// The rows' geometry: the first row's top (below the transport and the top strip),
/// a row's height, and how many rows the panel has (the two 303s, the 808, the 909
/// and the 3-M4T1C). The same numbers as `orb-ui-art`'s; the layout tests keep them
/// in step.
pub(crate) const ROW_TOP: f32 = 165.0;
pub(crate) const ROW_H: f32 = 115.0;
pub(crate) const ROW_COUNT: usize = 5;

/// The row a section belongs to, for the tall layout: the header's sections (the
/// transport, the top strip, the wood cheeks) stay put, and each machine row grows
/// to fill the taller panel. The same table as `orb-ui-art`'s `row_of_section`
/// (the art generator owns the sections); the layout tests keep the two in step over
/// every section of the table.
pub(crate) fn row_of_section(section: &str) -> Option<usize> {
    match section {
        "pattern1" | "focus1" | "tb303_1" => Some(0),
        "pattern2" | "focus2" | "tb303_2" => Some(1),
        "pattern3" | "focus3" | "tr808" => Some(2),
        "pattern4" | "focus4" | "tr909" => Some(3),
        "ondamoler" | "mixer5" | "s3m_pcf" | "s3m_delay" => Some(4),
        _ => None,
    }
}

/// Grows the rows of a layout table from a panel `base` units high to a panel
/// `height` units high: a row's rectangles stretch vertically with the row (row
/// `r` starts at `ROW_TOP + row_h * r`, a control's offset inside its row scales
/// by `row_h / ROW_H`), so the rows tile the height with no gap between the
/// machines and every control stays aligned with its plate. The header stays
/// put, and the wood cheeks grow to the panel's full height, split across their
/// tiles (two 370 tiles per rail, each scaled by `height / base`, so the grain
/// stays seamless).
pub(crate) fn grow_rows(rows: &mut [Ctl], row_h: f32, height: f32, base: f32) {
    let k = row_h / ROW_H;
    let kw = height / base;
    for c in rows.iter_mut() {
        if let Some(r) = row_of_section(&c.section) {
            let band_top = ROW_TOP + ROW_H * r as f32;
            c.y = ROW_TOP + row_h * r as f32 + (c.y - band_top) * k;
            c.h *= k;
        }
        if c.section.starts_with("wood_") && c.kind == "bg" {
            c.y *= kw;
            c.h *= kw;
        }
    }
}

/// The panel's state a renderer draws, for one frame.
pub struct Frame<'a> {
    pub panel: &'a Panel,
    /// Whether each control of the layout shows pressed (the mouse or a computer key holds
    /// it), by index in [`Layout::controls`].
    pub pressed: &'a [bool],
    /// The egui time, seconds (the 303's lit notes).
    pub now: f64,
    /// The voices lit in the plugin's note mode (none in the standalone app).
    pub lit: &'a Lit,
    /// Whether this is the plugin's editor.
    pub plugin: bool,
    /// The controls the panel does not show (the plugin's hidden transport controls).
    pub hidden: &'a dyn Fn(&str) -> bool,
    /// The wordmark's startup animation time (None: its final state).
    pub logo_t: Option<f32>,
    /// The kit's name and splash picture (the 808's mod window).
    pub mod_name: &'a str,
    /// The 3-M4T1C row's selected lane's peak envelope (256 buckets, 0..=1), for the
    /// wave screen; None without a sample.
    pub wave: Option<&'a [f32]>,
    /// The wave screen's chop: the selected lane's slice count (0: none) and the region
    /// the lane plays, as (start, end) fractions of the sample.
    pub wave_slices: u8,
    pub wave_region: (f32, f32),
    pub splash: Option<&'a egui::TextureHandle>,
}

/// A look of the panel.
pub trait Skin: Send + Sync {
    /// The skin's layout, which the controller runs the input on.
    fn layout(&self) -> &Layout;

    /// The skin stretched to a panel `height` units high (None: the skin does not
    /// stretch, or the height is no taller than this layout): the tall panel of the
    /// web's portrait phones, whose rows grow to fill the height. The classic skin's
    /// bitmaps cannot grow, so it never stretches; the crossfade keeps both skins
    /// stretched alike so they stay aligned.
    fn stretched(&self, height: f32) -> Option<Arc<dyn Skin>> {
        let _ = height;
        None
    }

    /// The skin of only the row `row` (None: the skin does not focus, or has no such
    /// row): the focus mode's one module alone, rebased to its own bounding box. The
    /// classic skin's bitmaps cannot split, so it never focuses.
    fn focused(&self, row: usize) -> Option<Arc<dyn Skin>> {
        let _ = row;
        None
    }

    /// The focused skin stretched to a panel `height` units high (None: the skin
    /// does not focus-stretch, or the height is no taller than this layout): the
    /// focused module's one row grows to fill a fullscreen focus, no letterbox
    /// bands. The classic skin never focuses, so it never stretches this way.
    fn stretched_focus(&self, height: f32) -> Option<Arc<dyn Skin>> {
        let _ = height;
        None
    }

    /// Draws the panel's state at `view` (the skin's rectangle on screen).
    fn paint(&self, ui: &mut Ui, view: &View, frame: &Frame);

    /// Draws the panel over what is already drawn, with opacity `alpha` (0..=1): the
    /// crossfade's overlay (task-268). A skin that paints as a whole fades with the
    /// opacity; the default draws nothing for a part alpha.
    fn paint_over(&self, ui: &mut Ui, view: &View, frame: &Frame, alpha: f32) {
        if alpha >= 1.0 {
            self.paint(ui, view, frame);
        }
    }
}

/// A drum machine's selection mark: whether its instrument is the selected one and whether its
/// voice is lit in the plugin's note mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mark {
    pub selected: bool,
    pub lit: bool,
}

/// The state of the selection mark `slot` of the drum machine `section` (`tr808`, `tr909`):
/// on the 808 the legend's chips (`upper` false, 0..=11) and the upper labels' (`upper`, the
/// slots 3..=7 as 0..=4); on the 909 its instruments 0..=11. The 808's selected instrument
/// shows on the upper label when its shared slot's switch is up; a lit voice shows on the chip
/// of the sound played (task-202): the legend's 1..=11, then the upper labels.
pub fn mark(panel: &Panel, lit: &Lit, section: &str, upper: bool, slot: usize) -> Mark {
    if section == "tr808" {
        let i = panel.inst808.min(11);
        let up =
            (3..=7).contains(&i) && panel.switch_position(&format!("tr808.slot{i}_switch")) == 0;
        let selected = (up, if up { i - 3 } else { i }) == (upper, slot);
        let lit = if upper {
            lit.mask[LIT_808] & 1 << (slot + 11) != 0
        } else if slot == 0 {
            lit.ac[LIT_808]
        } else {
            slot <= 11 && lit.mask[LIT_808] & 1 << (slot - 1) != 0
        };
        Mark { selected, lit }
    } else {
        let selected = !upper && panel.inst909.min(11) == slot;
        let lit = !upper
            && if slot == 0 {
                lit.ac[LIT_909]
            } else {
                slot <= 11 && lit.mask[LIT_909] & 1 << (slot - 1) != 0
            };
        Mark { selected, lit }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marks_follow_the_selection_and_the_lit_voices() {
        let mut p = Panel::new();
        let none = Lit::default();
        p.inst808 = 1;
        assert!(mark(&p, &none, "tr808", false, 1).selected);
        assert!(!mark(&p, &none, "tr808", false, 2).selected);
        // LT (3) on the upper label when its slot's switch is up (0)
        p.inst808 = 3;
        p.set_switch("tr808.slot3_switch", 0);
        assert!(mark(&p, &none, "tr808", true, 0).selected);
        assert!(!mark(&p, &none, "tr808", false, 3).selected);
        p.set_switch("tr808.slot3_switch", 1);
        assert!(mark(&p, &none, "tr808", false, 3).selected);
        // the lit sounds: bit b is the legend's chip b + 1 up to 10, then the upper labels
        let mut lit = Lit::default();
        lit.mask[LIT_808] = 1 << 0 | 1 << 11;
        lit.ac[LIT_909] = true;
        lit.mask[LIT_909] = 1 << 10;
        assert!(mark(&p, &lit, "tr808", false, 1).lit);
        assert!(mark(&p, &lit, "tr808", true, 0).lit);
        assert!(!mark(&p, &lit, "tr808", false, 0).lit);
        assert!(mark(&p, &lit, "tr909", false, 0).lit);
        assert!(mark(&p, &lit, "tr909", false, 11).lit);
        p.inst909 = 4;
        assert!(mark(&p, &lit, "tr909", false, 4).selected);
    }

    #[test]
    fn a_focused_layout_stretches_vertically_only() {
        let focused = crate::skin::svg::modern()
            .focused_skin(2)
            .expect("the modern skin focuses the 808");
        let base = focused.layout().size;
        assert!(base.y > 0.0);
        assert!(focused.layout().stretched_focus(base.y).is_none());
        assert!(focused.layout().stretched_focus(base.y - 1.0).is_none());
        let height = base.y * 2.0;
        let grown = focused
            .layout()
            .stretched_focus(height)
            .expect("twice as tall stretches");
        assert_eq!(grown.size, Vec2::new(base.x, height));
        // every rectangle scales in y and h by 2, x and w stay put
        for (a, b) in focused.layout().controls.iter().zip(grown.controls.iter()) {
            assert_eq!((b.x, b.w), (a.x, a.w), "{}", a.id);
            assert_eq!((b.y, b.h), (a.y * 2.0, a.h * 2.0), "{}", a.id);
        }
        assert_eq!(grown.controls.len(), focused.layout().controls.len());
        assert_eq!(grown.rows.len(), focused.layout().rows.len());
    }
}
