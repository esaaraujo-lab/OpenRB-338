//! The drop-down menu of the bass synths' RNDM buttons (the GENERATE menu): the parameters of
//! the random note generator. A press of the button opens its synth's menu under it and a
//! second press closes it; Escape and a click outside close it too.
//!
//! The menu (the ORB-338X fork's third design, the user's `assets/mockup/randomizer.svg`,
//! 143 x 100) is a black table with rounded corners and gray lines under the first four rows.
//! A wide left column holds the choices, a narrow right column what they are for; the last row,
//! under the lines, holds RESET, UNDO and REDO. Every choice reads in one of three colors:
//! gray while it cannot be used yet, white when it can, green once chosen or done (the text
//! only, on the menu's black), so the menu shows the next step by itself:
//!
//! 1. SCALE | KEY: a press opens the field's list under it (the mouse wheel or the slider scroll
//!    it); a press on an item chooses it. SCALE first, then KEY; 303 2 is offered only what fits
//!    303 1 (`scale.rs`). The 303's keys of the chosen scale are lit light cyan (the `key_*_scale`
//!    parts, post-merge; `glows`).
//! 2. Five buttons, UP (up arrow), DOWN (down arrow), ACCENT (>), SLIDE (a slash) and NOTE (a note;
//!    drawn as text here: the art's `gen_sym_*` parts do not exist yet, post-merge), usable once
//!    the scale and key are chosen; then GENERATE, usable once a button is chosen: it writes the
//!    chosen fields of the synth's pattern anew in the scale (`random.rs`).
//! 3. The same five buttons and ALTER, usable once GENERATE has run: it moves the chosen fields of
//!    the steps to other steps along one random chain (`random::alter`).
//! 4. Five buttons, -2, -1, ?, +1 and +2 (one at a time) and SHIFT, usable once GENERATE has run:
//!    it moves the whole pattern that many steps around in a ring (`?`: a random 1 to 15 steps;
//!    `random::rotate`).
//! 5. RESET at the left, in red: the menu as it starts (the pattern stays); UNDO and REDO at the
//!    right: the pattern before (after) the last GENERATE, ALTER or SHIFT, usable while there is
//!    one.
//!
//! An action's name is green once it ran with the buttons chosen now; a change of its buttons
//! makes it white again.
//!
//! The menu is anchored to the RNDM button (`tb303_N.generate`); until the panel's redraw
//! lands that button (post-merge with `web-303-mockup-fix`), it anchors provisionally to the
//! `edit_step` display's rectangle, right edges aligned. The trigger is `toggle_generate`,
//! wired to the same id in the controller, so the menu works as soon as the button exists.

use egui::{
    self, Align2, Color32, CornerRadius, FontId, Key, Modifiers, Pos2, Rect, Sense, Stroke, Ui,
    Vec2,
};

use crate::app::{App, View};
use crate::palette::{INK, INK_DIM, SLATE_DARK};
use crate::random;
use crate::rgen::{GenState, LfoState};
use crate::rng::Rng;
use crate::scale::{self, KEYS, SCALES, ScaleKeys};
use crate::skin::Layout;

/// The actions in the right column of rows 2 to 4, by `Op`.
pub const ACTIONS: [&str; 3] = ["Generate", "Alter", "Shift"];
/// The rows: SCALE/KEY, the three actions' rows, and RESET/UNDO/REDO.
pub const ROW_COUNT: usize = 5;
/// The menu's size in panel pixels.
pub const MENU_W: f32 = 143.0;
pub const MENU_H: f32 = 100.0;
/// The top and the height of each row, from the menu's top (the text sits in the middle; the
/// lines are at the bottoms of the first four rows, and the last row is lower down).
pub const ROW_Y: [f32; ROW_COUNT] = [3.5, 20.5, 37.5, 54.5, 76.0];
pub const ROW_H: [f32; ROW_COUNT] = [17.0, 17.0, 17.0, 17.0, 24.0];
/// Where the left column (the scale, the five buttons) and the right one (the key note, the
/// actions) start, from the menu's left, and their widths, the menu's margins of 4 left out.
pub const COL_X: [f32; 2] = [4.0, 88.5];
pub const COL_W: [f32; 2] = [84.5, 50.5];
/// The last row's buttons: RESET, UNDO, REDO, where each starts and its width.
pub const BOTTOM_X: [f32; 3] = [4.0, 71.5, 105.5];
pub const BOTTOM_W: [f32; 3] = [33.0, 34.0, 34.0];
/// The slot (left to right) of each of GENERATE's and ALTER's buttons, by `random::PARAMS`
/// (DOWN, UP, ...): the drawing has UP first.
pub const SLOT: [usize; 5] = [1, 0, 2, 3, 4];
/// The size of the words and of SHIFT's steps, and the space added between letters.
const TEXT_SIZE: f32 = 7.0;
const STEP_SIZE: f32 = 8.0;
const TRACKING: f32 = 0.35;
/// The size of GENERATE's and ALTER's button symbols (text glyphs, see `SYMBOLS`).
const SYMBOL_SIZE: f32 = 10.0;
/// How far apart the two drawings of a word are (they make it bold).
const BOLD: f32 = 0.3;
/// The last row's buttons.
pub const RESET: &str = "Reset";
pub const UNDO: &str = "Undo";
pub const REDO: &str = "Redo";
/// The menu's corner radius in panel pixels.
const CORNER: f32 = 4.5;
/// The undo steps kept per synth.
const UNDO_DEPTH: usize = 64;
/// The height of a list's item in panel pixels.
pub const CELL_H: f32 = 14.0;
/// How far short of the menu's edges the lines stop, in panel pixels.
const LINE_INSET: f32 = 4.0;
/// The space between the button's bottom edge and the menu, in panel pixels.
const GAP: f32 = 2.0;
/// The items a list shows at once, and the width of its slider (panel pixels).
pub const LIST_ROWS: usize = 5;
const SLIDER_W: f32 = 5.0;
/// RESET's red (the drawing's).
pub const RED: Color32 = Color32::from_rgb(0xe2, 0x41, 0x3b);
/// A chosen or done choice (the drawing's green).
pub const GREEN: Color32 = Color32::from_rgb(0x4a, 0xcf, 0x62);
/// The lines between the rows and the columns.
const LINE: Color32 = Color32::from_gray(0x5a);
const FILL: Color32 = Color32::BLACK;
/// A field that cannot be used yet.
const OFF: Color32 = Color32::from_gray(0x55);
const LIST_FILL: Color32 = Color32::from_gray(0x14);

