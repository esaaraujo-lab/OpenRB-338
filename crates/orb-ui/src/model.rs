//! The panel's state and what its controls do to it (docs/ui_spec.md sections 3-9, 11).
//! The model is the UI side only: every change that the engine must hear is also pushed to
//! `Panel::events`, which task-045 forwards to the player. Nothing here makes sound.

use std::collections::HashMap;

use crate::behavior::{self, KNOB_MAX};

/// Ticks per bar.
pub const BAR: i32 = 768;
/// The last bar start (bar 999) in ticks.
pub const MAX_POS: i32 = 766_464;
const MAX_END: i32 = 767_232;

/// The TR-808's instrument selector knob (docs/ui_spec.md section 6): the classic skin's; the
/// modern skin shows the mod's window in its place (task-267).
pub const SELECTOR_808: &str = "tr808.selector";

/// A change the engine must hear.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A control changed: the layout id and the value (knob and fader 0..=127, toggle and
    /// switch 0 or 1, display controls their number, the tempo in BPM * 1000, the
    /// positions in ticks).
    Set { id: String, value: i32 },
    /// A trigger button went down.
    Press { id: String },
    /// A pattern button selected `pattern` (0..=31) in row `row` (0..=3).
    Pattern { row: usize, pattern: u8 },
    Step808 {
        instrument: usize,
        step: usize,
        on: bool,
    },
    Step909 {
        instrument: usize,
        step: usize,
        value: u8,
    },
    /// A 303 step field changed (field 0 note, 1 slide, 2 accent, 3 up, 4 down, 5 rest).
    Step303 {
        synth: usize,
        pattern: u8,
        step: usize,
        field: u8,
        value: u8,
    },
    /// The Clear button emptied a 303 pattern (sent whole, msg 41 sub 44).
    Clear303 { synth: usize, pattern: u8 },
    /// The 3-M4T1C sampler's panel changed (not a message of the original's): the app
    /// drives the player's studio commands from its own state.
    Studio(StudioUiEvent),
}

/// What the 3-M4T1C row did (the fork's own instrument).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StudioUiEvent {
    /// A knob, a switch or the bus changed: send the whole settings box again.
    Edit,
    /// A lane's LOAD button: the app opens the file dialog and decodes.
    Load { lane: usize },
    /// A lane's pad or step key: audition its `step` (the AutoCut's slice index, 0 the
    /// whole region).
    Audition { lane: usize, step: usize },
}

/// The transport (ticks, 768 per bar).
#[derive(Clone, Debug)]
pub struct Transport {
    /// BPM * 1000.
    pub tempo: i32,
    pub position: i32,
    pub loop_start: i32,
    pub loop_end: i32,
    pub song_mode: bool,
    pub playing: bool,
    pub recording: bool,
    pub looping: bool,
}

impl Default for Transport {
    fn default() -> Self {
        Self {
            tempo: 140_000,
            position: 0,
            loop_start: 0,
            loop_end: 4 * BAR,
            song_mode: false,
            playing: false,
            recording: false,
            looping: false,
        }
    }
}

impl Transport {
    pub fn tempo_step(&mut self, d: i32) {
        self.tempo = (self.tempo + d * 1000).clamp(20_000, 500_000);
    }

    /// Moves the position by `d` ticks from the start of the current bar (`sub_429DF2`).
    pub fn locate_by(&mut self, d: i32) {
        self.position = (d + BAR * (self.position / BAR)).clamp(0, MAX_POS);
    }

    /// Rewind and fast forward: 10 bars; they also turn record off.
    pub fn wind(&mut self, forward: bool) {
        self.recording = false;
        self.locate_by(if forward { 10 * BAR } else { -10 * BAR });
    }

    /// Bar up / down: one bar; down turns record off, up does not.
    pub fn bar_step(&mut self, up: bool) {
        if !up {
            self.recording = false;
        }
        self.locate_by(if up { BAR } else { -BAR });
    }

    /// Loop start up / down by `d` ticks (`sub_429E5B`); the length is kept.
    pub fn loop_start_step(&mut self, d: i32) {
        let len = self.loop_end - self.loop_start;
        let start = BAR * ((self.loop_start + d).clamp(0, MAX_POS) / BAR);
        self.loop_start = start;
        self.loop_end = (len + start).clamp(start + BAR, MAX_POS);
    }

    /// Loop length up / down by `d` ticks (`sub_429F18`), at least one bar.
    pub fn loop_length_step(&mut self, d: i32) {
        let hi = (MAX_END - self.loop_start).max(BAR);
        let len = BAR * ((self.loop_end - self.loop_start + d).clamp(BAR, hi) / BAR);
        self.loop_end = self.loop_start + len;
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    /// Stop (`sub_429FE6`): record off; stops when playing; when stopped locates to the loop
    /// start, or to 0 when the position is at or before it.
    pub fn stop(&mut self) {
        self.recording = false;
        if self.playing {
            self.playing = false;
        } else if self.loop_start >= self.position {
            self.position = 0;
        } else {
            self.position = self.loop_start;
        }
    }

    pub fn tempo_display(&self) -> i32 {
        self.tempo / 1000
    }

    pub fn bar_display(&self) -> i32 {
        self.position / BAR + 1
    }

    pub fn loop_start_display(&self) -> i32 {
        self.loop_start / BAR + 1
    }

    pub fn loop_length_display(&self) -> i32 {
        (self.loop_end - self.loop_start) / BAR
    }
}

/// One pattern section (a row of the rack).
#[derive(Clone, Debug)]
pub struct Row {
    pub enabled: bool,
    /// The selected pattern 0..=31.
    pub pattern: u8,
    /// The shown bank 0..=3.
    pub bank: u8,
    /// Per pattern: the length 1..=16 and the shuffle flag.
    pub len: [u8; 32],
    pub shuffle: [bool; 32],
}

impl Default for Row {
    fn default() -> Self {
        Self {
            enabled: true,
            pattern: 0,
            bank: 0,
            len: [16; 32],
            shuffle: [false; 32],
        }
    }
}

impl Row {
    /// The pattern button (0..=7) that is lit: only when the selected pattern is in the shown
    /// bank.
    pub fn lit_button(&self) -> Option<u8> {
        (self.pattern / 8 == self.bank).then_some(self.pattern & 7)
    }
}

/// A step of a TB-303 pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step303 {
    pub note: u8,
    pub slide: bool,
    pub accent: bool,
    pub up: bool,
    pub down: bool,
    pub rest: bool,
}

impl Default for Step303 {
    /// A cleared step: note 0 (low C), rest on, no flags (`Clear`).
    fn default() -> Self {
        Self {
            note: 0,
            slide: false,
            accent: false,
            up: false,
            down: false,
            rest: true,
        }
    }
}

/// How long the lit note shows after a key in pitch mode, seconds [G].
const NOTE_FLASH: f64 = 0.4;

/// A TB-303's step editor.
#[derive(Clone, Debug)]
pub struct Synth303 {
    /// The edit step 0..=15.
    pub edit: u8,
    pub pitch_mode: bool,
    pub flash_until: f64,
    /// The steps of the 32 patterns.
    pub patterns: Vec<[Step303; 16]>,
}

impl Default for Synth303 {
    fn default() -> Self {
        Self {
            edit: 0,
            pitch_mode: false,
            flash_until: 0.0,
            patterns: vec![[Step303::default(); 16]; 32],
        }
    }
}

impl Synth303 {
    /// Step and Back move the edit step by +1 / -1 modulo 16, whatever the pattern length.
    pub fn move_edit(&mut self, d: i32) {
        self.edit = (self.edit as i32 + d).rem_euclid(16) as u8;
    }

    /// The pitch mode button; switching it on first sets the edit step to step 1.
    pub fn toggle_pitch(&mut self) {
        self.pitch_mode = !self.pitch_mode;
        if self.pitch_mode {
            self.edit = 0;
        }
    }

    /// Whether the key LED of `note` is lit: the edit step's note, shown only briefly after a
    /// key press in pitch mode.
    pub fn note_lit(&self, pattern: u8, note: u8, now: f64) -> bool {
        self.patterns[pattern as usize][self.edit as usize].note == note
            && (!self.pitch_mode || now < self.flash_until)
    }

    pub fn step(&self, pattern: u8) -> &Step303 {
        &self.patterns[pattern as usize][self.edit as usize]
    }

    /// The edit step of 303 `k`, chosen by a click on its step LED.
    pub fn choose_edit_step(&mut self, i: usize) {
        self.edit = i.min(15) as u8;
    }
}

/// The knobs with an LFO, by the name in their id (`tb303_N.<name>`), left to right
/// (the ORB-338X fork's `lfo.rs`).
pub const LFO_PARAMS: [&str; 5] = ["cutoff", "reso", "envmod", "decay", "accent"];

/// The synth (0 or 1) and the knob (an index into [`LFO_PARAMS`]) of an LFO control
/// id (`tb303_N.cutoff_lfo`, `tb303_N.cutoff_amt`, `tb303_N.cutoff_lfo_mode`).
pub fn lfo_of(id: &str) -> Option<(usize, usize)> {
    let (sec, name) = id.split_once('.')?;
    let k = index_of(sec, "tb303_")?;
    let param = name
        .strip_suffix("_lfo_mode")
        .or_else(|| name.strip_suffix("_lfo"))
        .or_else(|| name.strip_suffix("_amt"))?;
    Some((k, LFO_PARAMS.iter().position(|p| *p == param)?))
}

/// Whether `id` is a 303 LFO knob (`tb303_N.<param>_lfo` / `*_amt`).
pub fn is_lfo_knob(id: &str) -> bool {
    lfo_of(id).is_some() && (id.ends_with("_lfo") || id.ends_with("_amt"))
}

/// The value a double click sets on an LFO knob (the ORB-338X fork's `lfo.rs`):
/// the rate's default 64, the amount's 0 (no movement).
pub fn lfo_knob_default(id: &str) -> Option<u8> {
    if !is_lfo_knob(id) {
        return None;
    }
    if id.ends_with("_lfo") {
        Some(64)
    } else {
        Some(0)
    }
}

/// The LFO's wave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LfoShape {
    #[default]
    Sine,
    /// Sample & hold, the random sine: a new random height every half cycle.
    SampleHold,
}

/// The mode buttons under a knob: tempo sync on or off, and the wave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LfoMode {
    pub sync: bool,
    pub shape: LfoShape,
}

impl LfoMode {
    /// The part suffix of the mode's state (`lfo_mode_00..11`, sync then shape).
    pub fn state(&self) -> u8 {
        (u8::from(self.sync) << 1) | u8::from(self.shape == LfoShape::SampleHold)
    }
}

/// The whole panel's state.
#[derive(Clone, Debug)]
pub struct Panel {
    pub transport: Transport,
    pub rows: [Row; 4],
    /// The row with the focus 0..=3.
    pub focus: usize,
    pub synth: [Synth303; 2],
    /// The LFO mode (tempo sync, wave) of each 303's five knobs (the ORB-338X
    /// clone's UI state; the modulation itself is the other front's, and no
    /// persistence is defined here — the `.rbsx` front owns it).
    pub lfo_mode: [[LfoMode; 5]; 2],
    /// The MIX columns' SOLO (one per mixer channel 1..=4; the engine has no solo,
    /// so this is UI state only — the activity LED follows it).
    pub solo: [bool; 4],
    /// The MIX columns' MUTE intent (one per mixer channel 1..=4): the channel the
    /// user muted, remembered across a SOLO that silences it meanwhile. The engine
    /// hears the resolved enables in the `mixerN.mute` toggles ([`Self::apply_channels`]).
    pub mute: [bool; 4],
    /// The 303 key pressed this frame, to hear once ([`crate::audition`]): the synth, the
    /// pattern, the step, and whether to hear it at any time (out of pitch mode) or only
    /// while the song is stopped (in pitch mode). Taken by [`crate::app::App::audition_step`].
    pub audition: Option<(usize, u8, usize, bool)>,
    /// The selected instruments (0 = AC) of the two drum machines.
    pub inst808: usize,
    pub inst909: usize,
    pub steps808: [[bool; 16]; 12],
    pub steps909: [[u8; 16]; 12],
    /// The playing step (the running light), from the engine; `None` when stopped.
    pub playing_step808: Option<usize>,
    pub playing_step909: Option<usize>,
    /// The sampler's playing sixteenth and bar, from the engine; `None` when stopped. The
    /// step keys lamp it (the same running light the 909's show) and the edited bar chases
    /// it while playing, bar by bar.
    pub playing_step_sampler: Option<usize>,
    pub playing_bar_sampler: Option<usize>,
    /// The playing step of each 303 (live byte 9); `None` when stopped. Tab and Shift+Tab
    /// edit it (docs/ui_spec.md section 10).
    pub playing_step303: [Option<usize>; 2],
    /// The global PCF and Comp routing ids: 0 none, PCF `c + 1`, Comp `c + 2` (master 1).
    pub pcf_id: u8,
    pub comp_id: u8,
    /// The 3-M4T1C row's selected lane (0..=7).
    pub sampler_lane: usize,
    /// Per lane, the selected mode (0 One Shot, 1 Auto Cut, 2 Gate, 3 Loop).
    pub sampler_modes: [u8; 8],
    /// Per lane, the AutoCut chop (0 whole region, 8/16/32/64 slices).
    pub sampler_slices: [u8; 8],
    /// Per lane, the sixteen step keys of its one-bar sequence (0 off, else the velocity).
    /// The lanes' sequences: 32 bars of sixteenth steps, the step keys edit the
    /// selected bar's 16.
    pub sampler_steps: [[u8; 512]; 8],
    /// The bar the step keys edit, 0..32.
    pub sampler_bar: usize,
    /// The row's own PCF's pattern step (1..=25), the S·PCF plate's display.
    pub s3m_pcf_pattern: u8,
    /// The row's own delay's length in sixteenth steps (1..=16), the S·DLY plate's display.
    pub s3m_delay_steps: u8,
    /// The wave screen's held trim edge while a drag moves it (true: the region's entry).
    pub wave_edge: Option<bool>,
    /// The wave screen's move drag: the grab (the pointer, the region), trimming none.
    pub wave_move: Option<(i32, i32, i32)>,
    pub meters: HashMap<String, u8>,
    /// The compressor's gain byte (its live byte 3, `trunc(min(G*18, 127))`, 18 at unity
    /// gain, 0 while the compressor gets no audio); [`gr_lit`] gives the LEDs it lights.
    pub gr_byte: u8,
    /// The song's sound model: the Options menu's "Vintage ReBirth Synth Sound" (GLOB byte 482,
    /// the engine's global byte 21). Changes go through [`Panel::set_vintage`].
    pub vintage: bool,
    /// What the engine must hear, drained by the caller.
    pub events: Vec<Event>,
    /// The knob or fader being dragged (set by the window): the engine's value does not move it.
    pub held: Option<String>,
    knobs: HashMap<String, i32>,
    faders: HashMap<String, i32>,
    toggles: HashMap<String, bool>,
    switches: HashMap<String, u8>,
    numbers: HashMap<String, i32>,
    flam_button: bool,
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

/// The main panel's meter state 0..=10 of a meter byte 0..=127: the original's 11-frame master
/// meter ([`peak_meter_frame`] over 11 frames, decision task-254), so the states step at the
/// bytes 2, 3, 5, 7, 12, 19, 30, 49, 81 and 127. The modern skin's header meters show it
/// through their `map` (four segments; `layout.tsv`, task-179).
pub fn meter_state(byte: u8) -> u8 {
    peak_meter_frame(byte, 11) as u8
}

/// The original's peak-meter level of a meter byte, the table `sub_424220` (`byte_4DABA8`,
/// docs/ui_spec.md section 2, "Meters") [C]: `L(0) = 0`,
/// `L(b) = __ftol(log(b) / log(127.0) * 127.0)` (0x424258..0x424294, `fdivr`: `log(b)` over
/// `log(127)`, in double precision), so `L(1) = 0`, `L(2) = 18`, `L(127) = 127`. The table has
/// 128 entries; a byte above 127 (the engine never writes one) counts as 127.
pub fn peak_meter_level(byte: u8) -> u8 {
    let b = byte.min(127);
    if b == 0 {
        return 0;
    }
    ((b as f64).ln() / 127.0f64.ln() * 127.0) as u8
}

/// The frame a peak meter of the original (`CPeakMeterView`: the mixer channels', the master's
/// and the effects' input meters) shows for its meter byte, with `frames` frames in its strip:
/// the draw `sub_4249A8` takes `sub_467F31(L, frames - 1, 127) = trunc(L * (frames - 1) / 127)`
/// of the level [`peak_meter_level`], `frames` the count the strip's bitmap object was built
/// with (`sub_46DB82`, its `+4`: 11 for the master's 12557, 4 for the mixer's 12558 and the
/// effects' 12067; docs/ui_spec.md section 2) [C]. The master's 11 frames step at the bytes 2,
/// 3, 5, 7, 12, 19, 30, 49, 81 and 127; the four-frame meters are green from 6, amber from 26
/// and red only at 127.
pub fn peak_meter_frame(byte: u8, frames: u16) -> u16 {
    // `fild; fimul; fidiv` then `__ftol`: the exact quotient of integers, truncated
    (peak_meter_level(byte) as u32 * (frames.max(1) as u32 - 1) / 127) as u16
}

/// How a control looks in its current state, for a skin to draw (`skin::svg` names the part
/// of each look; docs/ui_spec.md section 22).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// The control's part as the table names it (no state: an area, the mod window).
    Plain,
    /// On or off: toggles, radios, LEDs, the pattern grids, the gain-reduction LEDs, the 808's
    /// steps (the pressed look of a held key is the skin's).
    OnOff(bool),
    /// A push button: at rest, or pressed while held.
    Push,
    /// Lit: Play while playing, Record while recording.
    Lit,
    /// A frame by value: a switch's position, a 909 step's 0..=3.
    Value(u8),
    /// A peak meter with its meter byte (the skin maps it to its frames).
    Meter(u8),
}