/// The rows of five buttons and their actions: GENERATE makes new values, ALTER moves the values
/// there are to other steps, SHIFT (`Move`) moves the whole pattern (one button at a time).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Random = 0,
    Alter = 1,
    Move = 2,
}

impl Op {
    pub const ALL: [Op; 3] = [Op::Random, Op::Alter, Op::Move];

    /// The menu row (0 is SCALE/KEY).
    pub fn row(self) -> usize {
        1 + self as usize
    }

    /// The action's name in the right column.
    pub fn name(self) -> &'static str {
        ACTIONS[self as usize]
    }
}

/// Row 1's two fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Scale,
    Key,
}

/// An open list: whose field, how far it is scrolled (in items) and, while the slider's thumb
/// is dragged, where on the thumb it was grabbed (screen points from its top).
#[derive(Clone, Copy, Debug)]
pub struct List {
    pub synth: usize,
    pub field: Field,
    pub scroll: f32,
    grab: Option<f32>,
}

/// The synth (0 for the upper, 1 for the lower) whose GENERATE button `id` is, if it is one.
pub fn synth_of(id: &str) -> Option<usize> {
    match id {
        "tb303_1.generate" => Some(0),
        "tb303_2.generate" => Some(1),
        _ => None,
    }
}

/// Whether the control `id` is one of the 303's keys (`tb303_N.keyM`, not its LED) whose note is
/// in its synth's chosen scale.
pub fn glows(sk: &ScaleKeys, id: &str) -> bool {
    let Some((sec, name)) = id.split_once('.') else {
        return false;
    };
    let synth = match sec {
        "tb303_1" => 0,
        "tb303_2" => 1,
        _ => return false,
    };
    let Some(n) = name
        .strip_prefix("key")
        .and_then(|n| n.parse::<usize>().ok())
    else {
        return false;
    };
    sk.get(synth).mask().is_some_and(|m| scale::key_in(m, n))
}

/// The items of a list: the indexes into `SCALES` or `KEYS`.
fn options(sk: &ScaleKeys, synth: usize, field: Field) -> Vec<usize> {
    match field {
        Field::Scale => sk.scale_options(synth),
        Field::Key => sk.key_options(synth),
    }
}

/// Whether a synth's field has something to choose.
pub(crate) fn usable(sk: &ScaleKeys, synth: usize, field: Field) -> bool {
    !options(sk, synth, field).is_empty()
}

/// A name as the menus show it: each word's first letter capital, the rest small
/// ("HARM MINOR" is "Harm Minor", "MINOR 3RD" "Minor 3rd").
pub fn title_case(name: &str) -> String {
    let mut first = true;
    name.chars()
        .map(|c| {
            let c = if first {
                c.to_ascii_uppercase()
            } else {
                c.to_ascii_lowercase()
            };
            first = c == ' ';
            c
        })
        .collect()
}

fn item_name(field: Field, i: usize) -> &'static str {
    match field {
        Field::Scale => SCALES[i].0,
        Field::Key => KEYS[i],
    }
}

/// The position of the frame's primary press, if the pointer went down this frame.
fn primary_press(i: &egui::InputState) -> Option<Pos2> {
    i.events.iter().find_map(|e| match *e {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            ..
        } => Some(pos),
        _ => None,
    })
}

impl App {
    /// Whether row `row` (0 is SCALE/KEY) of a synth's menu is done: the scale and key note
    /// chosen, or the row's action run with the buttons chosen now (its name green).
    pub fn row_done(&self, synth: usize, row: usize) -> bool {
        match row {
            0 => self.scale_keys.get(synth).mask().is_some(),
            _ => Op::ALL
                .into_iter()
                .any(|op| op.row() == row && self.op_done[op as usize][synth]),
        }
    }

    // ---- the GENERATE, ALTER and SHIFT rows -----------------------------------------------

    /// A synth's chosen buttons of a row, indexed by `random::PARAMS` (SHIFT: `random::MOVES`).
    pub fn op_selection(&self, synth: usize, op: Op) -> [bool; 5] {
        self.op_sel[op as usize][synth]
    }

    /// Whether GENERATE has run on the synth since its menu started (or was reset): ALTER and
    /// SHIFT wait for it.
    pub fn generated(&self, synth: usize) -> bool {
        self.generated[synth]
    }

    /// RESET: the synth's menu back to how it starts: no scale or key note (303 2's goes too
    /// when it is 303 1's), no button chosen, no action done, ALTER and SHIFT waiting for
    /// GENERATE again. The pattern and the UNDO steps stay.
    pub fn reset_generate(&mut self, synth: usize) {
        self.scale_keys.clear(synth);
        for op in Op::ALL {
            self.op_sel[op as usize][synth] = [false; 5];
            self.op_done[op as usize][synth] = false;
        }
        self.generated[synth] = false;
        if synth == 0 && self.scale_keys.get(1).mask().is_none() {
            // 303 2 lost its scale with 303 1's: its GENERATE row waits too
            self.op_done[Op::Random as usize][1] = false;
        }
        self.generate_list = None;
    }

    /// The panel rectangle of RESET: the last row's left button.
    pub fn reset_rect(&self, synth: usize, layout: &Layout) -> Option<(f32, f32, f32, f32)> {
        self.bottom_rect(synth, 0, layout)
    }

    /// The panel rectangle of the last row's button `i` (RESET, UNDO, REDO).
    fn bottom_rect(&self, synth: usize, i: usize, layout: &Layout) -> Option<(f32, f32, f32, f32)> {
        let (x, y, ..) = self.generate_rect(synth, layout)?;
        let last = ROW_COUNT - 1;
        Some((x + BOTTOM_X[i], y + ROW_Y[last], BOTTOM_W[i], ROW_H[last]))
    }

    /// The panel rectangle of UNDO (`redo` false) or REDO: the last row's right buttons.
    pub fn undo_rect(
        &self,
        synth: usize,
        redo: bool,
        layout: &Layout,
    ) -> Option<(f32, f32, f32, f32)> {
        self.bottom_rect(synth, if redo { 2 } else { 1 }, layout)
    }

    /// Restarts the random numbers from `seed` (tests).
    pub fn set_random_seed(&mut self, seed: u64) {
        self.rng = Rng::from_seed(seed);
    }

    /// Whether a row's buttons can be chosen: GENERATE's once the synth's scale and key note
    /// are (it makes notes of the scale), ALTER's and SHIFT's once GENERATE has run.
    pub fn op_usable(&self, synth: usize, op: Op) -> bool {
        match op {
            Op::Random => self.scale_keys.get(synth).mask().is_some(),
            _ => self.generated[synth],
        }
    }

    /// Whether a row's action can be pressed: its buttons usable and one of them chosen.
    pub fn action_usable(&self, synth: usize, op: Op) -> bool {
        self.op_usable(synth, op) && self.op_sel[op as usize][synth].iter().any(|&o| o)
    }

    /// A press on GENERATE, ALTER or SHIFT: runs the row on the synth's pattern with its chosen
    /// buttons (an UNDO step), and the action's name turns green. Nothing while it is gray.
    pub fn press_op(&mut self, synth: usize, op: Op) {
        self.generate_list = None;
        if !self.action_usable(synth, op) {
            return;
        }
        let on = self.op_sel[op as usize][synth];
        let before = self.panel.pattern_303(synth);
        let mut steps = before;
        match op {
            Op::Random => {
                let mask = self.scale_keys.get(synth).mask();
                random::randomize(&mut steps, on, mask, &mut self.rng);
                self.generated[synth] = true;
            }
            Op::Alter => random::alter(&mut steps, on, &mut self.rng),
            Op::Move => {
                let choice = on.iter().position(|&o| o).unwrap_or(random::MOVE_RANDOM);
                random::rotate(&mut steps, random::move_offset(choice, &mut self.rng));
            }
        }
        self.op_done[op as usize][synth] = true;
        if steps != before {
            let pattern = self.panel.rows[synth].pattern;
            let undo = &mut self.gen_undo[synth];
            undo.push((pattern, before));
            if undo.len() > UNDO_DEPTH {
                undo.remove(0);
            }
            self.gen_redo[synth].clear();
            self.panel.set_pattern_303(synth, steps);
        }
    }

    /// A press on one of a row's five buttons, while the row is usable: turns it on or off
    /// (SHIFT's one at a time); the row's action is then not done with the new choice.
    pub fn press_op_param(&mut self, synth: usize, op: Op, param: usize) {
        self.generate_list = None;
        if !self.op_usable(synth, op) {
            return;
        }
        let sel = &mut self.op_sel[op as usize][synth];
        let on = !sel[param];
        if op == Op::Move {
            *sel = [false; 5];
        }
        sel[param] = on;
        self.op_done[op as usize][synth] = false;
    }

    /// Whether UNDO (`redo` false) or REDO has a step for the synth.
    pub fn can_undo(&self, synth: usize, redo: bool) -> bool {
        if redo {
            !self.gen_redo[synth].is_empty()
        } else {
            !self.gen_undo[synth].is_empty()
        }
    }

    /// UNDO (`redo` false): the pattern before the synth's last GENERATE, ALTER or SHIFT, put
    /// back into the pattern it changed; REDO: the change again. Nothing without a step.
    pub fn undo_generate(&mut self, synth: usize, redo: bool) {
        self.generate_list = None;
        let (from, to) = if redo {
            (&mut self.gen_redo[synth], &mut self.gen_undo[synth])
        } else {
            (&mut self.gen_undo[synth], &mut self.gen_redo[synth])
        };
        let Some((pattern, steps)) = from.pop() else {
            return;
        };
        to.push((pattern, self.panel.synth[synth].patterns[pattern as usize]));
        self.panel.set_pattern_303_at(synth, pattern, steps);
    }

    /// The panel rectangle of a row's action (the right column).
    pub fn op_label_rect(
        &self,
        synth: usize,
        op: Op,
        layout: &Layout,
    ) -> Option<(f32, f32, f32, f32)> {
        let (x, y, ..) = self.generate_rect(synth, layout)?;
        let r = op.row();
        Some((x + COL_X[1], y + ROW_Y[r], COL_W[1], ROW_H[r]))
    }