/// How many of the compressor's nine gain-reduction LEDs the original lights for its gain
/// byte, a bar from the left (docs/ui_spec.md section 2, "Gain-reduction meter") [C]. The comp
/// section's poll `sub_404396` maps the byte through the table `sub_4044FD`,
/// `t = trunc((ln(b / 16) - ln(0.0625)) / (ln(7.9375) - ln(0.0625)) * 127)` (`t(0) = 0`), and
/// the view's update `sub_424D5D` lights `trunc(t * 9 / 127)` LEDs (`sub_467F31`): none at
/// 0 and 1, five at 16 to 25 (18 is unity gain), all nine only at 127. A byte above 127 (the
/// engine never writes one) counts as 127.
pub fn gr_lit(byte: u8) -> usize {
    let b = byte.min(127);
    if b == 0 {
        return 0;
    }
    // 0x4046AC..0x404708 in double precision, in the original's operand order, then `__ftol`
    // (truncation)
    let low = 0.0625f64.ln();
    let num = (b as f64 / 16.0).ln() - low;
    let den = 7.9375f64.ln() - low;
    let t = (num / den * 127.0) as i64;
    (t * 9 / 127) as usize
}

pub(crate) fn index_of(section: &str, prefix: &str) -> Option<usize> {
    section
        .strip_prefix(prefix)?
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
}

/// The demo value of one control of the layout table, by kind.
enum ControlDefault {
    Knob(i32),
    Fader(i32),
    Toggle(bool),
    Switch(u8),
    /// A display's number (the pattern and length the plates show).
    Number(i32),
}

/// Whether `section` is a dedicated rack's plate (`fx_<owner>_pcf|delay|dist|comp`).
fn is_fx_section(section: &str) -> bool {
    section.starts_with("fx_")
}

/// The dedicated rack's plate kind of `section` (`pcf`, `delay`, `dist`, `comp`).
fn fx_plate(section: &str) -> Option<&str> {
    section
        .strip_prefix("fx_")?
        .rsplit_once('_')
        .map(|(_, plate)| plate)
}

/// The fixed mixer channel (0 or 1) of a MIX column section (`mix303_1`, `mix303_2`).
fn mix303_channel(section: &str) -> Option<usize> {
    index_of(section, "mix303_").filter(|&r| r < 2)
}

/// The canonical id of a MIX column control (`mix303_N.*`): the MIX column is the
/// mixer's channel at the row's right end, so its PAN and level are the channel's,
/// and its effect knobs are the channel's dedicated rack's (Module 5, Passo 5) —
/// the delay's feedback, the distortion's amount, the PCF's amount, the
/// compressor's ratio. The EQ and the shared-FX sends have no engine parameter
/// (the original has no channel EQ; the second-instance sends are not routed),
/// so they keep their own id and store UI state only.
pub(crate) fn mix303_target(id: &str) -> Option<String> {
    let (sec, name) = id.split_once('.')?;
    let r = mix303_channel(sec)?;
    let n = r + 1;
    let target = match name {
        "pan" => format!("mixer{n}.pan"),
        "level" => format!("mixer{n}.level"),
        "delay" => format!("fx_tb303_{n}_delay.feedback"),
        "dist" => format!("fx_tb303_{n}_dist.amount"),
        "pcf" => format!("fx_tb303_{n}_pcf.amt"),
        "comp" => format!("fx_tb303_{n}_comp.ratio"),
        _ => return None,
    };
    Some(target)
}

impl Panel {
    /// The demo value of one control of the layout table (the values `new` seeds the
    /// fixed rack with): a knob's 500 (420 for the sampler row's delay feedback, 0 for
    /// a shuffle or delay knob), a fader's 500 (the sampler row's PCF plate's demo
    /// values, 750 for a mixer or master fader), a toggle's on (a pattern bar's on
    /// switch and a mixer channel's mute start on, the effects off), a switch's
    /// position (the sampler row's plates' musical defaults, an 808's switches at 1 —
    /// a module 808's too).
    fn control_default(c: &crate::skin::Ctl) -> Option<ControlDefault> {
        match c.kind.as_str() {
            "knob" => Some(ControlDefault::Knob(match (c.section.as_str(), c.name()) {
                // the row's own delay plate's feedback knob at the art's demo value
                ("s3m_delay", "feedback") => 420,
                (s, "feedback") if is_fx_section(s) && fx_plate(s) == Some("delay") => 420,
                // the MIX column's effect knobs are the dedicated rack's (their defaults)
                (s, "delay") if s.starts_with("mix303_") => 420,
                (s, "dist") if s.starts_with("mix303_") => 500,
                (s, "pcf") if s.starts_with("mix303_") => 999,
                (s, "comp") if s.starts_with("mix303_") => 500,
                // the MIX column's PAN and EQ: centered, 0 dB
                (s, "pan" | "eq_hi" | "eq_mid" | "eq_lo") if s.starts_with("mix303_") => 500,
                // the MIX column's second-instance and shared-FX sends: off
                (s, _) if s.starts_with("mix303_") => 0,
                // the sub-oscillator's level: off (no engine controller for it)
                (s, "sub") if s.starts_with("tb303_") => 0,
                (_, "shuffle" | "delay") => 0,
                _ => 500,
            })),
            // An LFO knob: the rate at its default 64 (position 504), the amount at 0.
            "lfoknob" => Some(ControlDefault::Knob(if c.name().ends_with("_lfo") {
                504
            } else {
                0
            })),
            "fader" => Some(ControlDefault::Fader(
                match (c.section.as_str(), c.name()) {
                    // the row's own PCF plate's faders at the art's demo values (FADER_MAX
                    // is 999, so the full amt is 999, not 1000); a dedicated rack's PCF
                    // plate carries the same values
                    ("s3m_pcf", "freq") => 0,
                    ("s3m_pcf", "q") => 550,
                    ("s3m_pcf", "amt") => 999,
                    ("s3m_pcf", "dec") => 300,
                    (s, "freq") if is_fx_section(s) && fx_plate(s) == Some("pcf") => 0,
                    (s, "q") if is_fx_section(s) && fx_plate(s) == Some("pcf") => 550,
                    (s, "amt") if is_fx_section(s) && fx_plate(s) == Some("pcf") => 999,
                    (s, "dec") if is_fx_section(s) && fx_plate(s) == Some("pcf") => 300,
                    // the MIX column's level is the mixer's channel fader
                    (s, "level") if s.starts_with("mix303_") => 750,
                    _ if c.section.starts_with("mixer") || c.section == "master" => 750,
                    _ => 500,
                },
            )),
            "toggle" => {
                // Pattern sections and mixer channels start on, the effects off. (Every
                // toggle has an entry, so that the engine's value is taken: the mixer
                // channel's distortion insert, the 303's and 909's flags.)
                let on = (c.name() == "on" || c.name() == "mute")
                    && (c.section.starts_with("pattern") || c.section.starts_with("mixer"));
                Some(ControlDefault::Toggle(on))
            }
            "hswitch" | "vswitch" => Some(ControlDefault::Switch(
                match (c.section.as_str(), c.name()) {
                    // the row's own plates' switches start at their musical defaults: the
                    // PCF on low-pass (like the master's mode switch at 1) and the delay
                    // on sixteenths (triplet off); a dedicated rack's plates the same
                    ("s3m_pcf", "mode") | ("s3m_delay", "triplet") => 1,
                    (s, "mode") if is_fx_section(s) && fx_plate(s) == Some("pcf") => 1,
                    (s, "triplet") if is_fx_section(s) && fx_plate(s) == Some("delay") => 1,
                    _ => u8::from(c.section == "tr808" || c.section.starts_with("tr808_")),
                },
            )),
            "display" => match (c.section.as_str(), c.name()) {
                // the master's pattern and length, and a dedicated rack's (the pattern
                // 25, the length 3 — the plates' demo values)
                ("pcf", "pattern") => Some(ControlDefault::Number(0)),
                ("delay", "steps") => Some(ControlDefault::Number(3)),
                (s, "pattern") if is_fx_section(s) && fx_plate(s) == Some("pcf") => {
                    Some(ControlDefault::Number(25))
                }
                (s, "steps") if is_fx_section(s) && fx_plate(s) == Some("delay") => {
                    Some(ControlDefault::Number(3))
                }
                _ => None,
            },
            _ => None,
        }
    }

    pub fn new() -> Self {
        let mut p = Self {
            transport: Transport::default(),
            rows: Default::default(),
            focus: 0,
            synth: Default::default(),
            lfo_mode: Default::default(),
            solo: [false; 4],
            mute: [false; 4],
            audition: None,
            inst808: 1,
            inst909: 1,
            steps808: [[false; 16]; 12],
            steps909: [[0; 16]; 12],
            playing_step808: None,
            playing_step909: None,
            playing_step_sampler: None,
            playing_bar_sampler: None,
            playing_step303: [None; 2],
            pcf_id: 0,
            comp_id: 0,
            sampler_lane: 0,
            sampler_modes: [0; 8],
            sampler_slices: [0; 8],
            sampler_steps: [[0; 512]; 8],
            sampler_bar: 0,
            s3m_pcf_pattern: 25,
            s3m_delay_steps: 3,
            wave_edge: None,
            wave_move: None,
            meters: HashMap::new(),
            gr_byte: 0,
            vintage: false,
            events: Vec::new(),
            held: None,
            knobs: HashMap::new(),
            faders: HashMap::new(),
            toggles: HashMap::new(),
            switches: HashMap::new(),
            numbers: HashMap::new(),
            flam_button: false,
        };
        for c in crate::layout::controls() {
            // a MIX column control seeds its canonical id (the mixer's channel, the
            // dedicated rack's), so the column and the channel read one state
            let id = mix303_target(&c.id).unwrap_or_else(|| c.id.clone());
            match Self::control_default(&c) {
                Some(ControlDefault::Knob(v)) => {
                    p.knobs.insert(id, v);
                }
                Some(ControlDefault::Fader(v)) => {
                    p.faders.insert(id, v);
                }
                Some(ControlDefault::Toggle(v)) => {
                    p.toggles.insert(id, v);
                }
                Some(ControlDefault::Switch(v)) => {
                    p.switches.insert(id, v);
                }
                Some(ControlDefault::Number(v)) => {
                    p.numbers.insert(id, v);
                }
                None => {}
            }
        }
        p
    }

    /// Seeds the demo values of the controls of `controls` that have none yet (a module
    /// band's knobs must start at 500 like the fixed machines', not at the 0 `knob()`
    /// returns for an unknown id; a module pattern bar's on switch starts on).
    pub fn ensure_controls(&mut self, controls: &[crate::skin::Ctl]) {
        for c in controls {
            // a MIX column control seeds its canonical id (see `Panel::new`)
            let id = mix303_target(&c.id).unwrap_or_else(|| c.id.clone());
            match Self::control_default(c) {
                Some(ControlDefault::Knob(v)) => {
                    self.knobs.entry(id).or_insert(v);
                }
                Some(ControlDefault::Fader(v)) => {
                    self.faders.entry(id).or_insert(v);
                }
                Some(ControlDefault::Toggle(v)) => {
                    self.toggles.entry(id).or_insert(v);
                }
                Some(ControlDefault::Switch(v)) => {
                    self.switches.entry(id).or_insert(v);
                }
                Some(ControlDefault::Number(v)) => {
                    self.numbers.entry(id).or_insert(v);
                }
                None => {}
            }
        }
    }

    /// A lively state for screenshots: song mode, playing, some steps, levels and meters.
    pub fn demo() -> Self {
        let mut p = Self::new();
        p.transport.song_mode = true;
        p.transport.playing = true;
        p.transport.position = 4 * BAR;
        p.transport.loop_start = 2 * BAR;
        p.transport.loop_end = 6 * BAR;
        p.transport.looping = true;
        p.rows[1].pattern = 2;
        p.rows[2].pattern = 1;
        p.rows[3].pattern = 5;
        p.rows[3].bank = 0;
        p.rows[0].len[0] = 16;
        p.rows[1].len[2] = 12;
        p.rows[1].shuffle[2] = true;
        for (i, s) in p.synth[0].patterns[0].iter_mut().enumerate() {
            s.note = [0, 3, 7, 10, 12, 7, 3, 0][i % 8];
            s.rest = i % 5 == 4;
            s.accent = i % 4 == 0;
        }
        p.synth[0].edit = 3;
        for i in [0, 4, 8, 12] {
            p.steps808[1][i] = true;
        }
        for i in [4, 12] {
            p.steps808[2][i] = true;
        }
        for i in (0..16).step_by(2) {
            p.steps808[11][i] = true;
        }
        p.playing_step808 = Some(6);
        p.playing_step909 = Some(6);
        for (i, v) in [1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 3, 0, 2, 0, 0, 0]
            .into_iter()
            .enumerate()
        {
            p.steps909[1][i] = v;
        }
        p.pcf_id = 2;
        p.toggles.insert("pcf.on".into(), true);
        p.toggles.insert("comp.on".into(), true);
        p.toggles.insert("delay.on".into(), true);
        p.toggles.insert("transport.record".into(), false);
        p.toggles.insert("mixer1.dist".into(), true);
        p.set_knob("mixer2.delay", 300);
        p.set_knob("transport.shuffle", 300);
        p.set_knob("tb303_1.cutoff", 350);
        p.set_knob("tb303_1.reso", 620);
        p.set_knob("mixer1.pan", 250);
        p.set_knob("mixer4.pan", 800);
        p.set_fader("mixer1.level", 640);
        p.set_fader("mixer3.level", 880);
        // the meter bytes of the states 6, 5, 8, 3, 8, 7, 4, 3, 2 ([`meter_state`])
        for (id, v) in [
            ("mixer1.meter", 19),
            ("mixer2.meter", 12),
            ("mixer3.meter", 49),
            ("mixer4.meter", 5),
            ("master.meter_l", 49),
            ("master.meter_r", 30),
            ("pcf.meter", 7),
            ("comp.meter", 5),
            ("delay.meter", 3),
        ] {
            p.meters.insert(id.into(), v);
        }
        // the idle compressor at unity gain: LEDs 1 to 5
        p.gr_byte = 18;
        p.events.clear();
        p
    }