    /// The panel rectangle of a row's button `param` (the left column split in five; GENERATE's
    /// and ALTER's in the order of `SLOT`).
    pub fn op_button_rect(
        &self,
        synth: usize,
        op: Op,
        param: usize,
        layout: &Layout,
    ) -> Option<(f32, f32, f32, f32)> {
        let (x, y, ..) = self.generate_rect(synth, layout)?;
        let w = COL_W[0] / random::PARAMS.len() as f32;
        let slot = if op == Op::Move { param } else { SLOT[param] };
        let r = op.row();
        Some((x + COL_X[0] + w * slot as f32, y + ROW_Y[r], w, ROW_H[r]))
    }

    /// The synth whose menu is open, if any.
    pub fn generate_open(&self) -> Option<usize> {
        self.generate_open
    }

    /// The open list's synth and field, if any.
    pub fn generate_list(&self) -> Option<(usize, Field)> {
        self.generate_list.map(|l| (l.synth, l.field))
    }

    /// The scale and key note of both synths.
    pub fn scale_keys(&self) -> &ScaleKeys {
        &self.scale_keys
    }

    /// The GENERATE menu's settings of both synths, as the `RGEN` chunk keeps them:
    /// the menu's choices and the panel's LFOs and mixer SOLO.
    pub fn gen_state(&self) -> GenState {
        GenState {
            scale_keys: self.scale_keys,
            sel: self.op_sel,
            done: self.op_done,
            generated: self.generated,
            drum_gain: self.drum_gain,
            lfo: std::array::from_fn(|k| {
                std::array::from_fn(|p| {
                    let name = crate::model::LFO_PARAMS[p];
                    let rate = self
                        .panel
                        .value(&format!("tb303_{}.{name}_lfo", k + 1))
                        .unwrap_or(64);
                    let amount = self
                        .panel
                        .value(&format!("tb303_{}.{name}_amt", k + 1))
                        .unwrap_or(0);
                    LfoState {
                        rate,
                        amount,
                        mode: self.panel.lfo_mode[k][p],
                    }
                })
            }),
            solo: self.panel.solo,
            mute: self.panel.mute,
        }
    }

    /// Sets the GENERATE menu as a song kept it (an empty state for a song without one); the
    /// menu's open list is let go, and the UNDO steps were the other song's.
    pub fn set_gen_state(&mut self, state: GenState) {
        self.scale_keys = state.scale_keys;
        self.op_sel = state.sel;
        self.op_done = state.done;
        self.generated = state.generated;
        self.drum_gain = state.drum_gain;
        // the LFOs and the mixer SOLO and MUTE come with the song too: the panel
        // holds them as UI state, so the song's values go back onto its knobs and
        // mode buttons and its solo and mute arrays (an LFO knob stores UI state
        // only and sends nothing). The runners stop first, so no stale base
        // survives a song change.
        self.lfo_reset_knobs();
        for k in 0..2 {
            for p in 0..5 {
                let l = state.lfo[k][p];
                let name = crate::model::LFO_PARAMS[p];
                self.panel.set_knob(
                    &format!("tb303_{}.{name}_lfo", k + 1),
                    crate::behavior::knob_from_engine(i32::from(l.rate)),
                );
                self.panel.set_knob(
                    &format!("tb303_{}.{name}_amt", k + 1),
                    crate::behavior::knob_from_engine(i32::from(l.amount)),
                );
                self.panel.lfo_mode[k][p] = l.mode;
            }
        }
        // the MUTE intent comes with the song too — except for a song that never
        // muted or soloed anything (an old song, or one without the lines): there
        // the lamps are the truth, a channel the song has off loads as muted, and
        // a mute the song saved as a resolved enable would otherwise be lost
        // (a channel silenced by a SOLO is not a muted channel).
        if state.solo.iter().all(|s| !s) && state.mute.iter().all(|s| !s) {
            self.panel.lamps_loaded();
        } else {
            self.panel.mute = state.mute;
            self.panel.solo = state.solo;
            self.panel.apply_channels();
        }
        self.generate_list = None;
        self.gen_undo = Default::default();
        self.gen_redo = Default::default();
    }

    /// The current song's GENERATE settings onto the panel (the GENERATE menu, the
    /// LFO knobs and modes, the mixer SOLO/MUTE) and the `.rbsx` lines kept: an
    /// `.rbsx`'s OGEN chunk first (its settings win over the RGEN chunk), else the
    /// RGEN chunk; a song with neither starts with the menu empty. A plugin's
    /// editor takes them from the plugin (which decoded them on load); the
    /// standalone reads them from the document.
    pub(crate) fn apply_song_gen_state(&mut self) {
        let (gen_state, ogen) = if self.is_plugin() {
            let Some(e) = self.embed() else {
                return;
            };
            (e.gen_state(), e.ogen())
        } else {
            let ogen = crate::rbsx::split(&mut self.doc.source);
            let gen_state = ogen
                .as_ref()
                .map(|(gen_state, _)| gen_state.clone())
                .or_else(|| {
                    self.doc
                        .source
                        .rgen
                        .as_ref()
                        .map(|r| crate::rgen::decode(&r.lines))
                })
                .unwrap_or_default();
            (gen_state, ogen.map(|(_, ogen)| ogen))
        };
        self.ogen = ogen;
        self.set_gen_state(gen_state);
    }