    fn emit(&mut self, e: Event) {
        self.events.push(e);
    }

    fn set_event(&mut self, id: &str, value: i32) {
        self.emit(Event::Set {
            id: id.into(),
            value,
        });
    }

    /// Turns the Vintage sound on or off and sends it (song msg 35 `{21, v}`).
    pub fn set_vintage(&mut self, on: bool) {
        if self.vintage != on {
            self.vintage = on;
            self.set_event("song.vintage", on as i32);
        }
    }

    /// The value the engine holds for the control `id` (the one the panel would send, 0..=127;
    /// a toggle 0 or 1): what a saved song stores. `None` for an id that is not a controller.
    pub fn value(&self, id: &str) -> Option<u8> {
        // a MIX column control reads its canonical id
        if let Some(target) = mix303_target(id) {
            let target = target.clone();
            return self.value(&target);
        }
        // the MIX column's SOLO is the solo array, not a toggle
        if let Some((sec, "solo")) = id.split_once('.')
            && let Some(r) = mix303_channel(sec)
        {
            return Some(self.solo[r] as u8);
        }
        if let Some(&p) = self.knobs.get(id) {
            return Some(behavior::knob_send(p) as u8);
        }
        if let Some(&p) = self.faders.get(id) {
            return Some(behavior::fader_send(p) as u8);
        }
        if let Some(&s) = self.switches.get(id) {
            return Some(s);
        }
        if let Some(&n) = self.numbers.get(id) {
            return Some(n as u8);
        }
        if self.toggles.contains_key(id) || (id.starts_with("pattern") && id.ends_with(".on")) {
            return Some(self.toggle_on(id) as u8);
        }
        None
    }

    // ---- knobs, faders, switches --------------------------------------------------------

    pub fn knob(&self, id: &str) -> i32 {
        // a MIX column knob reads its canonical id
        if let Some(target) = mix303_target(id) {
            let target = target.clone();
            return self.knob(&target);
        }
        if let Some(name) = id.strip_prefix("ondamoler.") {
            return self
                .knobs
                .get(&format!("lane{}.{}", self.sampler_lane, name))
                .copied()
                .unwrap_or(500);
        }
        if id == SELECTOR_808 {
            // the knob shows `(127 * i + 5) / 11` for the selected instrument i (`sub_441E79`)
            let v = (127 * self.inst808.min(11) as i32 + 5) / 11;
            return behavior::knob_from_engine(v);
        }
        self.knobs.get(id).copied().unwrap_or(0)
    }