    /// The panel rectangle (x, y, w, h) of a synth's GENERATE button: the `tb303_N.generate`
    /// control, or, until the panel's redraw lands it, the `edit_step` display's rectangle as
    /// the provisional anchor.
    fn generate_button(&self, synth: usize, layout: &Layout) -> Option<(f32, f32, f32, f32)> {
        let id = format!("tb303_{}.generate", synth + 1);
        let found = layout.controls.iter().find(|c| c.id == id).or_else(|| {
            layout
                .controls
                .iter()
                .find(|c| c.id == format!("tb303_{}.edit_step", synth + 1))
        })?;
        Some((found.x, found.y, found.w, found.h))
    }

    /// The menu's panel rectangle (x, y, w, h): under the button, the right edges aligned.
    pub fn generate_rect(&self, synth: usize, layout: &Layout) -> Option<(f32, f32, f32, f32)> {
        let (bx, by, bw, bh) = self.generate_button(synth, layout)?;
        Some((bx + bw - MENU_W, by + bh + GAP, MENU_W, MENU_H))
    }

    /// The panel rectangle of row 1's scale field (the left column) or key field (the right).
    pub fn field_rect(
        &self,
        synth: usize,
        field: Field,
        layout: &Layout,
    ) -> Option<(f32, f32, f32, f32)> {
        let (x, y, ..) = self.generate_rect(synth, layout)?;
        Some(match field {
            Field::Scale => (x + COL_X[0], y + ROW_Y[0], COL_W[0], ROW_H[0]),
            Field::Key => (x + COL_X[1], y + ROW_Y[0], COL_W[1], ROW_H[0]),
        })
    }

    /// The panel rectangle of a field's list, under the field; None when it has no items.
    pub fn list_rect(
        &self,
        synth: usize,
        field: Field,
        layout: &Layout,
    ) -> Option<(f32, f32, f32, f32)> {
        let n = options(&self.scale_keys, synth, field).len();
        if n == 0 {
            return None;
        }
        let (x, y, w, h) = self.field_rect(synth, field, layout)?;
        Some((x, y + h, w, CELL_H * n.min(LIST_ROWS) as f32))
    }

    /// A press on a field: opens its list (scrolled to the chosen item), or closes it when it
    /// is open. A field with nothing to offer (303 2 before 303 1, a key before a scale) does
    /// nothing.
    pub fn press_field(&mut self, synth: usize, field: Field) {
        if self
            .generate_list
            .is_some_and(|l| l.synth == synth && l.field == field)
        {
            self.generate_list = None;
            return;
        }
        let items = options(&self.scale_keys, synth, field);
        if items.is_empty() {
            self.generate_list = None;
            return;
        }
        let chosen = match field {
            Field::Scale => self.scale_keys.get(synth).scale,
            Field::Key => self.scale_keys.get(synth).key,
        };
        let at = chosen.and_then(|c| items.iter().position(|&i| i == c));
        let max = items.len().saturating_sub(LIST_ROWS) as f32;
        let scroll = at.map_or(0.0, |a| (a as f32 - 2.0).clamp(0.0, max));
        self.generate_list = Some(List {
            synth,
            field,
            scroll,
            grab: None,
        });
    }

    /// Chooses the open list's item at `row` (0 is the list's first item) and closes the list.
    pub fn choose_item(&mut self, row: usize) {
        let Some(l) = self.generate_list else {
            return;
        };
        let items = options(&self.scale_keys, l.synth, l.field);
        if let Some(&i) = items.get(row) {
            match l.field {
                Field::Scale => self.scale_keys.set_scale(l.synth, i),
                Field::Key => self.scale_keys.set_key(l.synth, i),
            };
        }
        self.generate_list = None;
    }

    /// Draws the open menu (and its open list) above the panel, after the panel's controls (so
    /// a press of the button has already opened or closed it this frame), and takes its input.
    pub(crate) fn generate_ui(&mut self, ui: &Ui, view: &View, layout: &Layout) {
        let Some(k) = self.generate_open else {
            return;
        };
        // a change of the menu's settings is a change of the song (an RGEN chunk keeps them)
        let before = self.gen_state();
        self.generate_menu(view, k, ui.ctx().clone(), layout);
        if self.gen_state() != before {
            self.doc.modified = true;
        }
    }

    /// [`App::generate_ui`] for the open menu of synth `k`.
    fn generate_menu(&mut self, view: &View, k: usize, ctx: egui::Context, layout: &Layout) {
        let (Some((x, y, w, h)), Some((bx, by, bw, bh))) = (
            self.generate_rect(k, layout),
            self.generate_button(k, layout),
        ) else {
            return;
        };
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if self.generate_list.is_some() {
                self.generate_list = None;
            } else {
                self.generate_open = None;
            }
            return;
        }
        let menu = view.rect(x, y, w, h);
        let button = view.rect(bx, by, bw, bh);
        let screen = |r: Option<(f32, f32, f32, f32)>| r.map(|(x, y, w, h)| view.rect(x, y, w, h));
        let scale_field = screen(self.field_rect(k, Field::Scale, layout)).unwrap_or(Rect::NOTHING);
        let key_field = screen(self.field_rect(k, Field::Key, layout)).unwrap_or(Rect::NOTHING);
        let reset = screen(self.reset_rect(k, layout)).unwrap_or(Rect::NOTHING);
        let undo = screen(self.undo_rect(k, false, layout)).unwrap_or(Rect::NOTHING);
        let redo = screen(self.undo_rect(k, true, layout)).unwrap_or(Rect::NOTHING);
        let list_rect = self
            .generate_list
            .and_then(|l| screen(self.list_rect(l.synth, l.field, layout)));
        // GENERATE's, ALTER's and SHIFT's actions and buttons, indexed by `Op`
        let op_labels: [Rect; 3] =
            Op::ALL.map(|op| screen(self.op_label_rect(k, op, layout)).unwrap_or(Rect::NOTHING));
        let op_buttons: [[Rect; 5]; 3] = Op::ALL.map(|op| {
            std::array::from_fn(|i| {
                screen(self.op_button_rect(k, op, i, layout)).unwrap_or(Rect::NOTHING)
            })
        });

        let (pressed, down, hover, wheel) = ctx.input(|i| {
            (
                primary_press(i),
                i.pointer.primary_down(),
                i.pointer.hover_pos(),
                i.smooth_scroll_delta.y,
            )
        });

        if let Some(p) = pressed {
            let label = Op::ALL
                .into_iter()
                .find(|&op| op_labels[op as usize].contains(p));
            let param = Op::ALL.into_iter().find_map(|op| {
                op_buttons[op as usize]
                    .iter()
                    .position(|b| b.contains(p))
                    .map(|i| (op, i))
            });
            match list_rect {
                Some(lr) if lr.contains(p) => self.press_list(lr, p, view),
                _ if scale_field.contains(p) => self.press_field(k, Field::Scale),
                _ if key_field.contains(p) => self.press_field(k, Field::Key),
                _ if reset.contains(p) => self.reset_generate(k),
                _ if undo.contains(p) => self.undo_generate(k, false),
                _ if redo.contains(p) => self.undo_generate(k, true),
                _ if label.is_some() => self.press_op(k, label.unwrap_or(Op::Random)),
                _ if param.is_some() => {
                    let (op, i) = param.unwrap_or((Op::Random, 0));
                    self.press_op_param(k, op, i);
                }
                _ => {
                    self.generate_list = None;
                    if !menu.contains(p) && !button.contains(p) {
                        self.generate_open = None;
                        return;
                    }
                }
            }
        }
        if let Some(lr) = list_rect {
            self.scroll_list(lr, view, down, hover, wheel);
        }

        let sk = self.scale_keys;
        // gray: not usable yet; white: usable; green: chosen or done
        let ink = |usable: bool| if usable { INK } else { OFF };
        let actions: [(Rect, &str, Color32, bool); 3] = Op::ALL.map(|op| {
            let done = self.op_done[op as usize][k] && self.op_usable(k, op);
            let color = if done {
                GREEN
            } else {
                ink(self.action_usable(k, op))
            };
            (op_labels[op as usize], op.name(), color, done)
        });
        let buttons: [[(Rect, bool, Color32); 5]; 3] = Op::ALL.map(|op| {
            let usable = self.op_usable(k, op);
            std::array::from_fn(|i| {
                let on = self.op_sel[op as usize][k][i] && usable;
                let color = if on { GREEN } else { ink(usable) };
                (op_buttons[op as usize][i], on, color)
            })
        });
        let bottom = [
            (reset, RESET, RED, false),
            (undo, UNDO, ink(self.can_undo(k, false)), false),
            (redo, REDO, ink(self.can_undo(k, true)), false),
        ];
        egui::Area::new(egui::Id::unique(("orb_generate_menu", k)))
            .order(egui::Order::Foreground)
            .fixed_pos(menu.min)
            .constrain(false)
            // solid from the first frame, like the panel's own parts
            .fade_in(false)
            .show(&ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(menu.size(), Sense::click());
                paint_table(ui, r, view.scale);
                paint_fields(ui, &sk, k, scale_field, key_field, view.scale);
                for op in Op::ALL {
                    paint_op_buttons(ui, op, &buttons[op as usize], view.scale);
                }
                for cell in actions.iter().chain(bottom.iter()) {
                    paint_text_cell(ui, *cell, view.scale);
                }
            });
        if let Some(lr) = list_rect {
            self.paint_open_list(&ctx, view, lr, hover);
        }
    }

    /// The open list at `lr`: the drag of its slider and the wheel over it.
    fn scroll_list(&mut self, lr: Rect, view: &View, down: bool, hover: Option<Pos2>, wheel: f32) {
        let Some(l) = &mut self.generate_list else {
            return;
        };
        let n = options(&self.scale_keys, l.synth, l.field).len();
        let max = n.saturating_sub(LIST_ROWS) as f32;
        if let Some(grab) = l.grab {
            match (down, hover) {
                (true, Some(p)) => {
                    let (track, thumb_h) = slider_track(lr, n, SLIDER_W * view.scale);
                    let room = (track.height() - thumb_h).max(1.0);
                    l.scroll = ((p.y - grab - track.min.y) / room * max).clamp(0.0, max);
                }
                _ => l.grab = None,
            }
        }
        if wheel != 0.0 && hover.is_some_and(|p| lr.contains(p)) {
            l.scroll = (l.scroll - wheel / (CELL_H * view.scale)).clamp(0.0, max);
        }
    }

    fn paint_open_list(&self, ctx: &egui::Context, view: &View, lr: Rect, hover: Option<Pos2>) {
        let Some(l) = self.generate_list else {
            return;
        };
        egui::Area::new(egui::Id::unique(("orb_generate_list", l.synth)))
            .order(egui::Order::Tooltip)
            .fixed_pos(lr.min)
            .constrain(false)
            .fade_in(false)
            .show(ctx, |ui| {
                let (r, _) = ui.allocate_exact_size(lr.size(), Sense::click());
                paint_list(ui, &self.scale_keys, &l, r, hover, view.scale);
            });
    }

    /// A press inside the open list: on the slider it grabs the thumb (or jumps there), on an
    /// item it chooses the item.
    pub(crate) fn press_list(&mut self, lr: Rect, p: Pos2, view: &View) {
        let (item_h, slider_w) = (CELL_H * view.scale, SLIDER_W * view.scale);
        let Some(l) = &mut self.generate_list else {
            return;
        };
        let n = options(&self.scale_keys, l.synth, l.field).len();
        if n > LIST_ROWS && p.x >= lr.max.x - slider_w {
            let (track, thumb_h) = slider_track(lr, n, slider_w);
            let max = (n - LIST_ROWS) as f32;
            let thumb_y = track.min.y + (track.height() - thumb_h) * l.scroll / max;
            let grab = if (thumb_y..thumb_y + thumb_h).contains(&p.y) {
                p.y - thumb_y
            } else {
                // a press on the track moves the thumb's middle there
                thumb_h / 2.0
            };
            let room = (track.height() - thumb_h).max(1.0);
            l.scroll = ((p.y - grab - track.min.y) / room * max).clamp(0.0, max);
            l.grab = Some(grab);
            return;
        }
        let row = ((p.y - lr.min.y) / item_h + l.scroll).floor().max(0.0) as usize;
        self.choose_item(row);
    }
}