    /// Sets a knob position and sends the value when it changed. The TR-808's instrument
    /// selector ([`SELECTOR_808`]) selects instrument `(11 * v + 63) / 127` of its value v and
    /// sends nothing (docs/ui_spec.md section 6).
    pub fn set_knob(&mut self, id: &str, p: i32) {
        let p = p.clamp(0, KNOB_MAX);
        // a MIX column knob is the mixer's channel or the dedicated rack's
        if let Some(target) = mix303_target(id) {
            let target = target.clone();
            self.set_knob(&target, p);
            return;
        }
        // an LFO knob and the sub-oscillator's level have no engine value: they
        // store UI state only (the modulation is the other front's; the original
        // has no sub-oscillator)
        if is_lfo_knob(id) || id.starts_with("tb303_") && id.ends_with(".sub") {
            self.knobs.insert(id.into(), p);
            return;
        }
        // a MIX column knob with no engine parameter (the EQ, the shared-FX
        // sends): UI state only
        if id.starts_with("mix303_") {
            self.knobs.insert(id.into(), p);
            return;
        }
        if let Some(name) = id.strip_prefix("ondamoler.") {
            let key = format!("lane{}.{}", self.sampler_lane, name);
            let old = self.knobs.insert(key, p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id.starts_with("mixer5.") {
            let old = self.knobs.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id.starts_with("s3m_delay.") {
            // the row's own delay plate's remaining knobs (pan, feedback): the settings
            // box carries them to the engine
            let old = self.knobs.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id.starts_with("s3m_dist.") || id.starts_with("s3m_comp.") {
            // the row's own DIST/COMP plates (its dedicated rack, Module 5, Passo 5):
            // the settings box carries them to the engine, never the protocol
            let old = self.knobs.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id.starts_with("fx_") {
            // a dedicated rack's knobs (Module 5, Passo 5): the settings box
            // carries them to the engine, never the original's protocol
            let old = self.knobs.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id == SELECTOR_808 {
            let v = behavior::knob_send(p);
            self.inst808 = ((11 * v + 63) / 127).clamp(0, 11) as usize;
            return;
        }
        let old = self.knobs.insert(id.into(), p).unwrap_or(-1);
        let changed = old < 0 || behavior::knob_send(old) != behavior::knob_send(p);
        if changed {
            self.set_event(id, behavior::knob_send(p));
        }
    }

    pub fn fader(&self, id: &str) -> i32 {
        // a MIX column fader is the mixer's channel fader
        if let Some(target) = mix303_target(id) {
            let target = target.clone();
            return self.fader(&target);
        }
        self.faders.get(id).copied().unwrap_or(0)
    }

    /// A stored fader position, `d` where it was never touched.
    pub fn stored_fader(&self, id: &str, d: i32) -> i32 {
        self.faders.get(id).copied().unwrap_or(d)
    }

    /// A stored knob position, `d` where it was never touched.
    pub fn stored_knob(&self, id: &str, d: i32) -> i32 {
        self.knobs.get(id).copied().unwrap_or(d)
    }

    /// A stored display number, `d` where it was never touched.
    pub fn stored_number(&self, id: &str, d: i32) -> i32 {
        self.numbers.get(id).copied().unwrap_or(d)
    }

    /// The sampler's bar chase: while playing, the edited bar follows the transport's bar
    /// (the step keys and the bar display replete the bar that is running).
    pub fn chase_bar(&mut self, bar: usize) {
        let bar = bar.min(31);
        if self.sampler_bar != bar {
            self.sampler_bar = bar;
            self.numbers.insert("ondamoler.bar".into(), bar as i32 + 1);
        }
    }

    pub fn set_fader(&mut self, id: &str, p: i32) {
        let p = p.clamp(0, behavior::FADER_MAX);
        // a MIX column fader is the mixer's channel fader
        if let Some(target) = mix303_target(id) {
            let target = target.clone();
            self.set_fader(&target, p);
            return;
        }
        if id == "mixer5.level" {
            let old = self.faders.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id.starts_with("s3m_pcf.") {
            // the row's own PCF plate's faders: the settings box carries them to the
            // engine, never the original's protocol
            let old = self.faders.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        if id.starts_with("fx_") {
            // a dedicated rack's faders (its PCF plate, Module 5, Passo 5): the
            // settings box carries them to the engine, never the protocol
            let old = self.faders.insert(id.into(), p).unwrap_or(-1);
            if old < 0 || old != p {
                self.emit(Event::Studio(StudioUiEvent::Edit));
            }
            return;
        }
        let old = self.faders.insert(id.into(), p).unwrap_or(-1);
        if old < 0 || behavior::fader_send(old) != behavior::fader_send(p) {
            self.set_event(id, behavior::fader_send(p));
        }
    }

    pub fn switch(&self, id: &str) -> u8 {
        if id == "transport.mode" {
            return u8::from(self.transport.song_mode);
        }
        self.switches.get(id).copied().unwrap_or(0)
    }

    /// The position (0 or 1) a switch draws and a click flips from: its value by
    /// [`behavior::switch_position`]. [`Panel::switch`] keeps the value the song holds.
    pub fn switch_position(&self, id: &str) -> u8 {
        behavior::switch_position(id, self.switch(id))
    }

    pub fn set_switch(&mut self, id: &str, v: u8) {
        if id == "transport.mode" {
            self.transport.song_mode = v != 0;
            self.set_event(id, v as i32);
            if !self.transport.song_mode {
                // pattern mode turns record off: `{2, 0}` after `{0, 0}`, whatever record was
                // (`sub_42A058`, 0x42A4B0..0x42A4CC)
                self.transport.recording = false;
                self.set_event("transport.record", 0);
            }
            return;
        }
        // the row's own FX plates' switches never reach the original's protocol: the
        // settings box carries them to the engine
        if id.starts_with("s3m_") {
            if self.switches.insert(id.into(), v) == Some(v) {
                return;
            }
            self.emit(Event::Studio(StudioUiEvent::Edit));
            return;
        }
        // a dedicated rack's switches (Module 5, Passo 5): the same, never the protocol
        if id.starts_with("fx_") {
            if self.switches.insert(id.into(), v) == Some(v) {
                return;
            }
            self.emit(Event::Studio(StudioUiEvent::Edit));
            return;
        }
        if self.switches.insert(id.into(), v) == Some(v) {
            return;
        }
        self.set_event(id, v as i32);
    }

    /// Seeds a dedicated rack's plate values from a chunk's block (no events): the
    /// values a load read, into the knobs, faders, switches, toggles and numbers the
    /// plates draw from. `prefix` is the plates' section prefix (`fx_tb303_1` for a
    /// machine's rack, `s3m` for the sampler's — whose pattern and length also land
    /// in the struct fields the displays read).
    pub fn apply_dedicated(&mut self, prefix: &str, fx: &rbs::DedicatedFx) {
        let pcf = format!("{prefix}_pcf");
        let delay = format!("{prefix}_delay");
        let dist = format!("{prefix}_dist");
        let comp = format!("{prefix}_comp");
        for (id, v) in [
            (format!("{pcf}.freq"), i32::from(fx.pcf_freq)),
            (format!("{pcf}.q"), i32::from(fx.pcf_q)),
            (format!("{pcf}.amt"), i32::from(fx.pcf_amt)),
            (format!("{pcf}.dec"), i32::from(fx.pcf_dec)),
        ] {
            self.faders.insert(id, v);
        }
        for (id, v) in [
            (format!("{delay}.pan"), i32::from(fx.delay_pan)),
            (format!("{delay}.feedback"), i32::from(fx.delay_feedback)),
            (format!("{dist}.amount"), i32::from(fx.dist_amount)),
            (format!("{dist}.shape"), i32::from(fx.dist_shape)),
            (format!("{comp}.ratio"), i32::from(fx.comp_ratio)),
            (format!("{comp}.threshold"), i32::from(fx.comp_threshold)),
        ] {
            self.knobs.insert(id, v);
        }
        for (id, v) in [
            (format!("{pcf}.on"), fx.pcf_enabled),
            (format!("{delay}.on"), fx.delay_enabled),
            (format!("{dist}.on"), fx.dist_enabled),
            (format!("{comp}.on"), fx.comp_enabled),
        ] {
            self.toggles.insert(id, v);
        }
        self.switches.insert(format!("{pcf}.mode"), fx.pcf_mode);
        self.switches
            .insert(format!("{delay}.triplet"), u8::from(fx.delay_triplet));
        self.numbers
            .insert(format!("{pcf}.pattern"), i32::from(fx.pcf_pattern));
        self.numbers
            .insert(format!("{delay}.steps"), i32::from(fx.delay_steps));
        if prefix == "s3m" {
            self.s3m_pcf_pattern = fx.pcf_pattern;
            self.s3m_delay_steps = fx.delay_steps;
        }
    }

    /// A dedicated rack's plate values as a chunk's block, for the save: the knobs,
    /// faders, switches, toggles and numbers the plates hold, in the chunk's scales.
    /// `prefix` as in [`apply_dedicated`]. A value never touched reads as the
    /// plate's demo value.
    pub fn dedicated_fx(&self, prefix: &str) -> rbs::DedicatedFx {
        let pcf = format!("{prefix}_pcf");
        let delay = format!("{prefix}_delay");
        let dist = format!("{prefix}_dist");
        let comp = format!("{prefix}_comp");
        let fader = |id: &str, d: i32| self.faders.get(id).copied().unwrap_or(d);
        let knob = |id: &str, d: i32| self.knobs.get(id).copied().unwrap_or(d);
        let switch = |id: &str, d: u8| self.switches.get(id).copied().unwrap_or(d);
        let toggle = |id: &str| self.toggles.get(id).copied().unwrap_or(false);
        let pattern = if prefix == "s3m" {
            i32::from(self.s3m_pcf_pattern)
        } else {
            self.numbers
                .get(&format!("{pcf}.pattern"))
                .copied()
                .unwrap_or(25)
        };
        let steps = if prefix == "s3m" {
            i32::from(self.s3m_delay_steps)
        } else {
            self.numbers
                .get(&format!("{delay}.steps"))
                .copied()
                .unwrap_or(3)
        };
        rbs::DedicatedFx {
            pcf_enabled: toggle(&format!("{pcf}.on")),
            pcf_pattern: pattern as u8,
            pcf_mode: switch(&format!("{pcf}.mode"), 1),
            pcf_freq: fader(&format!("{pcf}.freq"), 0) as u16,
            pcf_q: fader(&format!("{pcf}.q"), 550) as u16,
            pcf_amt: fader(&format!("{pcf}.amt"), 999) as u16,
            pcf_dec: fader(&format!("{pcf}.dec"), 300) as u16,
            delay_enabled: toggle(&format!("{delay}.on")),
            delay_steps: steps as u8,
            delay_triplet: switch(&format!("{delay}.triplet"), 1) != 0,
            delay_pan: knob(&format!("{delay}.pan"), 500) as u16,
            delay_feedback: knob(&format!("{delay}.feedback"), 420) as u16,
            dist_enabled: toggle(&format!("{dist}.on")),
            dist_amount: knob(&format!("{dist}.amount"), 500) as u16,
            dist_shape: knob(&format!("{dist}.shape"), 500) as u16,
            comp_enabled: toggle(&format!("{comp}.on")),
            comp_ratio: knob(&format!("{comp}.ratio"), 500) as u16,
            comp_threshold: knob(&format!("{comp}.threshold"), 500) as u16,
        }
    }

    /// A dedicated rack's engine settings as plate values (the reverse of
    /// [`orb_engine::studio::DedicatedFxSettings::from`]): the plugin's saved
    /// racks seed the panel when the editor opens, so the MIX column shows what
    /// the engine plays. `prefix` as in [`apply_dedicated`].
    pub fn apply_dedicated_settings(
        &mut self,
        prefix: &str,
        s: &orb_engine::studio::DedicatedFxSettings,
    ) {
        let pcf = format!("{prefix}_pcf");
        let delay = format!("{prefix}_delay");
        let dist = format!("{prefix}_dist");
        let comp = format!("{prefix}_comp");
        let fader = |v: f64| (v * 999.0).round() as i32;
        let knob = |v: f64| (v * 1000.0).round() as i32;
        for (id, v) in [
            (format!("{pcf}.freq"), fader(s.pcf.freq)),
            (format!("{pcf}.q"), fader(s.pcf.q)),
            (format!("{pcf}.amt"), fader(s.pcf.amt)),
            (format!("{pcf}.dec"), fader(s.pcf.dec)),
        ] {
            self.faders.insert(id, v);
        }
        for (id, v) in [
            (
                format!("{delay}.pan"),
                ((s.delay.pan + 1.0) * 500.0).round() as i32,
            ),
            (format!("{delay}.feedback"), knob(s.delay.feedback)),
            (format!("{dist}.amount"), knob(s.dist.amount)),
            (format!("{dist}.shape"), knob(s.dist.shape)),
            (format!("{comp}.ratio"), knob(s.comp.ratio)),
            (format!("{comp}.threshold"), knob(s.comp.threshold)),
        ] {
            self.knobs.insert(id, v);
        }
        for (id, v) in [
            (format!("{pcf}.on"), s.pcf.enabled),
            (format!("{delay}.on"), s.delay.enabled),
            (format!("{dist}.on"), s.dist.enabled),
            (format!("{comp}.on"), s.comp.enabled),
        ] {
            self.toggles.insert(id, v);
        }
        // the plate's mode switch is the master's semantics (1 = low-pass); the
        // engine's mode is inverted (0 = low-pass, 1 = band-pass)
        self.switches
            .insert(format!("{pcf}.mode"), u8::from(s.pcf.mode == 0));
        self.switches
            .insert(format!("{delay}.triplet"), u8::from(s.delay.triplet));
        self.numbers
            .insert(format!("{pcf}.pattern"), i32::from(s.pcf.pattern));
        self.numbers
            .insert(format!("{delay}.steps"), i32::from(s.delay.steps));
        if prefix == "s3m" {
            self.s3m_pcf_pattern = s.pcf.pattern;
            self.s3m_delay_steps = s.delay.steps;
        }
    }

    /// A lane's stored knob value: 500 where nothing was touched yet, except the region
    /// (the whole sample) and the trim the machine's voice defaults come from.
    pub fn sampler_lane_value(&self, lane: usize, name: &str) -> i32 {
        let default = match name {
            "start" => 0,
            "end" => 1000,
            "level" => 560,
            "attack" => 900,
            "release" => 14,
            "gate" => 800,
            "warp_bpm" => 430,
            "warp_beats" => 200,
            _ => 500,
        };
        self.knobs
            .get(&format!("lane{lane}.{name}"))
            .copied()
            .unwrap_or(default)
    }

    /// A lane's stored flag.
    pub fn sampler_lane_flag(&self, lane: usize, name: &str) -> bool {
        self.knobs
            .get(&format!("lane{lane}.{name}"))
            .copied()
            .unwrap_or(0)
            != 0
    }

    /// The selected lane's chop for the wave screen.
    pub fn sampler_wave_slices(&self) -> u8 {
        self.sampler_slices[self.sampler_lane]
    }

    /// The selected lane's played region, as (start, end) fractions of the sample.
    pub fn sampler_wave_region(&self) -> (f32, f32) {
        (
            self.sampler_lane_value(self.sampler_lane, "start") as f32 / 1000.0,
            self.sampler_lane_value(self.sampler_lane, "end") as f32 / 1000.0,
        )
    }

    /// A click or drag on the wave screen trims the selected lane's region: the edge the
    /// pointer is nearer moves to `frac` (the acid's trim; the gap never closes). `fresh`
    /// picks the edge again; a drag keeps the edge it started with.
    pub fn wave_drag(&mut self, frac: f32, fresh: bool) {
        let frac = (frac.clamp(0.0, 1.0) * 1000.0).round() as i32;
        let lane = self.sampler_lane;
        let start = self.sampler_lane_value(lane, "start");
        let end = self.sampler_lane_value(lane, "end");
        // near an edge trims it (the acid's trim); inside, the drag moves the region
        // whole, keeping the length
        const EDGE: i32 = 60;
        if fresh {
            if frac - start <= EDGE || end - frac <= EDGE {
                self.wave_edge = Some(frac - start <= end - frac);
                self.wave_move = None;
            } else {
                self.wave_edge = None;
                self.wave_move = Some((frac, start, end));
            }
        }
        if let Some((grab, s0, e0)) = self.wave_move {
            let len = e0 - s0;
            let new_start = (s0 + (frac - grab)).clamp(0, 1000 - len);
            self.knobs.insert(format!("lane{lane}.start"), new_start);
            self.knobs
                .insert(format!("lane{lane}.end"), new_start + len);
            self.emit(Event::Studio(StudioUiEvent::Edit));
            return;
        }
        let entry = self.wave_edge.unwrap_or(true);
        let (a, b) = if entry {
            (frac.min(end - 1), end)
        } else {
            (start, frac.max(start + 1))
        };
        self.knobs
            .insert(format!("lane{lane}.start"), a.clamp(0, 999));
        self.knobs
            .insert(format!("lane{lane}.end"), b.clamp(1, 1000));
        self.emit(Event::Studio(StudioUiEvent::Edit));
    }

    /// A double click on the wave screen resets the selected lane's region to the sample.
    pub fn wave_reset(&mut self) {
        let lane = self.sampler_lane;
        self.knobs.insert(format!("lane{lane}.start"), 0);
        self.knobs.insert(format!("lane{lane}.end"), 1000);
        self.wave_edge = None;
        self.wave_move = None;
        self.emit(Event::Studio(StudioUiEvent::Edit));
    }

    /// Selects a TR-808 / TR-909 instrument from a legend click.
    pub fn select_instrument(&mut self, machine808: bool, i: usize) {
        if machine808 {
            self.inst808 = i;
        } else {
            self.inst909 = i;
        }
    }

    // ---- the engine's values -------------------------------------------------------------

    /// Takes the engine's value `v` for the control `id` without sending it back: a knob or
    /// fader moves only when the value it would send differs (so the position the user dragged
    /// to is kept), a toggle, switch or number takes it. A control being dragged keeps its
    /// position. Unknown ids are ignored.
    pub fn adopt(&mut self, id: &str, v: i32) {
        // a MIX column id adopts its canonical id
        if let Some(target) = mix303_target(id) {
            let target = target.clone();
            self.adopt(&target, v);
            return;
        }
        if self.held.as_deref() == Some(id) {
            return;
        }
        // a pattern section's on/off switch is the row's state (the toggle map is not read)
        if let Some(r) = id
            .strip_suffix(".on")
            .and_then(|s| index_of(s, "pattern"))
            .filter(|&r| r < 4)
        {
            self.rows[r].enabled = v != 0;
        } else if let Some(p) = self.knobs.get_mut(id) {
            if behavior::knob_send(*p) != v {
                *p = behavior::knob_from_engine(v);
            }
        } else if let Some(p) = self.faders.get_mut(id) {
            if behavior::fader_send(*p) != v {
                *p = behavior::knob_from_engine(v).min(behavior::FADER_MAX);
            }
        } else if let Some(t) = self.toggles.get_mut(id) {
            *t = v != 0;
        } else if let Some(s) = self.switches.get_mut(id) {
            *s = v as u8;
        } else if let Some(n) = self.numbers.get_mut(id) {
            *n = v;
        } else if id == "mixer.pcf_id" {
            self.pcf_id = v as u8;
        } else if id == "mixer.comp_id" {
            self.comp_id = v as u8;
        }
    }

    /// Takes the pattern the engine selects in row `r`; the shown bank follows it.
    pub fn adopt_pattern(&mut self, r: usize, pattern: u8) {
        let row = &mut self.rows[r];
        if row.pattern != pattern {
            row.pattern = pattern;
            row.bank = pattern / 8;
        }
    }

    // ---- toggles and presses ------------------------------------------------------------

    /// The on/off state of a toggle-like control.
    pub fn toggle_on(&self, id: &str) -> bool {
        let (sec, name) = id.split_once('.').unwrap_or((id, ""));
        match (sec, name) {
            ("ondamoler", n) if n.starts_with("lane") => {
                let i: usize = n["lane".len()..].parse().unwrap_or(1);
                self.sampler_lane == (i - 1).clamp(0, 7)
            }
            ("ondamoler", "warp") => self
                .toggles
                .get(&format!("lane{}.warp", self.sampler_lane))
                .copied()
                .unwrap_or(false),
            ("ondamoler", "reverse") => self
                .toggles
                .get(&format!("lane{}.reverse", self.sampler_lane))
                .copied()
                .unwrap_or(false),
            ("ondamoler", n) if n.starts_with("slice_") => {
                self.sampler_slices[self.sampler_lane]
                    == n.trim_start_matches("slice_").parse().unwrap_or(0)
            }
            ("ondamoler", n) if n.starts_with("mode_") => {
                self.sampler_modes[self.sampler_lane]
                    == match n.trim_start_matches("mode_") {
                        "autocut" => 1,
                        "gate" => 2,
                        "loop" => 3,
                        _ => 0,
                    }
            }
            // The sampler bus's routing buttons are its own flags, not the machines'
            // shared PCF/COMP routing (which one channel owns).
            ("mixer5", _) => self.toggles.get(id).copied().unwrap_or(false),
            // The MIX column's SOLO is the solo array, not a toggle.
            (sec, "solo") if sec.starts_with("mix303_") => {
                mix303_channel(sec).is_some_and(|r| self.solo[r])
            }
            (sec, "c") if sec.starts_with("mix303_") => {
                // The C key is lit while the channel's dedicated compressor is on.
                mix303_channel(sec).is_some_and(|r| {
                    self.toggles
                        .get(&format!("fx_tb303_{}_comp.on", r + 1))
                        .copied()
                        .unwrap_or(false)
                })
            }
            ("transport", "loop") => self.transport.looping,
            ("transport", "record") => self.transport.recording,
            ("tr909", "flam_button") => self.flam_button,
            (_, "shuffle") if sec.starts_with("pattern") => {
                let r = index_of(sec, "pattern").unwrap_or(0);
                if r >= 4 {
                    // a module band's shuffle switch is its own toggle, not a fixed row's
                    self.toggles.get(id).copied().unwrap_or(false)
                } else {
                    self.rows[r].shuffle[self.rows[r].pattern as usize]
                }
            }
            (_, "on") if sec.starts_with("pattern") => {
                let r = index_of(sec, "pattern").unwrap_or(0);
                if r >= 4 {
                    // a module pattern bar's on switch is its own toggle, seeded on
                    self.toggles.get(id).copied().unwrap_or(false)
                } else {
                    self.rows[r].enabled
                }
            }
            (_, "pcf") if sec.starts_with("mixer") => {
                self.pcf_id as usize == index_of(sec, "mixer").unwrap_or(0) + 1
            }
            (_, "comp") if sec.starts_with("mixer") => {
                self.comp_id as usize == index_of(sec, "mixer").unwrap_or(0) + 2
            }
            ("master", "comp") => self.comp_id == 1,
            _ => self.toggles.get(id).copied().unwrap_or(false),
        }
    }

    /// The mouse-down action of a toggle, trigger, grid, radio or mode control.
    /// `now` is the time in seconds (for the 303 note flash).
    pub fn press(&mut self, id: &str, now: f64) {
        let Some((sec, name)) = id.split_once('.') else {
            return;
        };
        // A module band's controls are visual only until their sequencer lands (Module 5,
        // Fase 1): a module's pattern buttons or keys must never rewrite a fixed row's
        // state through the clamped indices below (pattern5 would be row 3, tb303_3 the
        // second 303).
        if index_of(sec, "pattern").is_some_and(|n| n >= 4)
            || index_of(sec, "tb303_").is_some_and(|k| k >= 2)
        {
            return;
        }
        match sec {
            "transport" => self.press_transport(name),
            s if s.starts_with("pattern") => {
                let r = index_of(s, "pattern").unwrap_or(0).min(3);
                self.press_pattern(r, name);
            }
            s if s.starts_with("tb303_") => {
                let k = index_of(s, "tb303_").unwrap_or(0).min(1);
                self.press_303(k, name, now);
            }
            // The MIX column (the mixer's channel at the row's right end): SOLO is
            // UI state only (the engine has no solo) — `apply_channels` resolves it
            // with the remembered MUTE into the `mixerN.mute` toggles the engine
            // hears; the C key flips the channel's dedicated compressor (there is no
            // COMP face to open); the activity LED mutes the channel, like the
            // ORB-338X fork's.
            s if s.starts_with("mix303_") => {
                let Some(r) = mix303_channel(s) else {
                    return;
                };
                match name {
                    "solo" => {
                        self.solo[r] = !self.solo[r];
                        self.apply_channels();
                    }
                    "c" => {
                        let id = format!("fx_tb303_{}_comp.on", r + 1);
                        let v = !self.toggles.get(&id).copied().unwrap_or(false);
                        self.toggles.insert(id, v);
                        self.emit(Event::Studio(StudioUiEvent::Edit));
                    }
                    // an FX label toggles its dedicated effect on or off (the label
                    // lights green while it is on, like the C key); the settings box
                    // follows on the next frame, when the racks differ
                    "delay_label" | "dist_label" | "pcf_label" | "comp_label" => {
                        let plate = name.strip_suffix("_label").unwrap_or(name);
                        let id = format!("fx_tb303_{}_{plate}.on", r + 1);
                        let v = !self.toggles.get(&id).copied().unwrap_or(false);
                        self.toggles.insert(id, v);
                    }
                    "activity" => {
                        self.mute[r] = !self.mute[r];
                        self.apply_channels();
                    }
                    _ => {}
                }
            }
            "tr909" if name == "flam_button" => {
                self.flam_button = !self.flam_button;
            }
            "ondamoler" => match name {
                n if n.starts_with("lane") => {
                    let i: usize = n["lane".len()..].parse().unwrap_or(1);
                    let i = (i - 1).clamp(0, 7);
                    self.sampler_lane = i;
                    self.emit(Event::Studio(StudioUiEvent::Audition { lane: i, step: 0 }));
                }
                n if n.starts_with("mode_") => {
                    self.sampler_modes[self.sampler_lane] = match n.trim_start_matches("mode_") {
                        "autocut" => 1,
                        "gate" => 2,
                        "loop" => 3,
                        _ => 0,
                    };
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "warp" => {
                    let key = format!("lane{}.warp", self.sampler_lane);
                    let v = !self.toggles.get(&key).copied().unwrap_or(false);
                    self.toggles.insert(key, v);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "reverse" => {
                    let key = format!("lane{}.reverse", self.sampler_lane);
                    let v = !self.toggles.get(&key).copied().unwrap_or(false);
                    self.toggles.insert(key, v);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                n if n.starts_with("slice_") => {
                    self.sampler_slices[self.sampler_lane] =
                        n.trim_start_matches("slice_").parse().unwrap_or(0);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                n if n.starts_with("step") => {
                    let i: usize = n["step".len()..].parse().unwrap_or(1);
                    let i = self.sampler_bar * 16 + (i - 1).clamp(0, 15);
                    let step = &mut self.sampler_steps[self.sampler_lane][i];
                    *step = if *step == 0 { 100 } else { 0 };
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                    // the key hit plays its slice at once: the chop is cut by ear, with
                    // the transport stopped as well as running
                    self.emit(Event::Studio(StudioUiEvent::Audition {
                        lane: self.sampler_lane,
                        step: i,
                    }));
                }
                "bar_up" | "bar_down" => {
                    let d = if name.ends_with("up") { 1 } else { -1 };
                    self.sampler_bar = (self.sampler_bar as i32 + d).clamp(0, 31) as usize;
                    self.numbers
                        .insert("ondamoler.bar".into(), self.sampler_bar as i32 + 1);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "load" => {
                    let lane = self.sampler_lane;
                    self.emit(Event::Studio(StudioUiEvent::Load { lane }));
                }
                _ => {}
            },
            // The row's own FX plates (the S·PCF and S·DLY, and the S·DIST and
            // S·COMP of its dedicated rack): their toggles flip, the displays'
            // arrows step the pattern and the length
            "s3m_pcf" | "s3m_delay" | "s3m_dist" | "s3m_comp" => match name {
                "on" => {
                    let v = !self.toggles.get(id).copied().unwrap_or(false);
                    self.toggles.insert(id.into(), v);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "pattern_up" | "pattern_down" => {
                    let d = if name.ends_with("up") { 1 } else { -1 };
                    self.s3m_pcf_pattern = (i16::from(self.s3m_pcf_pattern) + d).clamp(1, 25) as u8;
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "steps_up" | "steps_down" => {
                    let d = if name.ends_with("up") { 1 } else { -1 };
                    self.s3m_delay_steps = (i16::from(self.s3m_delay_steps) + d).clamp(1, 16) as u8;
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                _ => {}
            },
            // A dedicated rack's plates (Module 5, Passo 5): their toggles flip, the
            // displays' arrows step the pattern and the length, which live in the
            // numbers map (one per rack, not a struct field like the sampler's)
            s if s.starts_with("fx_") => match name {
                "on" => {
                    let v = !self.toggles.get(id).copied().unwrap_or(false);
                    self.toggles.insert(id.into(), v);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "pattern_up" | "pattern_down" => {
                    let d = if name.ends_with("up") { 1 } else { -1 };
                    let key = format!("{s}.pattern");
                    let v = self.numbers.get(&key).copied().unwrap_or(25);
                    self.numbers.insert(key, (v + d).clamp(1, 25));
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                "steps_up" | "steps_down" => {
                    let d = if name.ends_with("up") { 1 } else { -1 };
                    let key = format!("{s}.steps");
                    let v = self.numbers.get(&key).copied().unwrap_or(3);
                    self.numbers.insert(key, (v + d).clamp(1, 16));
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                _ => {}
            },
            // The 3-M4T1C bus's switches are its own flags (the engine's mixer has four
            // channels; a fifth's message would be out of range), so they never reach the
            // original's protocol either.
            "mixer5" => match name {
                "mute" | "dist" | "pcf" | "comp" => {
                    let v = !self.toggles.get(id).copied().unwrap_or(false);
                    self.toggles.insert(id.into(), v);
                    self.emit(Event::Studio(StudioUiEvent::Edit));
                }
                _ => {}
            },
            s if s.starts_with("mixer") => {
                // 0-based, unclamped: the sampler bus (`mixer5`) is not a channel
                let m = index_of(s, "mixer").unwrap_or(0);
                let c = m.min(3);
                match name {
                    "pcf" => {
                        self.pcf_id = if self.pcf_id as usize == c + 1 {
                            0
                        } else {
                            c as u8 + 1
                        };
                        self.set_event("mixer.pcf_id", self.pcf_id as i32);
                    }
                    "comp" => {
                        self.comp_id = if self.comp_id as usize == c + 2 {
                            0
                        } else {
                            c as u8 + 2
                        };
                        self.set_event("mixer.comp_id", self.comp_id as i32);
                    }
                    // the top strip's mute is the same remembered mute as the MIX
                    // column's activity LED (the ORB fork's `apply_channels`)
                    "mute" if m < 4 => {
                        self.mute[c] = !self.mute[c];
                        self.apply_channels();
                    }
                    _ => self.flip(id),
                }
            }
            "master" if name == "comp" => {
                self.comp_id = if self.comp_id == 1 { 0 } else { 1 };
                self.set_event("mixer.comp_id", self.comp_id as i32);
            }
            _ => {
                if name == "on" {
                    self.flip(id);
                }
            }
        }
    }

    fn flip(&mut self, id: &str) {
        let v = !self.toggles.get(id).copied().unwrap_or(false);
        self.toggles.insert(id.into(), v);
        self.set_event(id, v as i32);
    }

    fn press_transport(&mut self, name: &str) {
        let t = &mut self.transport;
        match name {
            "play" => {
                t.play();
                self.emit(Event::Press {
                    id: "transport.play".into(),
                });
            }
            "stop" => {
                // Playing: stop `{1, 0}`; stopped: locate `{8, t}` (`sub_429FE6`).
                let was_playing = t.playing;
                let was_recording = t.recording;
                t.stop();
                if was_recording {
                    self.set_event("transport.record", 0);
                }
                if was_playing {
                    self.emit(Event::Press {
                        id: "transport.stop".into(),
                    });
                } else {
                    let position = self.transport.position;
                    self.set_event("transport.position", position);
                }
            }
            // the button works in song mode only (its test at 0x42A1C7 is inside the song-mode
            // block of `sub_42A058`)
            "record" if t.song_mode => {
                t.recording = !t.recording;
                let v = t.recording as i32;
                self.set_event("transport.record", v);
            }
            "loop" => {
                t.looping = !t.looping;
                let v = t.looping as i32;
                self.set_event("transport.loop", v);
            }
            "mode" => {
                let v = !self.transport.song_mode as u8;
                self.set_switch("transport.mode", v);
            }
            _ => {}
        }
    }

    fn press_pattern(&mut self, r: usize, name: &str) {
        if let Some(n) = name.strip_prefix("pattern") {
            let b: u8 = n.parse().unwrap_or(1);
            let row = &mut self.rows[r];
            row.pattern = (b - 1) + 8 * row.bank;
            let pattern = row.pattern;
            self.focus = r;
            self.emit(Event::Pattern { row: r, pattern });
        } else if let Some(letter) = name.strip_prefix("bank") {
            self.rows[r].bank = letter.as_bytes()[0] - b'A';
        } else if name == "shuffle" {
            let row = &mut self.rows[r];
            let i = row.pattern as usize;
            row.shuffle[i] = !row.shuffle[i];
            let v = row.shuffle[i] as i32;
            self.set_event(&format!("pattern{}.shuffle", r + 1), v);
        } else if name == "on" {
            let row = &mut self.rows[r];
            row.enabled = !row.enabled;
            let v = row.enabled as i32;
            self.set_event(&format!("pattern{}.on", r + 1), v);
        }
    }

    fn press_303(&mut self, k: usize, name: &str, now: f64) {
        let pattern = self.rows[k].pattern;
        let s = &mut self.synth[k];
        let edit = s.edit as usize;
        let mut sent: Option<(u8, u8)> = None;
        let mut also: Option<(u8, u8)> = None;
        if let Some(n) = name.strip_prefix("key") {
            let note: u8 = n.parse().unwrap_or(0);
            s.patterns[pattern as usize][edit].note = note;
            s.flash_until = now + NOTE_FLASH;
            sent = Some((0, note));
            // out of pitch mode the key's note is heard, the song playing or not
            // (a Shift click is not: `App` drops it); in pitch mode the key's step
            // plays, a rest becomes a note, and the note is heard only while the
            // song is stopped (the ORB-338X fork's `audition.rs`)
            if !s.pitch_mode {
                self.audition = Some((k, pattern, edit, true));
            }
            if s.pitch_mode {
                let st = &mut s.patterns[pattern as usize][edit];
                if st.rest {
                    st.rest = false;
                    also = Some((5, 0));
                }
                s.move_edit(1);
                self.audition = Some((k, pattern, edit, false));
            }
        } else {
            let st = &mut s.patterns[pattern as usize][edit];
            match name {
                "slide" => {
                    st.slide = !st.slide;
                    sent = Some((1, st.slide as u8));
                }
                "accent" | "accent_flag" => {
                    // `accent` is the classic skin's flag (and the keyboard's P key):
                    // the modern skin's flag is `accent_flag`, the knob keeps `accent`
                    st.accent = !st.accent;
                    sent = Some((2, st.accent as u8));
                }
                "up" => {
                    st.up = !st.up;
                    sent = Some((3, st.up as u8));
                }
                "down" => {
                    st.down = !st.down;
                    sent = Some((4, st.down as u8));
                }
                "note_pause" => {
                    st.rest = !st.rest;
                    sent = Some((5, st.rest as u8));
                }
                "step" => s.move_edit(1),
                "back" => s.move_edit(-1),
                "pitch_button" => s.toggle_pitch(),
                "clear" => {
                    s.patterns[pattern as usize] = [Step303::default(); 16];
                    self.events.push(Event::Clear303 { synth: k, pattern });
                }
                _ => {}
            }
        }
        for (field, value) in sent.into_iter().chain(also) {
            self.emit(Event::Step303 {
                synth: k,
                pattern,
                step: edit,
                field,
                value,
            });
        }
    }

    /// The 16 steps of 303 `k`'s selected pattern (the GENERATE menu, `generate.rs`).
    pub fn pattern_303(&self, k: usize) -> [Step303; 16] {
        self.synth[k].patterns[self.rows[k].pattern as usize]
    }

    /// Writes the 16 steps of 303 `k`'s selected pattern and sends each field that changed, as
    /// a press of its button or key would (the GENERATE menu, `generate.rs`).
    pub fn set_pattern_303(&mut self, k: usize, steps: [Step303; 16]) {
        self.set_pattern_303_at(k, self.rows[k].pattern, steps);
    }

    /// [`Panel::set_pattern_303`] for 303 `k`'s pattern `pattern`, selected or not (the
    /// GENERATE menu's UNDO and REDO, `generate.rs`).
    pub fn set_pattern_303_at(&mut self, k: usize, pattern: u8, steps: [Step303; 16]) {
        let old = std::mem::replace(&mut self.synth[k].patterns[pattern as usize], steps);
        for (step, (o, n)) in old.iter().zip(steps.iter()).enumerate() {
            let fields = [
                (o.note, n.note),
                (o.slide as u8, n.slide as u8),
                (o.accent as u8, n.accent as u8),
                (o.up as u8, n.up as u8),
                (o.down as u8, n.down as u8),
                (o.rest as u8, n.rest as u8),
            ];
            for (field, (a, b)) in fields.into_iter().enumerate() {
                if a != b {
                    self.emit(Event::Step303 {
                        synth: k,
                        pattern,
                        step,
                        field: field as u8,
                        value: b,
                    });
                }
            }
        }
    }

    /// The state of a 303's step LED `i` (the ORB-338X fork's `model.rs`): the step
    /// playing now, the step being edited, a step inside the pattern's length, or off.
    pub fn step_led(&self, k: usize, i: usize) -> &'static str {
        if self.playing_step303[k] == Some(i) {
            "play"
        } else if self.synth[k].edit as usize == i {
            "sel"
        } else if i < self.rows[k].len[self.rows[k].pattern as usize] as usize {
            "on"
        } else {
            "off"
        }
    }

    /// Whether the mixer's channel `c` (0..=3) sounds: on, and either no SOLO is
    /// held anywhere or this channel is soloed.
    pub fn channel_active(&self, c: usize) -> bool {
        self.toggle_on(&format!("mixer{}.mute", c + 1))
            && (self.solo.iter().all(|s| !s) || self.solo[c])
    }

    /// The channel enables the engine hears: a channel sounds when it is soloed, or
    /// when no SOLO is held anywhere and it is not muted. The `mixerN.mute` toggles
    /// hold the resolved enables, so the engine (which has no solo) hears them
    /// through the usual `Event::Set`; only a change sends.
    pub fn apply_channels(&mut self) {
        let any_solo = self.solo.iter().any(|s| *s);
        for c in 0..4 {
            let want = self.solo[c] || (!any_solo && !self.mute[c]);
            let id = format!("mixer{}.mute", c + 1);
            if self.toggle_on(&id) != want {
                self.toggles.insert(id.clone(), want);
                self.set_event(&id, want as i32);
            }
        }
    }

    /// A song load's lamps: the mute intent is the song's channel enables (a channel
    /// the song has off loads as muted), no SOLO held; the resolved enables follow.
    pub fn lamps_loaded(&mut self) {
        for c in 0..4 {
            self.mute[c] = !self.toggle_on(&format!("mixer{}.mute", c + 1));
        }
        self.solo = [false; 4];
        self.apply_channels();
    }

    /// Shift+click on a channel control (`id`): clears that kind for every channel —
    /// the solos from a MIX column's SOLO, the mutes from its activity LED or the top
    /// strip's mute — instead of flipping the one channel. True when it handled the
    /// click (the sampler bus's `mixer5.mute` is not a channel: untouched).
    pub fn shift_press(&mut self, id: &str) -> bool {
        let Some((sec, name)) = id.split_once('.') else {
            return false;
        };
        if sec.starts_with("mix303_") {
            match name {
                "solo" => self.solo = [false; 4],
                "activity" => self.mute = [false; 4],
                _ => return false,
            }
        } else if index_of(sec, "mixer").is_some_and(|n| n < 4) {
            match name {
                "mute" => self.mute = [false; 4],
                _ => return false,
            }
        } else {
            return false;
        }
        self.apply_channels();
        true
    }

    /// A click on a 303's LFO mode button (`tb303_N.<param>_lfo_mode`): the button's
    /// left half toggles the tempo sync, the right half flips the wave (the
    /// ORB-338X fork's `lfo.rs`).
    pub fn press_lfo_mode(&mut self, id: &str, half: u8) {
        let Some((k, p)) = lfo_of(id).filter(|(k, _)| *k < 2) else {
            return;
        };
        let mode = &mut self.lfo_mode[k][p];
        if half == 0 {
            mode.sync = !mode.sync;
        } else {
            mode.shape = match mode.shape {
                LfoShape::Sine => LfoShape::SampleHold,
                LfoShape::SampleHold => LfoShape::Sine,
            };
        }
    }

    // ---- the arrows next to the displays ------------------------------------------------

    /// One step of a repeat or wind button: `id` is the arrow's layout id (`..._up` or
    /// `..._down`).
    pub fn arrow(&mut self, id: &str) {
        // Rewind, Fast forward, Bar, Loop start and Loop length are tested inside the
        // song-mode block of `sub_42A058` (`this+44` at 0x42A074, `je 0x42A2B5` skips it to the
        // loop switch and the tempo arrows): in pattern mode they do nothing at all.
        if !self.transport.song_mode
            && (matches!(id, "transport.rewind" | "transport.ff")
                || id.starts_with("transport.bar_")
                || id.starts_with("transport.loop_start_")
                || id.starts_with("transport.loop_length_"))
        {
            return;
        }
        if id == "transport.rewind" || id == "transport.ff" {
            // record goes off with the move: `{2, 0}` first
            if self.transport.recording {
                self.set_event("transport.record", 0);
            }
            self.transport.wind(id == "transport.ff");
            let position = self.transport.position;
            self.set_event("transport.position", position);
            return;
        }
        let Some((sec, name)) = id.split_once('.') else {
            return;
        };
        let (stem, up) = if let Some(s) = name.strip_suffix("_up") {
            (s, true)
        } else if let Some(s) = name.strip_suffix("_down") {
            (s, false)
        } else {
            return;
        };
        let d = if up { 1 } else { -1 };
        let (disp, value) = match (sec, stem) {
            ("transport", "tempo") => {
                self.transport.tempo_step(d);
                (format!("{sec}.{stem}"), self.transport.tempo)
            }
            ("transport", "bar") => {
                if !up && self.transport.recording {
                    self.set_event("transport.record", 0);
                }
                self.transport.bar_step(up);
                (format!("{sec}.{stem}"), self.transport.position)
            }
            ("transport", "loop_start") => {
                // Sends `{12, start}` then `{16, end}` (`sub_429E5B`).
                self.transport.loop_start_step(d * BAR);
                let start = self.transport.loop_start;
                self.set_event("transport.loop_start", start);
                ("transport.loop_end".to_string(), self.transport.loop_end)
            }
            ("transport", "loop_length") => {
                self.transport.loop_length_step(d * BAR);
                ("transport.loop_end".to_string(), self.transport.loop_end)
            }
            (s, "steps") if s.starts_with("pattern") => {
                let r = index_of(s, "pattern").unwrap_or(0).min(3);
                let row = &mut self.rows[r];
                let i = row.pattern as usize;
                row.len[i] = (row.len[i] as i32 + d).clamp(1, 16) as u8;
                (format!("{sec}.{stem}"), row.len[i] as i32)
            }
            ("delay", "steps") => {
                let v = (self.numbers["delay.steps"] + d).clamp(1, 32);
                self.numbers.insert("delay.steps".into(), v);
                ("delay.steps".into(), v)
            }
            ("pcf", "pattern") => {
                let v = (self.numbers["pcf.pattern"] + d).clamp(0, 54);
                self.numbers.insert("pcf.pattern".into(), v);
                ("pcf.pattern".into(), v)
            }
            _ => return,
        };
        self.set_event(&disp, value);
    }

    // ---- the drum machines --------------------------------------------------------------

    /// Sets a TR-808 step of the selected instrument.
    pub fn set_step808(&mut self, step: usize, on: bool) {
        self.put_step808(self.inst808, step, on);
    }

    fn put_step808(&mut self, i: usize, step: usize, on: bool) {
        if self.steps808[i][step] != on {
            self.steps808[i][step] = on;
            self.emit(Event::Step808 {
                instrument: i,
                step,
                on,
            });
        }
    }

    /// Sets a TR-909 step of the selected instrument; a hi-hat step clears the other hi-hat.
    pub fn set_step909(&mut self, step: usize, value: u8) {
        self.put_step909(self.inst909, step, value);
    }

    fn put_step909(&mut self, i: usize, step: usize, value: u8) {
        if self.steps909[i][step] == value {
            return;
        }
        self.steps909[i][step] = value;
        self.emit(Event::Step909 {
            instrument: i,
            step,
            value,
        });
        if value != 0 && (i == 8 || i == 9) {
            let other = 17 - i;
            if self.steps909[other][step] != 0 {
                self.steps909[other][step] = 0;
                self.emit(Event::Step909 {
                    instrument: other,
                    step,
                    value: 0,
                });
            }
        }
    }

    /// The new value a mouse down on a 909 step gives, from the current step and modifiers.
    pub fn step909_new_value(&self, step: usize, m: behavior::Mods) -> u8 {
        behavior::tr909_step_value(
            self.steps909[self.inst909][step],
            self.inst909 == 0,
            self.flam_button,
            m,
        )
    }

    // ---- the computer keyboard's own actions (docs/ui_spec.md section 10) ---------------------

    /// Numpad 1 / 2: locates to the loop start / the loop end (clamped to the last bar start)
    /// [C] (task-081): `sub_42D1D3` cases 5 / 6 (0x42D24C, 0x42D269) call 0x429DBF with
    /// `this+0x106C` / `this+0x1070` and send msg 8 (0x429D77); the song-mode byte is not
    /// tested, so it works in pattern mode too.
    pub fn locate_loop(&mut self, end: bool) {
        let t = &mut self.transport;
        t.position = (if end { t.loop_end } else { t.loop_start }).clamp(0, MAX_POS);
        let position = t.position;
        self.set_event("transport.position", position);
    }

    /// Tab / Shift+Tab on the focused 303: the step that is playing becomes a note
    /// (`rest` false) or a rest (`rest` true), in the pattern it plays. Nothing when the 303
    /// does not play.
    pub fn tap_303(&mut self, k: usize, rest: bool) {
        let Some(step) = self.playing_step303[k] else {
            return;
        };
        let pattern = self.rows[k].pattern;
        let st = &mut self.synth[k].patterns[pattern as usize][step];
        if st.rest != rest {
            st.rest = rest;
            self.emit(Event::Step303 {
                synth: k,
                pattern,
                step,
                field: 5,
                value: rest as u8,
            });
        }
    }

    /// A drum tap key: instrument `i` (0 = AC) of the 808 (`is808`) or the 909 is set on the
    /// step that is playing (the 909 with value 1, the AC row with 2), whatever the selected
    /// instrument is. Nothing when the machine does not play.
    pub fn tap_drum(&mut self, is808: bool, i: usize) {
        if is808 {
            if let Some(step) = self.playing_step808 {
                self.put_step808(i, step, true);
            }
        } else if let Some(step) = self.playing_step909 {
            self.put_step909(i, step, if i == 0 { 2 } else { 1 });
        }
    }

    // ---- what the displays show ---------------------------------------------------------

    /// The number a display shows; `None` is a disabled display. `id` is the display's
    /// layout id.
    pub fn display(&self, id: &str) -> Option<i32> {
        let (sec, name) = id.split_once('.')?;
        let t = &self.transport;
        match (sec, name) {
            ("transport", "tempo") => Some(t.tempo_display()),
            ("transport", "bar") => t.song_mode.then(|| t.bar_display()),
            ("transport", "loop_start") => t.song_mode.then(|| t.loop_start_display()),
            ("transport", "loop_length") => t.song_mode.then(|| t.loop_length_display()),
            (s, "steps") if s.starts_with("pattern") => {
                let r = &self.rows[index_of(s, "pattern")?.min(3)];
                Some(r.len[r.pattern as usize] as i32)
            }
            (s, "edit_step") if s.starts_with("tb303_") => {
                Some(self.synth[index_of(s, "tb303_")?.min(1)].edit as i32 + 1)
            }
            ("s3m_pcf", "pattern") => Some(self.s3m_pcf_pattern as i32),
            ("s3m_delay", "steps") => Some(self.s3m_delay_steps as i32),
            // A collapsed bar's level display (Module 5, Passo 3): the row's mixer
            // fader value; the sampler's is the mixer's fifth channel.
            (s, "level") => match s {
                "tb303_1" => Some(self.fader("mixer1.level")),
                "tb303_2" => Some(self.fader("mixer2.level")),
                "tr808" => Some(self.fader("mixer3.level")),
                "tr909" => Some(self.fader("mixer4.level")),
                "ondamoler" => Some(self.fader("mixer5.level")),
                _ => None,
            },
            // A collapsed bar's index display (Module 5, Passo 3): the machine's
            // number — the trailing digits of its section (`tb303_3` is the third
            // 303, `tr808_2` the second 808).
            (s, "index")
                if s.starts_with("tb303_")
                    || s.starts_with("tr808_")
                    || s.starts_with("tr909_") =>
            {
                s.rsplit('_').next().and_then(|n| n.parse().ok())
            }
            // A dedicated rack's index display (Module 5, Passo 5): the owner's
            // number, the same trailing digits (`fx_tb303_3` is the third 303's
            // rack; `fx_tr808` has none, like its bar).
            (s, "fxindex") if s.starts_with("fx_") => {
                s.rsplit('_').next().and_then(|n| n.parse().ok())
            }
            _ => self.numbers.get(id).copied(),
        }
    }

    /// How the control `c` looks in its current state at `now` (seconds); a skin draws it
    /// (docs/ui_spec.md section 22). Knobs, faders and displays are drawn from their values.
    pub fn look(&self, c: &crate::skin::Ctl, now: f64) -> Look {
        let (sec, name) = (c.section.as_str(), c.name());
        match c.kind.as_str() {
            "toggle" if c.id == "transport.record" => {
                if self.transport.recording {
                    Look::Lit
                } else {
                    Look::Push
                }
            }
            "toggle" if c.id == "tr909.flam_button" => Look::OnOff(self.flam_button),
            "toggle" | "radio" => Look::OnOff(self.toggle_on(&c.id)),
            "switch" | "hswitch" | "vswitch" => Look::Value(self.switch_position(&c.id)),
            "trigger" if c.id == "transport.play" => {
                if self.transport.playing {
                    Look::Lit
                } else {
                    Look::Push
                }
            }
            "trigger" | "wind" | "repeat" => Look::Push,
            "led" => Look::OnOff(self.led_lit(&c.id, now)),
            "grid" if sec == "ondamoler" => {
                let i: usize = name["step".len()..].parse().unwrap_or(1);
                {
                    let on = self.sampler_steps[self.sampler_lane]
                        [self.sampler_bar * 16 + (i - 1).clamp(0, 15)]
                        != 0;
                    // the running light, aligned with the 909's: the transport's
                    // sixteenth lamps its key, on the bar that is running
                    if self.playing_step_sampler == Some(i - 1) {
                        Look::Lit
                    } else {
                        Look::OnOff(on)
                    }
                }
            }
            "grid" => {
                let r = index_of(sec, "pattern").unwrap_or(0);
                if r >= 4 {
                    // a module band's pattern buttons are unlit until its sequencer lands
                    Look::OnOff(false)
                } else if let Some(n) = name.strip_prefix("pattern") {
                    let n: u8 = n.parse().unwrap_or(1);
                    Look::OnOff(self.rows[r].lit_button() == Some(n.max(1) - 1))
                } else {
                    let letter = name.strip_prefix("bank").unwrap_or("A").as_bytes()[0] - b'A';
                    Look::OnOff(self.rows[r].bank == letter)
                }
            }
            "steps" => self.step_look(c),
            // The LFO mode button: the mode's state (sync then shape, 0..=3), the
            // skin names it `lfo_mode_00..11`.
            "lfomode" => Look::Value(
                lfo_of(&c.id)
                    .filter(|(k, _)| *k < 2)
                    .map(|(k, p)| self.lfo_mode[k][p].state())
                    .unwrap_or(0),
            ),
            // A step LED: off, on, playing, or the edit step (the skin names it
            // `stepled_off/on/play/sel`).
            "stepled" => Look::Value(
                c.name()
                    .strip_prefix("stepled")
                    .and_then(|n| n.parse::<usize>().ok())
                    .filter(|&i| (1..=16).contains(&i))
                    .map(
                        |i| match self.step_led(index_of(sec, "tb303_").unwrap_or(0), i - 1) {
                            "play" => 2,
                            "sel" => 3,
                            "on" => 1,
                            _ => 0,
                        },
                    )
                    .unwrap_or(0),
            ),
            // The MIX column's activity LED: lit while the channel sounds.
            "chanled" => Look::OnOff(mix303_channel(sec).is_some_and(|r| self.channel_active(r))),
            // The C key: lit while the channel's dedicated compressor is on.
            "ccompkey" => Look::OnOff(self.toggle_on(&c.id)),
            // A MIX column's FX label: lit green while its dedicated effect is on
            // (the other labels are plain; the skin names it `mixlbl_<fx>_on/off`).
            "label" if sec.starts_with("mix303_") => {
                let plate = match name {
                    "delay_label" => Some("delay"),
                    "dist_label" => Some("dist"),
                    "pcf_label" => Some("pcf"),
                    "comp_label" => Some("comp"),
                    _ => None,
                };
                match plate {
                    Some(plate) => Look::OnOff(mix303_channel(sec).is_some_and(|r| {
                        self.toggles
                            .get(&format!("fx_tb303_{}_{plate}.on", r + 1))
                            .copied()
                            .unwrap_or(false)
                    })),
                    None => Look::Plain,
                }
            }
            // the gain-reduction LEDs: a bar from the left. A dedicated rack's
            // comp has no meter source in the protocol, so its LEDs stay dark
            // (Module 5, Passo 5, D8).
            "meter" if name.starts_with("gr") && !sec.starts_with("fx_") && sec != "s3m_comp" => {
                let i: usize = name[2..].parse::<usize>().unwrap_or(1).clamp(1, 9);
                Look::OnOff(i <= gr_lit(self.gr_byte))
            }
            "meter" if name.starts_with("gr") => Look::OnOff(false),
            // The MIX column's meter is the mixer's channel meter.
            "meter" => Look::Meter(
                mix303_target(&c.id)
                    .and_then(|t| self.meters.get(&t).copied())
                    .or_else(|| self.meters.get(&c.id).copied())
                    .unwrap_or(0),
            ),
            _ => Look::Plain,
        }
    }

    /// The part the modern skin draws for a control in its current state (`pressed`: a mouse
    /// button or a computer key holds it; `now` the time in seconds): the modern skin's naming
    /// of [`Panel::look`] (`skin::svg::SvgSkin::part_name`).
    pub fn part_name(&self, c: &crate::skin::Ctl, pressed: bool, now: f64) -> String {
        crate::skin::svg::modern().part_name(self, c, pressed, now)
    }

    /// The next time after `now` the panel's look changes by itself, not by input or the engine
    /// (task-153): the end of a 303's lit-note flash in pitch mode. None: nothing is timed.
    pub fn next_change(&self, now: f64) -> Option<f64> {
        self.synth
            .iter()
            .filter(|s| s.pitch_mode && now < s.flash_until)
            .map(|s| s.flash_until)
            .min_by(f64::total_cmp)
    }

    /// Whether the 303 LED `id` (`tb303_1.key0_led`, `tb303_2.pitch_led`, ...) is lit at `now`.
    pub fn led_lit(&self, id: &str, now: f64) -> bool {
        let (section, name) = id.split_once('.').unwrap_or((id, ""));
        let Some(k) = index_of(section, "tb303_") else {
            return false;
        };
        // a module 303's LEDs mirror nothing: the fixed machines' are theirs alone
        if k >= 2 {
            return false;
        }
        let s = &self.synth[k];
        let pattern = self.rows[k].pattern;
        let step = s.step(pattern);
        match name {
            "pitch_led" => s.pitch_mode,
            "down_led" => step.down,
            "up_led" => step.up,
            "accent_led" => step.accent,
            "slide_led" => step.slide,
            "note_led" => !step.rest,
            "rest_led" => step.rest,
            n => n
                .strip_prefix("key")
                .and_then(|n| n.strip_suffix("_led"))
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|note| s.note_lit(pattern, note, now)),
        }
    }

    fn step_look(&self, c: &crate::skin::Ctl) -> Look {
        let step = c
            .name()
            .strip_prefix("step")
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(1)
            .clamp(1, 16)
            - 1;
        if c.section == "tr808" {
            let lit = self.steps808[self.inst808][step];
            Look::OnOff(lit != (self.playing_step808 == Some(step)))
        } else if c.section == "tr909" {
            let mut v = self.steps909[self.inst909][step];
            if self.playing_step909 == Some(step) {
                v = if v == 0 { 2 } else { 0 };
            }
            // A song's step byte may be above 3. The original draws every value above 2 as the
            // flam frame (0x444F0C..0x444F18, docs/ui_spec.md section 7), and that is what the
            // engine plays: the flam pass retriggers every value above 2 (tr909.rs, 0x1002B320),
            // so 4 is an accent with a flam and 5..=255 the flam hit alone.
            Look::Value(v.min(3))
        } else if c.section.starts_with("tr808") {
            // a module 808's steps are off until its sequencer lands (the 808's steps are
            // on/off frames, so an off step is OnOff, not a value frame)
            Look::OnOff(false)
        } else {
            // a module 909's steps are 0 until its sequencer lands
            Look::Value(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::behavior::Mods;
    use crate::skin::Skin;

    fn ctl(id: &str, section: &str, kind: &str) -> crate::skin::Ctl {
        crate::skin::Ctl {
            id: id.into(),
            section: section.into(),
            kind: kind.into(),
            ..Default::default()
        }
    }

    /// A module band's controls never rewrite a fixed row's state (Module 5, Passo 1):
    /// the clamped indices would map pattern5 to the 909's row and tb303_3 to the
    /// second 303.
    #[test]
    fn module_bands_never_rewrite_a_fixed_row() {
        let mut p = Panel::new();
        let edit = p.synth[1].edit;
        p.press("tb303_3.key4", 0.0);
        assert_eq!(p.synth[1].edit, edit);
        assert!(p.events.is_empty());
        let pattern = p.rows[3].pattern;
        p.press("pattern5.pattern3", 0.0);
        assert_eq!(p.rows[3].pattern, pattern);
        assert!(p.events.is_empty());
        assert!(!p.led_lit("tb303_3.key1_led", 0.0));
        assert_eq!(
            p.look(&ctl("pattern5.pattern1", "pattern5", "grid"), 0.0),
            Look::OnOff(false)
        );
        assert_eq!(
            p.look(&ctl("tr808_2.step1", "tr808_2", "steps"), 0.0),
            Look::OnOff(false)
        );
        assert_eq!(
            p.look(&ctl("tr909_2.step1", "tr909_2", "steps"), 0.0),
            Look::Value(0)
        );
        // a module pattern bar's on switch is its own toggle, seeded on
        p.ensure_controls(&[ctl("pattern5.on", "pattern5", "toggle")]);
        assert!(p.toggle_on("pattern5.on"));
    }

    #[test]
    fn tempo_clamps_and_steps_by_one_bpm() {
        let mut t = Transport::default();
        t.tempo_step(1);
        assert_eq!(t.tempo_display(), 141);
        for _ in 0..1000 {
            t.tempo_step(-1);
        }
        assert_eq!(t.tempo, 20_000);
        for _ in 0..1000 {
            t.tempo_step(1);
        }
        assert_eq!(t.tempo, 500_000);
    }

    #[test]
    fn stop_stop_stop_reaches_bar_one() {
        let mut t = Transport {
            playing: true,
            recording: true,
            position: 5 * BAR + 100,
            loop_start: 2 * BAR,
            loop_end: 6 * BAR,
            ..Transport::default()
        };
        t.stop();
        assert!(!t.playing && !t.recording);
        assert_eq!(t.position, 5 * BAR + 100);
        t.stop();
        assert_eq!(t.position, 2 * BAR);
        t.stop();
        assert_eq!(t.position, 0);
        assert_eq!(t.bar_display(), 1);
    }

    #[test]
    fn wind_and_bar_steps() {
        let mut t = Transport {
            position: 3 * BAR + 5,
            recording: true,
            ..Transport::default()
        };
        t.bar_step(true);
        assert_eq!((t.position, t.recording), (4 * BAR, true));
        t.bar_step(false);
        assert_eq!((t.position, t.recording), (3 * BAR, false));
        t.recording = true;
        t.wind(true);
        assert_eq!((t.bar_display(), t.recording), (14, false));
        t.wind(false);
        t.wind(false);
        assert_eq!(t.position, 0);
        for _ in 0..200 {
            t.wind(true);
        }
        assert_eq!(t.position, MAX_POS);
        assert_eq!(t.bar_display(), 999);
    }

    #[test]
    fn loop_start_keeps_length_and_length_has_a_bar_minimum() {
        let mut t = Transport {
            loop_start: 2 * BAR,
            loop_end: 6 * BAR,
            ..Transport::default()
        };
        t.loop_start_step(BAR);
        assert_eq!((t.loop_start_display(), t.loop_length_display()), (4, 4));
        t.loop_length_step(-10 * BAR);
        assert_eq!(t.loop_length_display(), 1);
        t.loop_length_step(2 * BAR);
        assert_eq!(t.loop_length_display(), 3);
        t.loop_start_step(-100 * BAR);
        assert_eq!(t.loop_start, 0);
    }

    #[test]
    fn pattern_bank_and_lit_button() {
        let mut p = Panel::new();
        p.press("pattern1.bankC", 0.0);
        assert_eq!(p.rows[0].pattern, 0);
        assert_eq!(p.rows[0].lit_button(), None);
        p.press("pattern1.pattern3", 0.0);
        assert_eq!(p.rows[0].pattern, 18);
        assert_eq!(p.rows[0].lit_button(), Some(2));
        assert_eq!(
            p.events.last(),
            Some(&Event::Pattern {
                row: 0,
                pattern: 18
            })
        );
        let ctl = |id: &str| {
            crate::layout::controls()
                .into_iter()
                .find(|c| c.id == id)
                .unwrap()
        };
        assert_eq!(
            p.part_name(&ctl("pattern1.pattern3"), false, 0.0),
            "pat_btn_3_on"
        );
        assert_eq!(
            p.part_name(&ctl("pattern1.pattern1"), false, 0.0),
            "pat_btn_1_off"
        );
        assert_eq!(
            p.part_name(&ctl("pattern1.bankC"), false, 0.0),
            "bank_btn_C_on"
        );
        p.press("pattern4.pattern2", 0.0);
        assert_eq!(p.focus, 3);
    }

    #[test]
    fn steps_arrows_clamp_per_pattern() {
        let mut p = Panel::new();
        for _ in 0..40 {
            p.arrow("pattern2.steps_down");
        }
        assert_eq!(p.display("pattern2.steps"), Some(1));
        assert_eq!(p.display("pattern1.steps"), Some(16));
        for _ in 0..40 {
            p.arrow("pattern2.steps_up");
        }
        assert_eq!(p.display("pattern2.steps"), Some(16));
        for _ in 0..40 {
            p.arrow("delay.steps_up");
        }
        assert_eq!(p.display("delay.steps"), Some(32));
        for _ in 0..80 {
            p.arrow("pcf.pattern_down");
        }
        assert_eq!(p.display("pcf.pattern"), Some(0));
    }

    #[test]
    fn displays_are_disabled_in_pattern_mode() {
        let mut p = Panel::new();
        assert_eq!(p.display("transport.bar"), None);
        assert_eq!(p.display("transport.tempo"), Some(140));
        p.set_switch("transport.mode", 1);
        assert_eq!(p.display("transport.bar"), Some(1));
        assert_eq!(p.display("transport.loop_length"), Some(4));
        p.press("transport.record", 0.0);
        assert!(p.transport.recording);
        p.press("transport.mode", 0.0);
        assert!(!p.transport.song_mode && !p.transport.recording);
    }

    #[test]
    fn mixer_pcf_and_comp_are_exclusive() {
        let mut p = Panel::new();
        p.press("mixer2.pcf", 0.0);
        assert!(p.toggle_on("mixer2.pcf") && !p.toggle_on("mixer3.pcf"));
        p.press("mixer3.pcf", 0.0);
        assert!(!p.toggle_on("mixer2.pcf") && p.toggle_on("mixer3.pcf"));
        p.press("mixer3.pcf", 0.0);
        assert_eq!(p.pcf_id, 0);
        p.press("mixer1.comp", 0.0);
        assert_eq!(p.comp_id, 2);
        p.press("master.comp", 0.0);
        assert_eq!(p.comp_id, 1);
        assert!(!p.toggle_on("mixer1.comp") && p.toggle_on("master.comp"));
        // Dist is independent per channel.
        p.press("mixer1.dist", 0.0);
        p.press("mixer2.dist", 0.0);
        assert!(p.toggle_on("mixer1.dist") && p.toggle_on("mixer2.dist"));
    }

    #[test]
    fn knob_events_only_when_the_sent_value_changes() {
        let mut p = Panel::new();
        p.set_knob("tb303_1.cutoff", 500);
        p.events.clear();
        p.set_knob("tb303_1.cutoff", 501);
        assert!(p.events.is_empty());
        p.set_knob("tb303_1.cutoff", 520);
        assert_eq!(
            p.events,
            [Event::Set {
                id: "tb303_1.cutoff".into(),
                value: 66
            }]
        );
    }

    #[test]
    fn the_legend_selects_the_instrument() {
        let mut p = Panel::new();
        assert_eq!(p.inst808, 1);
        p.select_instrument(true, 7);
        assert_eq!(p.inst808, 7);
    }

    #[test]
    fn tr909_hihats_exclude_each_other() {
        let mut p = Panel::new();
        p.inst909 = 8;
        p.set_step909(3, 1);
        p.inst909 = 9;
        p.set_step909(3, 2);
        assert_eq!(p.steps909[8][3], 0);
        assert_eq!(p.steps909[9][3], 2);
        p.inst909 = 1;
        assert_eq!(p.step909_new_value(3, Mods::default()), 1);
    }

    #[test]
    fn running_light_inverts_the_playing_step() {
        let mut p = Panel::new();
        p.steps808[1][0] = true;
        p.playing_step808 = Some(0);
        let c = crate::layout::controls()
            .into_iter()
            .find(|c| c.id == "tr808.step1")
            .unwrap();
        assert_eq!(p.part_name(&c, false, 0.0), "step808_red_off");
        p.playing_step808 = Some(1);
        assert_eq!(p.part_name(&c, false, 0.0), "step808_red_on");
        let c9 = crate::layout::controls()
            .into_iter()
            .find(|c| c.id == "tr909.step5")
            .unwrap();
        p.playing_step909 = Some(4);
        assert_eq!(p.part_name(&c9, false, 0.0), "step909_2");
    }

    /// task-179: the header meters have four segments; the 11 states map so that any signal
    /// lights one and the red one lights where the master's red segments do (state 9).
    #[test]
    fn header_meters_map_the_11_states_to_4_segments() {
        let mut p = Panel::new();
        let c = crate::layout::controls()
            .into_iter()
            .find(|c| c.id == "mixer2.meter")
            .unwrap();
        // the map is the modern skin's data (the header meters' `map` in layout.tsv)
        let seg = c.params.nums("map").unwrap();
        assert_eq!(seg, [0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0]);
        assert!(seg.windows(2).all(|w| w[0] <= w[1]));
        for c in crate::layout::controls() {
            if c.family() == "meter_14x14_" {
                assert_eq!(c.params.nums("map").as_ref(), Some(&seg), "{}", c.id);
            }
        }
        // the meter bytes on the original's scale (decision task-254): one segment from 2 (state
        // 1), two from 7 (state 4), three from 30 (state 7), four from 81 (state 9)
        for (byte, want) in [
            (0, 0),
            (1, 0),
            (2, 1),
            (6, 1),
            (7, 2),
            (29, 2),
            (30, 3),
            (80, 3),
            (81, 4),
            (127, 4),
            (200, 4),
        ] {
            p.meters.insert(c.id.clone(), byte);
            assert_eq!(p.part_name(&c, false, 0.0), format!("meter_14x14_{want}"));
        }
        // the master's keep their 11 states
        let m = crate::layout::controls()
            .into_iter()
            .find(|c| c.id == "master.meter_l")
            .unwrap();
        for (byte, want) in [(29, 6), (30, 7), (126, 9), (127, 10)] {
            p.meters.insert(m.id.clone(), byte);
            assert_eq!(p.part_name(&m, false, 0.0), format!("meter_15x56_{want}"));
        }
    }

    /// Decision task-254: the main panel's meter state is the original's 11-frame master meter.
    #[test]
    fn main_panel_meter_state_follows_the_originals_scale() {
        let starts = [0, 2, 3, 5, 7, 12, 19, 30, 49, 81, 127];
        for (s, &b) in starts.iter().enumerate() {
            assert_eq!(meter_state(b), s as u8, "byte {b}");
            if b > 0 {
                assert_eq!(meter_state(b - 1), s as u8 - 1, "byte {}", b - 1);
            }
        }
        assert_eq!(meter_state(127), 10);
        assert_eq!(meter_state(255), 10);
    }

    /// task-253: the original's peak-meter table `sub_424220` and the frame its draw
    /// `sub_4249A8` shows, at every frame's first byte and the byte before it, for the master's
    /// 11 frames (12557) and the header meters' 4 (12558, 12067).
    #[test]
    fn peak_meter_frames_follow_the_originals_log_scale() {
        assert_eq!(
            [0, 1, 2, 3, 30, 81, 126, 127, 128, 255].map(peak_meter_level),
            [0, 0, 18, 28, 89, 115, 126, 127, 127, 127]
        );
        let levels: Vec<u8> = (0..=127).map(peak_meter_level).collect();
        assert!(levels.windows(2).all(|w| w[0] <= w[1]));
        for (frames, starts) in [
            (11, &[0, 2, 3, 5, 7, 12, 19, 30, 49, 81, 127][..]),
            (4, &[0, 6, 26, 127][..]),
        ] {
            for (f, &b) in starts.iter().enumerate() {
                assert_eq!(
                    peak_meter_frame(b, frames),
                    f as u16,
                    "{frames} frames, byte {b}"
                );
                if b > 0 {
                    let before = peak_meter_frame(b - 1, frames);
                    assert_eq!(before, f as u16 - 1, "{frames} frames, byte {}", b - 1);
                }
            }
            assert_eq!(peak_meter_frame(255, frames), frames - 1);
        }
        assert_eq!(peak_meter_frame(127, 1), 0);
    }

    /// task-179 (review round 2): a routing key shows pressed only while the mouse is down on
    /// it, in its lamp's state; the other toggles (the on/off lamps) have no pressed look.
    #[test]
    fn routing_keys_show_pressed_only_while_held() {
        let mut p = Panel::new();
        let ctl = |id: &str| {
            crate::layout::controls()
                .into_iter()
                .find(|c| c.id == id)
                .unwrap()
        };
        for id in ["mixer1.dist", "mixer1.pcf", "mixer1.comp", "master.comp"] {
            let c = ctl(id);
            let on = p.toggle_on(id);
            let state = if on { "on" } else { "off" };
            assert_eq!(
                p.part_name(&c, false, 0.0),
                format!("mixsw_{state}"),
                "{id}"
            );
            assert_eq!(p.part_name(&c, true, 0.0), format!("mixsw_{state}_pressed"));
            p.press(id, 0.0);
            let state = if p.toggle_on(id) { "on" } else { "off" };
            assert_eq!(
                p.part_name(&c, false, 0.0),
                format!("mixsw_{state}"),
                "{id}"
            );
        }
        let mute = ctl("mixer1.mute");
        assert!(!p.part_name(&mute, true, 0.0).ends_with("_pressed"));
        let fx = ctl("pcf.on");
        assert!(!p.part_name(&fx, true, 0.0).ends_with("_pressed"));
    }

    /// task-252: the original's byte-to-LED mapping (`sub_4044FD`, `sub_424D5D`) at each
    /// threshold (the first byte of each count and the last of the count before) and at 0, 18
    /// (unity gain) and 127.
    #[test]
    fn gain_reduction_byte_to_lit_leds() {
        let firsts = [
            (2, 1),
            (4, 2),
            (6, 3),
            (9, 4),
            (16, 5),
            (26, 6),
            (44, 7),
            (75, 8),
        ];
        for (b, n) in firsts {
            assert_eq!(gr_lit(b), n, "byte {b}");
            assert_eq!(gr_lit(b - 1), n - 1, "byte {}", b - 1);
        }
        assert_eq!(gr_lit(0), 0);
        assert_eq!(gr_lit(1), 0);
        assert_eq!(gr_lit(18), 5);
        assert_eq!(gr_lit(126), 8);
        assert_eq!(gr_lit(127), 9);
        assert_eq!(gr_lit(255), 9);
        // a bar: never fewer LEDs for a larger byte
        assert!((1..=255u8).all(|b| gr_lit(b) >= gr_lit(b - 1)));
    }

    /// task-252 (decision task-251): the main panel's gain-reduction LEDs are a bar from the
    /// left in the colors of their places (green x3, amber x3, red x3), unlit in the same
    /// colors; task-179: the 303 has a rest LED beside the note LED.
    #[test]
    fn gain_reduction_and_rest_leds() {
        let mut p = Panel::new();
        let part = |p: &Panel, id: &str| {
            let c = crate::layout::controls()
                .into_iter()
                .find(|c| c.id == id)
                .unwrap();
            p.part_name(&c, false, 0.0)
        };
        let leds = |p: &Panel| {
            (1..=9)
                .map(|i| part(p, &format!("comp.gr{i}")))
                .collect::<Vec<_>>()
        };
        let lit = ["gr_led_green", "gr_led_amber", "gr_led_red"];
        let off = ["gr_led_off_g", "gr_led_off_y", "gr_led_off_r"];
        // unity gain: LEDs 1 to 5
        p.gr_byte = 18;
        let want: Vec<&str> = (0..9)
            .map(|i| if i < 5 { lit[i / 3] } else { off[i / 3] })
            .collect();
        assert_eq!(leds(&p), want);
        // the byte at its top: all nine
        p.gr_byte = 127;
        let want: Vec<&str> = (0..9).map(|i| lit[i / 3]).collect();
        assert_eq!(leds(&p), want);
        // a byte of 0 (the master's COMP off: the engine clears the byte): none
        p.gr_byte = 0;
        let want: Vec<&str> = (0..9).map(|i| off[i / 3]).collect();
        assert_eq!(leds(&p), want);
        p.gr_byte = 75;
        assert_eq!(part(&p, "comp.gr8"), "gr_led_red");
        assert_eq!(part(&p, "comp.gr9"), "gr_led_off_r");
        let rest = p.synth[0].step(0).rest;
        // The modern skin's 303 LEDs are `led_8_*`; the rest LED lives only in the
        // classic skin (the clone's 303 has no rest LED), whose family is `led_303_*`.
        let led8 = |on: bool| if on { "led_8_on" } else { "led_8_off" };
        let led303 = |on: bool| if on { "led_303_on" } else { "led_303_off" };
        assert_eq!(part(&p, "tb303_1.note_led"), led8(!rest));
        let classic = crate::skin::svg::classic();
        let rest_led = classic
            .layout()
            .controls
            .iter()
            .find(|c| c.id == "tb303_1.rest_led")
            .unwrap();
        assert_eq!(p.part_name(rest_led, false, 0.0), led303(rest));
        p.press("tb303_1.note_pause", 0.0);
        assert_eq!(part(&p, "tb303_1.note_led"), led8(rest));
        assert_eq!(p.part_name(rest_led, false, 0.0), led303(!rest));
    }

    #[test]
    fn set_pattern_303_sends_only_the_fields_that_changed() {
        let mut p = Panel::new();
        let mut steps = p.pattern_303(0);
        steps[3].note = 5;
        steps[3].accent = true;
        steps[7].rest = false;
        p.events.clear();
        p.set_pattern_303(0, steps);
        assert_eq!(p.pattern_303(0), steps);
        assert_eq!(
            p.events,
            vec![
                Event::Step303 {
                    synth: 0,
                    pattern: 0,
                    step: 3,
                    field: 0,
                    value: 5
                },
                Event::Step303 {
                    synth: 0,
                    pattern: 0,
                    step: 3,
                    field: 2,
                    value: 1
                },
                Event::Step303 {
                    synth: 0,
                    pattern: 0,
                    step: 7,
                    field: 5,
                    value: 0
                },
            ]
        );
        // nothing changed: no events
        p.events.clear();
        p.set_pattern_303(0, steps);
        assert!(p.events.is_empty());
        // a pattern that is not selected: the same events, with its number
        let mut other = [Step303::default(); 16];
        other[0].up = true;
        p.events.clear();
        p.set_pattern_303_at(1, 5, other);
        assert_eq!(p.synth[1].patterns[5], other);
        assert_eq!(p.pattern_303(1), [Step303::default(); 16]);
        assert_eq!(
            p.events,
            vec![Event::Step303 {
                synth: 1,
                pattern: 5,
                step: 0,
                field: 3,
                value: 1
            }]
        );
    }

    #[test]
    fn synth303_step_editor() {
        let mut p = Panel::new();
        p.press("tb303_1.back", 0.0);
        assert_eq!(p.display("tb303_1.edit_step"), Some(16));
        p.press("tb303_1.step", 0.0);
        assert_eq!(p.display("tb303_1.edit_step"), Some(1));
        // Outside pitch mode a key never advances.
        p.press("tb303_1.key7", 0.0);
        assert_eq!(p.synth[0].step(0).note, 7);
        assert_eq!(p.synth[0].edit, 0);
        // Pitch mode: on resets to step 1, a key advances.
        p.synth[0].edit = 5;
        p.press("tb303_1.pitch_button", 0.0);
        assert_eq!(p.synth[0].edit, 0);
        p.press("tb303_1.key4", 1.0);
        assert_eq!((p.synth[0].patterns[0][0].note, p.synth[0].edit), (4, 1));
        // The lit note flashes in pitch mode.
        assert!(p.synth[0].flash_until > 1.0);
        // Flags flip, rest flips, Clear empties.
        p.press("tb303_1.accent", 0.0);
        p.press("tb303_1.note_pause", 0.0);
        let s = *p.synth[0].step(0);
        assert!(s.accent && !s.rest);
        p.press("tb303_1.clear", 0.0);
        assert_eq!(*p.synth[0].step(0), Step303::default());
        assert_eq!(p.synth[1].edit, 0);
    }

    #[test]
    fn every_control_has_a_part_for_its_state() {
        // No panic and a non-empty part name for all 564 controls in two states.
        let mut p = Panel::demo();
        for pressed in [false, true] {
            for c in crate::layout::controls() {
                if matches!(
                    c.kind.as_str(),
                    "knob" | "lfoknob" | "fader" | "display" | "area" | "wave"
                ) {
                    // a knob's parts are composed (its body and its pointer), not named
                    continue;
                }
                let n = p.part_name(&c, pressed, 0.0);
                assert!(crate::art::part(&n).is_some(), "{}: no part {n}", c.id);
            }
            p.rows[0].bank = 2;
        }
    }

    #[test]
    fn every_switch_value_draws_an_existing_part_by_the_engine_rule() {
        // A song may hold any byte in a switch's controller (task-156: a 303 waveform of 127).
        let mut p = Panel::new();
        let switches: Vec<_> = crate::layout::controls()
            .into_iter()
            .filter(|c| matches!(c.kind.as_str(), "switch" | "hswitch" | "vswitch"))
            .collect();
        assert_eq!(switches.len(), 12);
        for c in &switches {
            if c.id == "transport.mode" {
                // the mode switch shows a flag, not a controller value
                for on in [false, true] {
                    p.transport.song_mode = on;
                    let n = p.part_name(c, false, 0.0);
                    assert_eq!(n, format!("{}{}", c.family(), u8::from(on)));
                    assert!(crate::art::part(&n).is_some(), "no part {n}");
                }
                continue;
            }
            for v in 0..=255u8 {
                p.adopt(&c.id, v as i32);
                let n = p.part_name(c, false, 0.0);
                assert!(
                    crate::art::part(&n).is_some(),
                    "{} = {v}: no part {n}",
                    c.id
                );
                let want = if c.id == "pcf.mode" || c.id.ends_with("_pcf.mode") {
                    // a PCF plate's mode shows 1 only for the value 1 (task-156, and
                    // `behavior::switch_position`: any `*_pcf.mode`, not just the top's)
                    u8::from(v == 1)
                } else {
                    u8::from(v != 0)
                };
                assert_eq!(n, format!("{}{want}", c.family()), "{} = {v}", c.id);
                // the stored value stays what the song holds (a save writes it back)
                assert_eq!(p.switch(&c.id), v, "{}", c.id);
                assert_eq!(p.value(&c.id), Some(v), "{}", c.id);
            }
        }
    }

    #[test]
    fn every_909_step_value_draws_the_frame_of_what_plays() {
        let mut p = Panel::new();
        let steps: Vec<_> = crate::layout::controls()
            .into_iter()
            .filter(|c| c.kind == "steps" && c.section == "tr909")
            .collect();
        assert_eq!(steps.len(), 16);
        for v in 0..=255u8 {
            for playing in [None, Some(3)] {
                p.steps909[p.inst909] = [v; 16];
                p.playing_step909 = playing;
                for c in &steps {
                    let n = p.part_name(c, false, 0.0);
                    assert!(
                        crate::art::part(&n).is_some(),
                        "{} = {v}: no part {n}",
                        c.id
                    );
                    // 0 dark, 1 low, 2 accent, and the flam frame for every value above 2
                    // (the engine's flam pass; the original's draw, 0x444F0C); the playing
                    // step is inverted
                    let k: usize = c.name()["step".len()..].parse::<usize>().unwrap() - 1;
                    let frame = match (playing == Some(k), v) {
                        (true, 0) => 2,
                        (true, _) => 0,
                        (false, _) => v.min(3),
                    };
                    assert_eq!(n, format!("step909_{frame}"), "{} = {v}", c.id);
                }
            }
        }
    }

    /// The `Event::Set`s the panel emitted since the last drain (id, value).
    fn sets(p: &mut Panel) -> Vec<(String, i32)> {
        p.events
            .drain(..)
            .filter_map(|e| match e {
                Event::Set { id, value } => Some((id, value)),
                _ => None,
            })
            .collect()
    }

    /// SOLO/MUTE: soloing a channel silences the others through the `mixerN.mute`
    /// toggles the engine hears, and a mute survives a solo that silenced its
    /// channel meanwhile (only the changed enables send).
    #[test]
    fn solo_silences_the_others_and_mute_is_remembered() {
        let mut p = Panel::new();
        for c in 1..=4 {
            assert!(
                p.toggle_on(&format!("mixer{c}.mute")),
                "channel {c} starts on"
            );
        }
        // muting channel 2 turns its enable off and sends only that one
        p.press("mix303_2.activity", 0.0);
        assert!(p.mute[1]);
        assert!(!p.toggle_on("mixer2.mute"));
        assert_eq!(sets(&mut p), [("mixer2.mute".to_string(), 0)]);
        // soloing channel 1 silences 3 and 4 as well
        p.press("mix303_1.solo", 0.0);
        assert!(p.solo[0]);
        assert!(p.toggle_on("mixer1.mute"));
        assert!(!p.toggle_on("mixer3.mute"));
        assert!(!p.toggle_on("mixer4.mute"));
        assert_eq!(
            sets(&mut p),
            [
                ("mixer3.mute".to_string(), 0),
                ("mixer4.mute".to_string(), 0),
            ]
        );
        // clearing the solo brings 3 and 4 back, but the muted 2 stays muted
        p.press("mix303_1.solo", 0.0);
        assert!(!p.solo[0]);
        assert!(p.toggle_on("mixer1.mute"));
        assert!(!p.toggle_on("mixer2.mute"));
        assert!(p.toggle_on("mixer3.mute"));
        assert!(p.toggle_on("mixer4.mute"));
        assert_eq!(
            sets(&mut p),
            [
                ("mixer3.mute".to_string(), 1),
                ("mixer4.mute".to_string(), 1),
            ]
        );
    }

    /// The top strip's mute is the same remembered mute as the MIX column's
    /// activity LED, and the sampler bus's `mixer5.mute` is not a channel.
    #[test]
    fn the_top_strip_mute_is_the_same_remembered_mute() {
        let mut p = Panel::new();
        p.press("mixer2.mute", 0.0);
        assert!(p.mute[1]);
        assert!(!p.toggle_on("mixer2.mute"));
        assert_eq!(sets(&mut p), [("mixer2.mute".to_string(), 0)]);
        p.press("mix303_2.activity", 0.0);
        assert!(!p.mute[1]);
        assert!(p.toggle_on("mixer2.mute"));
        p.press("mixer5.mute", 0.0);
        assert_eq!(p.mute, [false; 4], "the sampler bus is not a channel");
        assert!(!p.shift_press("mixer5.mute"));
    }

    /// Shift+click clears a kind for every channel; a song load's lamps are the
    /// mute intent (a channel the song has off loads as muted).
    #[test]
    fn shift_press_clears_a_kind_and_lamps_loaded_reads_the_song() {
        let mut p = Panel::new();
        p.press("mix303_1.solo", 0.0);
        p.press("mix303_2.solo", 0.0);
        assert!(p.shift_press("mix303_1.solo"));
        assert_eq!(p.solo, [false; 4]);
        for c in 1..=4 {
            assert!(
                p.toggle_on(&format!("mixer{c}.mute")),
                "channel {c} back on"
            );
        }
        assert!(!p.shift_press("mix303_1.c"), "the C key is not a clear");
        assert!(
            !p.shift_press("mixer5.mute"),
            "the sampler bus is not a channel"
        );
        let _ = sets(&mut p);
        // a song with channel 3 off loads as muted, the others on
        p.toggles.insert("mixer3.mute".into(), false);
        p.lamps_loaded();
        assert_eq!(p.mute, [false, false, true, false]);
        assert!(!p.toggle_on("mixer3.mute"));
        assert!(sets(&mut p).is_empty(), "the lamps already showed it");
    }

    /// An FX label toggles its dedicated effect and lights green while it is on
    /// (like the C key); the second-instance labels do not toggle.
    #[test]
    fn an_fx_label_toggles_its_effect_and_lights() {
        let mut p = Panel::new();
        let c = crate::layout::controls()
            .into_iter()
            .find(|c| c.id == "mix303_1.pcf_label")
            .unwrap();
        assert_eq!(p.part_name(&c, false, 0.0), "mixlbl_pcf_off");
        p.press("mix303_1.pcf_label", 0.0);
        assert!(p.toggles.get("fx_tb303_1_pcf.on").copied().unwrap_or(false));
        assert_eq!(p.part_name(&c, false, 0.0), "mixlbl_pcf_on");
        p.press("mix303_1.pcf_b_label", 0.0);
        assert!(
            p.toggles.get("fx_tb303_1_pcf.on").copied().unwrap_or(false),
            "the second-instance label does not toggle"
        );
        p.press("mix303_1.pcf_label", 0.0);
        assert!(!p.toggles.get("fx_tb303_1_pcf.on").copied().unwrap_or(false));
        assert_eq!(p.part_name(&c, false, 0.0), "mixlbl_pcf_off");
    }

    /// The engine's dedicated settings round-trip through the panel's plates
    /// (the plugin's saved racks seed the MIX column on editor open).
    #[test]
    fn dedicated_settings_round_trip_through_the_panel() {
        let mut p = Panel::new();
        let mut s = orb_engine::studio::DedicatedFxSettings::default();
        s.pcf.enabled = true;
        s.pcf.mode = 1;
        s.pcf.freq = 1.0;
        s.pcf.amt = 1.0;
        s.pcf.pattern = 30;
        s.delay.steps = 7;
        s.delay.triplet = true;
        s.delay.feedback = 0.5;
        s.dist.enabled = true;
        s.dist.amount = 0.25;
        s.dist.shape = 0.75;
        s.comp.ratio = 0.5;
        s.comp.threshold = 0.75;
        p.apply_dedicated_settings("fx_tb303_2", &s);
        let back = orb_engine::studio::DedicatedFxSettings::from(&p.dedicated_fx("fx_tb303_2"));
        assert_eq!(back, s);
    }
}