/// The slider's track (the list's right edge) and the height of its thumb.
fn slider_track(lr: Rect, n: usize, slider_w: f32) -> (Rect, f32) {
    let track = Rect::from_min_max(Pos2::new(lr.max.x - slider_w, lr.min.y), lr.max);
    let thumb_h = track.height() * LIST_ROWS as f32 / n.max(1) as f32;
    (track, thumb_h)
}

/// The table: the black fill with rounded corners and the gray lines (stopping short of the
/// edges): under each of the first four rows, and the columns' line down to the last of them.
fn paint_table(ui: &Ui, r: Rect, scale: f32) {
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same((CORNER * scale).round() as u8), FILL);
    let stroke = Stroke::new(scale.max(1.0), LINE);
    let at = |x: f32, y: f32| Pos2::new(r.min.x + x * scale, r.min.y + y * scale);
    let last = ROW_Y[ROW_COUNT - 2] + ROW_H[ROW_COUNT - 2];
    for j in 0..ROW_COUNT - 1 {
        let y = ROW_Y[j] + ROW_H[j];
        p.line_segment([at(LINE_INSET, y), at(MENU_W - LINE_INSET, y)], stroke);
    }
    p.line_segment([at(COL_X[1], LINE_INSET), at(COL_X[1], last)], stroke);
}

/// `text` in `color`, its letters spaced as the drawing's, centered on `c`.
fn paint_text(ui: &Ui, c: Pos2, text: &str, size: f32, color: Color32, scale: f32) {
    let mut job = egui::text::LayoutJob::default();
    let tracking = TRACKING * scale;
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(size * scale),
            color,
            extra_letter_spacing: tracking,
            ..Default::default()
        },
    );
    let galley = ui.painter().layout_job(job);
    // the last letter's spacing is not part of the word
    let size = galley.size() - Vec2::new(tracking, 0.0);
    // bold as the drawing's: drawn twice, a hair apart
    let bold = BOLD * scale;
    let at = c - (size + Vec2::new(bold, 0.0)) / 2.0;
    ui.painter().galley(at, galley.clone(), color);
    ui.painter()
        .galley(at + Vec2::new(bold, 0.0), galley, color);
}

/// A cell with a word: an action, RESET, UNDO or REDO, in its color (green when done) on the
/// black of the menu.
fn paint_text_cell(ui: &Ui, (r, text, color, _): (Rect, &str, Color32, bool), scale: f32) {
    paint_text(ui, r.center(), text, TEXT_SIZE, color, scale);
}

fn font(scale: f32) -> FontId {
    FontId::proportional(TEXT_SIZE * scale)
}

/// Row 1's scale and key note: the choice in green, else the field's name, white
/// when it can be chosen and gray while it cannot (the key before the scale, 303 2 before
/// 303 1).
fn paint_fields(ui: &Ui, sk: &ScaleKeys, synth: usize, sf: Rect, kf: Rect, scale: f32) {
    let c = sk.get(synth);
    let field = |r: Rect, chosen: Option<&'static str>, name: &'static str, usable: bool| {
        let (t, color) = match chosen {
            Some(t) => (title_case(t), GREEN),
            None => (name.to_string(), if usable { INK } else { OFF }),
        };
        paint_text(ui, r.center(), &t, TEXT_SIZE, color, scale);
    };
    field(
        sf,
        c.scale.map(|s| SCALES[s].0),
        "Scale",
        usable(sk, synth, Field::Scale),
    );
    field(
        kf,
        c.key.map(|k| KEYS[k]),
        "Key",
        usable(sk, synth, Field::Key),
    );
}

/// An open list: its items (the chosen one green, the one under the pointer highlighted) and,
/// when it has more items than it shows, the slider at its right edge.
fn paint_list(ui: &Ui, sk: &ScaleKeys, l: &List, r: Rect, hover: Option<Pos2>, scale: f32) {
    let items = options(sk, l.synth, l.field);
    let chosen = match l.field {
        Field::Scale => sk.get(l.synth).scale,
        Field::Key => sk.get(l.synth).key,
    };
    let item_h = CELL_H * scale;
    let slider_w = SLIDER_W * scale;
    let has_slider = items.len() > LIST_ROWS;
    let text_w = r.width() - if has_slider { slider_w } else { 0.0 };
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(r, 0.0, LIST_FILL);
    for (row, &i) in items.iter().enumerate() {
        let top = r.min.y + (row as f32 - l.scroll) * item_h;
        let item = Rect::from_min_size(Pos2::new(r.min.x, top), Vec2::new(text_w, item_h));
        if !item.intersects(r) {
            continue;
        }
        if l.grab.is_none() && hover.is_some_and(|h| item.contains(h) && r.contains(h)) {
            p.rect_filled(item, 0.0, SLATE_DARK);
        }
        let color = if chosen == Some(i) { GREEN } else { INK };
        p.text(
            item.center(),
            Align2::CENTER_CENTER,
            title_case(item_name(l.field, i)),
            font(scale),
            color,
        );
    }
    if has_slider {
        let (track, thumb_h) = slider_track(r, items.len(), slider_w);
        let max = (items.len() - LIST_ROWS) as f32;
        let thumb_y = track.min.y + (track.height() - thumb_h) * l.scroll / max;
        p.rect_filled(track, 0.0, Color32::from_gray(0x2a));
        let thumb = Rect::from_min_size(
            Pos2::new(track.min.x + scale * 0.5, thumb_y),
            Vec2::new(track.width() - scale, thumb_h),
        );
        p.rect_filled(thumb, CornerRadius::same((1.5 * scale) as u8), INK_DIM);
    }
    p.rect_stroke(
        r,
        0.0,
        Stroke::new((0.6 * scale).max(1.0), LINE),
        egui::StrokeKind::Inside,
    );
}

/// A row's five buttons (GENERATE, ALTER, SHIFT): (rect, on, ink of the symbol). A chosen button
/// is green (the symbol only). GENERATE's and ALTER's symbols are text glyphs until the art's
/// `gen_sym_*` parts exist (post-merge); SHIFT's steps are text.
fn paint_op_buttons(ui: &Ui, op: Op, buttons: &[(Rect, bool, Color32); 5], scale: f32) {
    for (param, &(r, _, ink)) in buttons.iter().enumerate() {
        if op == Op::Move {
            paint_text(ui, r.center(), random::MOVES[param], STEP_SIZE, ink, scale);
        } else {
            paint_text(
                ui,
                r.center(),
                SYMBOLS[SLOT[param]],
                SYMBOL_SIZE,
                ink,
                scale,
            );
        }
    }
}

/// The glyphs of GENERATE's and ALTER's symbols, by slot (until orb-ui-art's
/// `GENERATE_SYMBOLS` exist): up, down, accent, slide, note.
pub const SYMBOLS: [&str; 5] = ["↑", "↓", ">", "/", "♪"];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Panel;

    fn ionian_c(app: &mut App) {
        app.toggle_generate(Some(0));
        assert_eq!(app.generate_open(), Some(0));
        app.press_field(0, Field::Scale);
        assert_eq!(app.generate_list(), Some((0, Field::Scale)));
        app.choose_item(1); // IONIAN, the second scale offered to 303 1
        app.press_field(0, Field::Key);
        app.choose_item(0); // C, the first key
        assert!(app.scale_keys().get(0).mask().is_some());
    }

    #[test]
    fn generate_alter_and_shift_wait_for_generate_and_undo_restores() {
        let mut app = App::new(Panel::new(), None);
        // nothing chosen: GENERATE does nothing
        app.press_op(0, Op::Random);
        assert!(!app.generated(0));
        ionian_c(&mut app);
        // SHIFT waits for GENERATE: its buttons do not even turn on
        assert!(!app.op_usable(0, Op::Move));
        app.press_op_param(0, Op::Move, 0);
        assert!(!app.op_selection(0, Op::Move).iter().any(|&b| b));
        assert!(!app.action_usable(0, Op::Move));
        // GENERATE with a fixed seed: every note is in the scale
        app.set_random_seed(42);
        app.press_op_param(0, Op::Random, 4); // NOTE
        app.press_op_param(0, Op::Random, 0); // DOWN
        assert!(app.action_usable(0, Op::Random));
        let before = app.panel.pattern_303(0);
        app.press_op(0, Op::Random);
        assert!(app.generated(0));
        assert!(app.row_done(0, 1));
        let after = app.panel.pattern_303(0);
        assert_ne!(after, before);
        let mask = app.scale_keys().get(0).mask().unwrap();
        for st in after {
            assert!(scale::key_in(mask, st.note as usize), "note {}", st.note);
            assert!(!(st.up && st.down));
        }
        // UNDO restores the pattern byte for byte, REDO puts the change back
        assert!(app.can_undo(0, false));
        app.undo_generate(0, false);
        assert_eq!(app.panel.pattern_303(0), before);
        assert!(app.can_undo(0, true));
        app.undo_generate(0, true);
        assert_eq!(app.panel.pattern_303(0), after);
        // ALTER is usable now, and RESET clears the menu but keeps the pattern
        app.press_op_param(0, Op::Alter, 4);
        assert!(app.action_usable(0, Op::Alter));
        app.reset_generate(0);
        assert!(!app.generated(0));
        assert!(!app.op_usable(0, Op::Alter));
        assert_eq!(app.panel.pattern_303(0), after);
    }

    #[test]
    fn toggle_generate_opens_one_menu_at_a_time() {
        let mut app = App::new(Panel::new(), None);
        app.toggle_generate(Some(0));
        assert_eq!(app.generate_open(), Some(0));
        app.toggle_generate(Some(1));
        assert_eq!(app.generate_open(), Some(1));
        app.toggle_generate(Some(1));
        assert_eq!(app.generate_open(), None);
    }

    #[test]
    fn a_fresh_panel_writes_no_chunk() {
        // the fresh panel's LFO knobs (rate 64, amount 0), mode buttons (no sync,
        // sine) and solo (none) are the state's defaults, so a song that never
        // touched them writes no RGEN/OGEN chunk
        let app = App::new(Panel::new(), None);
        assert!(app.gen_state().is_empty());
    }
}
