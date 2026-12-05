//! MIDI remote control (task-182): the original's **Standard Mapping**, as a layer that turns
//! timed MIDI bytes into the player's commands, whatever the bytes come from.
//!
//! The mapping, with the original's addresses and where it differs from the manual, is
//! `docs/standard_midi_mapping.md`; `docs/midi.md` is the original's MIDI input as a whole.
//!
//! # Use
//!
//! A source (a MIDI port of the standalone app, task-188; the host's events of the VST3
//! plugin) hands [`StandardMapping::feed`] its bytes with a time each, in the source's own unit
//! (the plugin: the frame of the event; a port: its timestamp). The layer gives back
//! [`Timed`] [`Action`]s carrying the same time, in input order; [`Action::command`] is the
//! player's [`Command`] of an action, and the actions without one change only the panel's view
//! (the shown bank, the focus, the selected drum instrument, the keyboard mode). When to apply
//! an action (at once, or at the 64-frame block its time falls in) is the caller's choice: the
//! original applies its MIDI input at the UI's idle time, not at an exact sample
//! (`docs/midi.md`).
//!
//! The toggles (a mute, an effect's on switch, Record) and the stop's locate depend on the song's
//! state: the layer keeps a [`State`] that the caller refreshes from the player
//! ([`StandardMapping::follow`], with a [`Snapshot`]) and that each action the layer gives updates
//! at once, so two toggles in a row work before the engine has run.
//!
//! The parser ([`Parser`]) takes any byte stream: running status, system real-time bytes in the
//! middle of a message, system exclusive (skipped), and stray data bytes (dropped).
//!
//! # What it does not do
//!
//! Only the Standard Mapping, on one channel ([`StandardMapping::channel`], default channel 1
//! as the original's preferences). Quick Mapping, ports, the MIDI LED and recording by MIDI in
//! the app are task-188's; MIDI clock is task-184's. A note on a device channel (1..5, the
//! plugin's channels plus the sampler) plays that device live instead ([`LiveNote`], D2/D3 of
//! the MIDI standalone plan): the router keeps it out of the Standard Mapping, and the caller
//! turns it into the player's [`Command`] ([`LiveNote::command`]). The notes
//! below 64 in "Program Synth from Keyboard" mode (the original's step programming by MIDI) are
//! not mapped (`docs/standard_midi_mapping.md` section 7; task-189).

use orb_engine::song::Device;

use crate::{Command, Snapshot};

/// The last bar start in ticks (bar 999), the original's locate clamp (`sub_429DBF`).
pub const MAX_POSITION: u32 = 766_464;
/// Ticks per bar.
const BAR: u32 = 768;

/// A value with the time the source gave it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timed<T> {
    pub time: u64,
    pub event: T,
}

/// A complete MIDI message (channels 0..=15).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    NoteOff {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    PolyPressure {
        channel: u8,
        note: u8,
        pressure: u8,
    },
    ControlChange {
        channel: u8,
        controller: u8,
        value: u8,
    },
    ProgramChange {
        channel: u8,
        program: u8,
    },
    ChannelPressure {
        channel: u8,
        pressure: u8,
    },
    /// The 14-bit value, 0x2000 the centre.
    PitchBend {
        channel: u8,
        value: u16,
    },
    /// A system common message (0xF1..0xF6; the status and up to two data bytes). A system
    /// exclusive message is skipped and gives nothing.
    System {
        status: u8,
        data: [u8; 2],
    },
    /// A system real-time byte (0xF8..0xFF: clock, start, continue, stop...).
    RealTime(u8),
}

/// A MIDI byte-stream parser: running status, real-time bytes anywhere, system exclusive skipped,
/// data bytes without a status dropped.
#[derive(Clone, Debug, Default)]
pub struct Parser {
    /// The running status (a channel voice status), or the system common status being read.
    status: Option<u8>,
    data: [u8; 2],
    have: usize,
    sysex: bool,
}

/// The data bytes a status takes.
fn data_len(status: u8) -> usize {
    match status & 0xF0 {
        0xC0 | 0xD0 => 1,
        0xF0 => match status {
            0xF1 | 0xF3 => 1,
            0xF2 => 2,
            _ => 0,
        },
        _ => 2,
    }
}

impl Parser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses `bytes`, all at `time`, and appends the complete messages to `out`. A message can
    /// span calls.
    pub fn feed(&mut self, time: u64, bytes: &[u8], out: &mut Vec<Timed<Message>>) {
        for &b in bytes {
            if let Some(m) = self.byte(b) {
                out.push(Timed { time, event: m });
            }
        }
    }

    /// One byte; the message it completes.
    pub fn byte(&mut self, b: u8) -> Option<Message> {
        if b >= 0xF8 {
            // real-time: does not touch the message being read
            return Some(Message::RealTime(b));
        }
        if b >= 0x80 {
            self.have = 0;
            self.sysex = b == 0xF0;
            if b == 0xF0 || b == 0xF7 {
                self.status = None;
                return None;
            }
            self.status = Some(b);
            if b >= 0xF0 {
                // system common: cancels the running status
                if data_len(b) == 0 {
                    self.status = None;
                    return Some(Message::System {
                        status: b,
                        data: [0; 2],
                    });
                }
            }
            return None;
        }
        if self.sysex {
            return None;
        }
        let status = self.status?;
        self.data[self.have] = b;
        self.have += 1;
        if self.have < data_len(status) {
            return None;
        }
        self.have = 0;
        let [d0, d1] = self.data;
        let channel = status & 0x0F;
        Some(match status & 0xF0 {
            0x80 => Message::NoteOff {
                channel,
                note: d0,
                velocity: d1,
            },
            0x90 => Message::NoteOn {
                channel,
                note: d0,
                velocity: d1,
            },
            0xA0 => Message::PolyPressure {
                channel,
                note: d0,
                pressure: d1,
            },
            0xB0 => Message::ControlChange {
                channel,
                controller: d0,
                value: d1,
            },
            0xC0 => Message::ProgramChange {
                channel,
                program: d0,
            },
            0xD0 => Message::ChannelPressure {
                channel,
                pressure: d0,
            },
            0xE0 => Message::PitchBend {
                channel,
                value: d0 as u16 | (d1 as u16) << 7,
            },
            _ => {
                // system common with data: no running status
                self.status = None;
                Message::System {
                    status,
                    data: [d0, d1],
                }
            }
        })
    }
}

/// The five devices a MIDI channel can play live (D2, `docs/midi.md` section 5.1): the
/// plugin's device channels 1..4 plus the sampler on channel 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveDevice {
    Tb303_1,
    Tb303_2,
    Tr808,
    Tr909,
    Sampler,
}

impl LiveDevice {
    /// The device of MIDI channel `ch` (0-based), if it is a device channel.
    pub fn of_channel(ch: u8) -> Option<Self> {
        Some(match ch {
            0 => Self::Tb303_1,
            1 => Self::Tb303_2,
            2 => Self::Tr808,
            3 => Self::Tr909,
            4 => Self::Sampler,
            _ => return None,
        })
    }

    /// The fixed rack's device, if this is one: the four the plugin's note mode plays
    /// ([`Command::Note`]). The sampler has none — it is a module.
    pub fn fixed_device(self) -> Option<Device> {
        Some(match self {
            Self::Tb303_1 => Device::Tb303_1,
            Self::Tb303_2 => Device::Tb303_2,
            Self::Tr808 => Device::Tr808,
            Self::Tr909 => Device::Tr909,
            Self::Sampler => return None,
        })
    }
}

/// A NoteOn/NoteOff on a device channel: the note plays the device live (D3), by the
/// note-mode conventions of `docs/midi.md` section 5. `velocity` 0 is a note-off, as
/// [`Command::Note`] reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveNote {
    pub device: LiveDevice,
    pub note: u8,
    pub velocity: u8,
    /// True NoteOn, false NoteOff (a velocity-0 NoteOn is a note-off).
    pub on: bool,
}

impl LiveNote {
    /// The player's command for the note: [`Command::Note`] for the fixed devices,
    /// [`Command::ModuleMidi`] for the sampler when its module `id` is known (`None`:
    /// the sampler has no module yet — the sampler-909 front's job — and the note is
    /// dropped).
    pub fn command(self, sampler_module: Option<u32>) -> Option<Command> {
        if let Some(device) = self.device.fixed_device() {
            return Some(Command::Note {
                device,
                note: self.note,
                velocity: if self.on { self.velocity } else { 0 },
            });
        }
        let module = sampler_module?;
        let message = if self.on {
            Message::NoteOn {
                channel: 4,
                note: self.note,
                velocity: self.velocity,
            }
        } else {
            Message::NoteOff {
                channel: 4,
                note: self.note,
                velocity: self.velocity,
            }
        };
        Some(Command::ModuleMidi {
            module,
            events: vec![crate::TimedMidi { frame: 0, message }],
        })
    }
}

/// What an incoming note becomes under the adaptive map (D5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdaptedNote {
    /// Play this note (the pitch, or the lane's General MIDI note).
    Play(u8),
    /// The 808's AC key: arm accent for the next hit, play nothing.
    Accent,
    /// Outside the learned range: play nothing.
    Drop,
}

/// A learned binding for one CC: which panel target the CC drives (D6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnedTarget {
    /// A knob: the CC value 0..127 drives the device's controller `ctrl`.
    Knob { device: Device, ctrl: u8 },
    /// A switch: a CC value 64 and up drives the controller to 1, else 0.
    Button { device: Device, ctrl: u8 },
}

impl LearnedTarget {
    /// The mapping's action for a CC value, as [`control_change`] builds it.
    pub fn action(self, value: u8) -> Action {
        let (device, ctrl, value) = match self {
            Self::Knob { device, ctrl } => (device, ctrl, value),
            Self::Button { device, ctrl } => (device, ctrl, u8::from(value >= 64)),
        };
        Action::DeviceParam {
            device,
            ctrl,
            value,
        }
    }
}

/// What MIDI Learn is armed to bind (D6): the UI arms one target, the next matching message
/// binds to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnTarget {
    /// A knob or switch: the next CC on the mapping channel binds to it.
    Param(LearnedTarget),
    /// A device's anchor: the next note-on (any channel) binds its note.
    Anchor(LiveDevice),
}

/// A binding Learn just made, for the UI's "last learned" field (D6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnedBinding {
    Cc { cc: u8, target: LearnedTarget },
    Anchor { device: LiveDevice, note: u8 },
}

/// The 808's lanes in panel order (D5), as General MIDI notes: `None` is the AC lane, which
/// arms accent instead of sounding.
const LANES_808: [Option<u8>; 12] = [
    None,
    Some(36),
    Some(38),
    Some(43),
    Some(47),
    Some(50),
    Some(37),
    Some(39),
    Some(56),
    Some(49),
    Some(46),
    Some(42),
];

/// The 909's (and the sampler's) lanes in panel order (D5), as General MIDI notes.
const LANES_909: [u8; 11] = [36, 38, 43, 47, 50, 37, 62, 42, 46, 49, 51];

/// The map MIDI Learn builds (D5/D6): one anchor note per device for the adaptive map, and
/// the CC bindings for knobs and switches. It lives in the player so the VST reuses it later;
/// the settings file persists it as `[midi.learn]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LearnedMap {
    /// The anchor note per device (index by [`LiveDevice`] order): the lowest key of the
    /// device's playing range. `None`: the device plays its notes untranslated (the
    /// note-mode defaults).
    pub anchors: [Option<u8>; 5],
    /// The CC bindings, in binding order (a later bind of the same CC wins).
    pub cc: Vec<(u8, LearnedTarget)>,
}

impl LearnedMap {
    /// Whether nothing was learned yet (for the settings file's skip).
    pub fn is_empty(&self) -> bool {
        self.anchors.iter().all(Option::is_none) && self.cc.is_empty()
    }

    /// Forget everything (the UI's Clear).
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The device's anchor, if learned.
    pub fn anchor(&self, device: LiveDevice) -> Option<u8> {
        self.anchors[device as usize]
    }

    /// Learn the device's anchor: a second key replaces the first (D5).
    pub fn set_anchor(&mut self, device: LiveDevice, note: u8) {
        self.anchors[device as usize] = Some(note);
    }

    /// The target a CC drives, if learned.
    pub fn cc_target(&self, cc: u8) -> Option<LearnedTarget> {
        self.cc
            .iter()
            .rev()
            .find(|(c, _)| *c == cc)
            .map(|(_, t)| *t)
    }

    /// Bind a CC to a target, replacing any earlier bind of the same CC.
    pub fn bind_cc(&mut self, cc: u8, target: LearnedTarget) {
        self.cc.retain(|(c, _)| *c != cc);
        self.cc.push((cc, target));
    }

    /// What an incoming note on a device channel becomes: the anchor's window, or the note
    /// itself with no anchor learned. A 303's anchor is the lowest pitch of its 24-note
    /// chromatic window; a drum machine's anchor is its lane 0, the following keys the
    /// lanes in panel order.
    pub fn adapt(&self, device: LiveDevice, note: u8) -> AdaptedNote {
        let Some(anchor) = self.anchor(device) else {
            return AdaptedNote::Play(note);
        };
        let Some(i) = note.checked_sub(anchor) else {
            return AdaptedNote::Drop;
        };
        match device {
            LiveDevice::Tb303_1 | LiveDevice::Tb303_2 => {
                if i < 24 {
                    AdaptedNote::Play(note)
                } else {
                    AdaptedNote::Drop
                }
            }
            LiveDevice::Tr808 => match LANES_808.get(i as usize) {
                Some(Some(gm)) => AdaptedNote::Play(*gm),
                Some(None) => AdaptedNote::Accent,
                None => AdaptedNote::Drop,
            },
            LiveDevice::Tr909 | LiveDevice::Sampler => match LANES_909.get(i as usize) {
                Some(gm) => AdaptedNote::Play(*gm),
                None => AdaptedNote::Drop,
            },
        }
    }
}

/// The Options menu's keyboard mode, which MIDI notes 64, 95 and 96 set
/// (`docs/standard_midi_mapping.md` section 6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyMode {
    /// "Program Synth from Keyboard" (the original's mode 10).
    Synth,
    /// "Select Patterns from Keyboard" (mode 11, the original's default).
    #[default]
    Patterns,
}

/// What a MIDI message does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A knob or switch of a 303, the 808, the 909 or an effect, a pattern section's on/off
    /// switch (controller 0) or pattern (controller 1): [`Command::DeviceParam`].
    DeviceParam {
        device: Device,
        ctrl: u8,
        value: u8,
    },
    /// [`Command::MixerGlobal`]: 0 the master level, 1 the compressor id, 2 the PCF id.
    MixerGlobal {
        id: u8,
        value: u8,
    },
    /// [`Command::MixerChannel`]: channel 0..=3's field (0 on, 1 level, 2 pan, 3 delay send,
    /// 4 dist).
    MixerChannel {
        channel: u8,
        field: u8,
        value: u8,
    },
    /// [`Command::Shuffle`].
    Shuffle(u8),
    Play,
    Stop,
    Record(bool),
    Locate(u32),
    /// A pattern section shows bank 0..=3 (A..D); no command.
    Bank {
        row: u8,
        bank: u8,
    },
    /// The focus moves to row 0..=3 (303-1, 303-2, 808, 909); no command (the original also
    /// tells the DLL, song msg 35 `{22, row + 1}`, which the engine of orb has no use for yet).
    Focus(u8),
    /// The 808 or the 909 selects instrument 0..=11 for its step buttons; no command.
    Instrument {
        device: Device,
        index: u8,
    },
    /// The keyboard mode changes; no command.
    KeyMode(KeyMode),
}

impl Action {
    /// The player's command, `None` for a view-only action.
    pub fn command(&self) -> Option<Command> {
        Some(match *self {
            Action::DeviceParam {
                device,
                ctrl,
                value,
            } => Command::DeviceParam {
                device,
                ctrl,
                value,
            },
            Action::MixerGlobal { id, value } => Command::MixerGlobal { id, value },
            Action::MixerChannel {
                channel,
                field,
                value,
            } => Command::MixerChannel {
                channel,
                field,
                value,
            },
            Action::Shuffle(v) => Command::Shuffle(v),
            Action::Play => Command::Play,
            Action::Stop => Command::Stop,
            Action::Record(on) => Command::Record(on),
            Action::Locate(t) => Command::Locate(t),
            Action::Bank { .. }
            | Action::Focus(_)
            | Action::Instrument { .. }
            | Action::KeyMode(_) => {
                return None;
            }
        })
    }
}

/// The song's state the toggles read: the values the original's views hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub playing: bool,
    pub recording: bool,
    pub song_mode: bool,
    /// Ticks.
    pub position: u32,
    pub loop_start: u32,
    /// 0 off, 1 the master, 2..=5 channel 0..=3.
    pub comp_id: u8,
    /// 0 off, 1..=4 channel 0..=3.
    pub pcf_id: u8,
    pub channel_on: [bool; 4],
    pub channel_dist: [bool; 4],
    /// The on switches of the delay, the distortion, the PCF and the compressor.
    pub effect_on: [bool; 4],
    /// The pattern sections' on switches (303-1, 303-2, 808, 909).
    pub row_on: [bool; 4],
    /// The pattern each section has selected (0..=31).
    pub pattern: [u8; 4],
}

impl Default for State {
    /// A new song's: everything off, the channels on.
    fn default() -> Self {
        State {
            playing: false,
            recording: false,
            song_mode: false,
            position: 0,
            loop_start: 0,
            comp_id: 0,
            pcf_id: 0,
            channel_on: [true; 4],
            channel_dist: [false; 4],
            effect_on: [false; 4],
            row_on: [true; 4],
            pattern: [0; 4],
        }
    }
}

/// The pattern sections' devices, by row.
pub const ROWS: [Device; 4] = [
    Device::Tb303_1,
    Device::Tb303_2,
    Device::Tr808,
    Device::Tr909,
];
/// The effects, in [`State::effect_on`] order.
const EFFECTS: [Device; 4] = [
    Device::Delay,
    Device::Distortion,
    Device::Pcf,
    Device::Compressor,
];

impl State {
    /// The state a player snapshot shows (the live blocks and the mixer).
    pub fn from_snapshot(s: &Snapshot) -> State {
        let live = |d: Device, i: usize| s.live[d as usize].as_slice().get(i).copied();
        let mut st = State {
            playing: s.playing,
            recording: s.recording,
            song_mode: s.song_mode,
            position: s.tick.max(0) as u32,
            loop_start: s.loop_start,
            comp_id: s.mixer.comp_id,
            pcf_id: s.mixer.pcf_id,
            ..State::default()
        };
        for (c, ch) in s.mixer.channels.iter().enumerate() {
            st.channel_on[c] = ch.enabled != 0;
            st.channel_dist[c] = ch.dist != 0;
        }
        for (k, d) in EFFECTS.into_iter().enumerate() {
            st.effect_on[k] = live(d, 0).is_some_and(|v| v != 0);
        }
        // controllers 0 and 1 are not permuted on the 909 (`tr909::internal_index`)
        for (r, d) in ROWS.into_iter().enumerate() {
            st.row_on[r] = live(d, 0).is_none_or(|v| v != 0);
            st.pattern[r] = live(d, 1).unwrap_or(0).min(31);
        }
        st
    }
}

/// The Standard Mapping (`docs/standard_midi_mapping.md`).
#[derive(Clone, Debug, Default)]
pub struct StandardMapping {
    /// The channel it listens to, 0..=15 (MIDI channel 1..16); the others are ignored, as the
    /// original's input callback drops them (`sub_408FD4`).
    pub channel: u8,
    /// The keyboard mode: notes 12..=63 select patterns in [`KeyMode::Patterns`] only.
    pub mode: KeyMode,
    /// The state the toggles read; [`StandardMapping::follow`] refreshes it.
    pub state: State,
    /// The bank each pattern section shows.
    bank: [u8; 4],
    parser: Parser,
    messages: Vec<Timed<Message>>,
}

impl StandardMapping {
    pub fn new() -> Self {
        Self::default()
    }

    /// The bank row `r` shows: the one a bank note chose, or the selected pattern's.
    pub fn bank(&self, r: usize) -> u8 {
        self.bank[r]
    }

    /// Takes the song's state from a player snapshot. A section whose pattern changed shows that
    /// pattern's bank, as the panel does.
    pub fn follow(&mut self, s: &Snapshot) {
        self.set_state(State::from_snapshot(s));
    }

    /// [`StandardMapping::follow`] with a state the caller made.
    pub fn set_state(&mut self, st: State) {
        for r in 0..4 {
            if st.pattern[r] != self.state.pattern[r] {
                self.bank[r] = st.pattern[r] / 8;
            }
        }
        self.state = st;
    }

    /// Parses `bytes` (at `time`) and appends what they do to `out`.
    pub fn feed(&mut self, time: u64, bytes: &[u8], out: &mut Vec<Timed<Action>>) {
        let mut messages = std::mem::take(&mut self.messages);
        messages.clear();
        self.parser.feed(time, bytes, &mut messages);
        for m in &messages {
            self.message(m.time, &m.event, out);
        }
        self.messages = messages;
    }

    /// What one message does, appended to `out`.
    pub fn message(&mut self, time: u64, m: &Message, out: &mut Vec<Timed<Action>>) {
        let mut push = |a: Action| out.push(Timed { time, event: a });
        match *m {
            Message::ControlChange {
                channel,
                controller,
                value,
            } if channel == self.channel => {
                if let Some(a) = control_change(controller, value) {
                    push(a);
                }
            }
            // A note-on of velocity 0 is a note-off (the MIDI convention). The original takes
            // it as a note-on (orb differs: docs/standard_midi_mapping.md section 8, OB-24).
            Message::NoteOn {
                channel,
                note,
                velocity,
            } if channel == self.channel && velocity > 0 => self.note_on(note, &mut push),
            _ => {}
        }
    }

    /// A note-on (`sub_42EAAF`). No mapped function acts on a note-off.
    fn note_on(&mut self, note: u8, push: &mut impl FnMut(Action)) {
        let st = &mut self.state;
        match note {
            64 => {
                self.mode = match self.mode {
                    KeyMode::Synth => KeyMode::Patterns,
                    KeyMode::Patterns => KeyMode::Synth,
                };
                push(Action::KeyMode(self.mode));
            }
            95 => {
                self.mode = KeyMode::Synth;
                push(Action::KeyMode(self.mode));
            }
            96 => {
                self.mode = KeyMode::Patterns;
                push(Action::KeyMode(self.mode));
            }
            // Program Synth from Keyboard: the step programming, not mapped
            0..64 if self.mode == KeyMode::Synth => {}
            12..=63 => {
                let r = ((note - 12) / 13) as usize;
                let k = (note - 12) % 13;
                let device = ROWS[r];
                match k {
                    0 => {
                        st.row_on[r] = !st.row_on[r];
                        push(Action::DeviceParam {
                            device,
                            ctrl: 0,
                            value: st.row_on[r] as u8,
                        });
                    }
                    1..=4 => {
                        self.bank[r] = k - 1;
                        push(Action::Bank {
                            row: r as u8,
                            bank: k - 1,
                        });
                    }
                    _ => {
                        let p = (k - 5) + 8 * self.bank[r];
                        st.pattern[r] = p;
                        push(Action::DeviceParam {
                            device,
                            ctrl: 1,
                            value: p,
                        });
                    }
                }
            }
            65..=68 => push(Action::Focus(note - 65)),
            69 => {
                st.playing = true;
                push(Action::Play);
            }
            70 => {
                // `sub_429FE6`
                if st.recording {
                    st.recording = false;
                    push(Action::Record(false));
                }
                if st.playing {
                    st.playing = false;
                    push(Action::Stop);
                } else {
                    st.position = if st.loop_start >= st.position {
                        0
                    } else {
                        st.loop_start
                    };
                    push(Action::Locate(st.position));
                }
            }
            71 if st.song_mode => {
                st.recording = !st.recording;
                push(Action::Record(st.recording));
            }
            72 | 73 if st.song_mode => {
                // `sub_429DF2(-+7680)`: ten bars from the start of the current bar
                let start = BAR * (st.position / BAR);
                st.position = if note == 72 {
                    start.saturating_sub(10 * BAR)
                } else {
                    (start + 10 * BAR).min(MAX_POSITION)
                };
                push(Action::Locate(st.position));
            }
            74..=77 => {
                // PCF, delay, distortion, compressor
                let k = [2, 0, 1, 3][(note - 74) as usize];
                st.effect_on[k] = !st.effect_on[k];
                push(Action::DeviceParam {
                    device: EFFECTS[k],
                    ctrl: 0,
                    value: st.effect_on[k] as u8,
                });
            }
            78..=93 => {
                // `sub_413256`: per channel mix (on), dist, PCF, compressor
                let c = (note - 78) / 4;
                match (note - 78) % 4 {
                    0 => {
                        let on = &mut st.channel_on[c as usize];
                        *on = !*on;
                        push(Action::MixerChannel {
                            channel: c,
                            field: 0,
                            value: *on as u8,
                        });
                    }
                    1 => {
                        let dist = &mut st.channel_dist[c as usize];
                        *dist = !*dist;
                        push(Action::MixerChannel {
                            channel: c,
                            field: 4,
                            value: *dist as u8,
                        });
                    }
                    2 => {
                        st.pcf_id = if st.pcf_id == c + 1 { 0 } else { c + 1 };
                        push(Action::MixerGlobal {
                            id: 2,
                            value: st.pcf_id,
                        });
                    }
                    _ => {
                        st.comp_id = if st.comp_id == c + 2 { 0 } else { c + 2 };
                        push(Action::MixerGlobal {
                            id: 1,
                            value: st.comp_id,
                        });
                    }
                }
            }
            94 => {
                st.comp_id = if st.comp_id == 1 { 0 } else { 1 };
                push(Action::MixerGlobal {
                    id: 1,
                    value: st.comp_id,
                });
            }
            _ => {}
        }
    }
}

/// The 808's controllers that are two-position switches (the shared-slot selectors).
const TR808_SWITCHES: [u8; 5] = [11, 14, 17, 19, 21];

/// What a control change does (`sub_42EAAF` from 0x42EE8B and the handlers it calls).
pub fn control_change(cc: u8, v: u8) -> Option<Action> {
    let param = |device: Device, ctrl: u8, value: u8| {
        Some(Action::DeviceParam {
            device,
            ctrl,
            value,
        })
    };
    let switch = |v: u8| (v >= 64) as u8;
    match cc {
        // `sub_4137E2`
        7 => Some(Action::MixerGlobal { id: 0, value: v }),
        11..=22 => Some(Action::MixerChannel {
            channel: (cc - 11) / 3,
            field: 1 + (cc - 11) % 3,
            value: v,
        }),
        // `sub_4405B5`: the waveform is a switch, then tune .. accent
        23..=36 => {
            let device = if cc < 30 {
                Device::Tb303_1
            } else {
                Device::Tb303_2
            };
            match (cc - 23) % 7 {
                0 => param(device, 8, switch(v)),
                k => param(device, 1 + k, v),
            }
        }
        // `sub_443C92`
        37..=63 => {
            let ctrl = cc - 35;
            let value = if TR808_SWITCHES.contains(&ctrl) {
                switch(v)
            } else {
                v
            };
            param(Device::Tr808, ctrl, value)
        }
        64 => Some(Action::Instrument {
            device: Device::Tr808,
            index: instrument(v),
        }),
        // `sub_447D9D`: the hi-hat, RS and CP levels are controllers 22, 20, 21
        65..=92 => {
            let ctrl = match cc {
                83 => 22,
                84 => 20,
                85 => 21,
                _ => cc - 63,
            };
            param(Device::Tr909, ctrl, v)
        }
        93 => Some(Action::Instrument {
            device: Device::Tr909,
            index: instrument(v),
        }),
        // `sub_41BE94`
        94 => param(Device::Pcf, 4, v.min(54)),
        95 => param(Device::Pcf, 6, switch(v)),
        96..=98 => param(Device::Pcf, cc - 95, v),
        99 => param(Device::Pcf, 5, v),
        // `sub_40827C`: steps 1..=32
        100 => param(Device::Delay, 1, (32 * v as u32 / 128 + 1) as u8),
        101 => param(Device::Delay, 2, switch(v)),
        102 => param(Device::Delay, 4, v),
        103 => param(Device::Delay, 3, v),
        // `sub_408C98`
        104 => param(Device::Distortion, 2, v),
        105 => param(Device::Distortion, 1, v),
        // `sub_404798`
        106 | 107 => param(Device::Compressor, cc - 105, v),
        // `sub_429CF7`
        108 => Some(Action::Shuffle(v)),
        _ => None,
    }
}

/// The instrument 0..=11 of an instrument-selection value (`12 * v / 128`).
fn instrument(v: u8) -> u8 {
    (12 * v as u32 / 128) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The actions of `bytes` fed at time 0 to a new mapping.
    fn run(m: &mut StandardMapping, bytes: &[u8]) -> Vec<Action> {
        let mut out = vec![];
        m.feed(0, bytes, &mut out);
        out.into_iter().map(|t| t.event).collect()
    }

    fn one(bytes: &[u8]) -> Vec<Action> {
        run(&mut StandardMapping::new(), bytes)
    }

    fn dp(device: Device, ctrl: u8, value: u8) -> Action {
        Action::DeviceParam {
            device,
            ctrl,
            value,
        }
    }

    #[test]
    fn parser_running_status_realtime_and_sysex() {
        let mut p = Parser::new();
        let mut out = vec![];
        // CC, running status, a clock inside a message, a sysex with data, a stray data byte
        p.feed(
            5,
            &[
                0xB0, 7, 100, 11, 0xF8, 20, 0xF0, 1, 2, 3, 0xF7, 9, 0x91, 60, 0,
            ],
            &mut out,
        );
        let ev: Vec<_> = out.iter().map(|t| t.event).collect();
        assert_eq!(
            ev,
            [
                Message::ControlChange {
                    channel: 0,
                    controller: 7,
                    value: 100
                },
                Message::RealTime(0xF8),
                Message::ControlChange {
                    channel: 0,
                    controller: 11,
                    value: 20
                },
                Message::NoteOn {
                    channel: 1,
                    note: 60,
                    velocity: 0
                },
            ]
        );
        assert!(out.iter().all(|t| t.time == 5));
    }

    #[test]
    fn parser_message_split_across_calls_and_status_interrupts() {
        let mut p = Parser::new();
        let mut out = vec![];
        p.feed(1, &[0xB2, 25], &mut out);
        assert!(out.is_empty());
        p.feed(2, &[90], &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].time, 2);
        // a new status abandons the half message; a system common message ends running status
        out.clear();
        p.feed(3, &[0x90, 60, 0xC3, 5, 0xF6, 1, 2, 0xE0, 0, 64], &mut out);
        let ev: Vec<_> = out.iter().map(|t| t.event).collect();
        assert_eq!(
            ev,
            [
                Message::ProgramChange {
                    channel: 3,
                    program: 5
                },
                Message::System {
                    status: 0xF6,
                    data: [0, 0]
                },
                Message::PitchBend {
                    channel: 0,
                    value: 0x2000
                },
            ]
        );
    }

    #[test]
    fn times_are_kept_per_feed() {
        let mut m = StandardMapping::new();
        let mut out = vec![];
        m.feed(10, &[0xB0, 25, 1], &mut out);
        m.feed(70, &[25, 2], &mut out);
        assert_eq!(out[0].time, 10);
        assert_eq!(out[1].time, 70);
        assert_eq!(out[1].event, dp(Device::Tb303_1, 3, 2));
    }

    #[test]
    fn mixer_controls() {
        assert_eq!(
            one(&[0xB0, 7, 99]),
            [Action::MixerGlobal { id: 0, value: 99 }]
        );
        let all: Vec<_> = (11..=22).flat_map(|cc| one(&[0xB0, cc, cc])).collect();
        let want: Vec<_> = (0..4)
            .flat_map(|c| {
                (1..=3).map(move |f| Action::MixerChannel {
                    channel: c,
                    field: f,
                    value: 11 + 3 * c + f - 1,
                })
            })
            .collect();
        assert_eq!(all, want);
        for cc in [8, 9, 10] {
            assert!(one(&[0xB0, cc, 5]).is_empty());
        }
    }

    #[test]
    fn synth_controls_and_the_waveform_switch() {
        assert_eq!(one(&[0xB0, 23, 63]), [dp(Device::Tb303_1, 8, 0)]);
        assert_eq!(one(&[0xB0, 23, 64]), [dp(Device::Tb303_1, 8, 1)]);
        assert_eq!(one(&[0xB0, 30, 127]), [dp(Device::Tb303_2, 8, 1)]);
        for (k, ctrl) in (2..=7).enumerate() {
            let k = k as u8;
            assert_eq!(one(&[0xB0, 24 + k, 77]), [dp(Device::Tb303_1, ctrl, 77)]);
            assert_eq!(one(&[0xB0, 31 + k, 78]), [dp(Device::Tb303_2, ctrl, 78)]);
        }
    }

    #[test]
    fn drum_controls_switches_and_instrument_selection() {
        for cc in 37..=63u8 {
            let ctrl = cc - 35;
            let want = if TR808_SWITCHES.contains(&ctrl) {
                1
            } else {
                70
            };
            assert_eq!(one(&[0xB0, cc, 70]), [dp(Device::Tr808, ctrl, want)]);
        }
        assert_eq!(one(&[0xB0, 46, 63]), [dp(Device::Tr808, 11, 0)]);
        let tr909: Vec<u8> = (65..=92u8)
            .map(|cc| match one(&[0xB0, cc, 1])[0] {
                Action::DeviceParam { ctrl, .. } => ctrl,
                _ => unreachable!(),
            })
            .collect();
        let mut want: Vec<u8> = (2..=19).collect();
        want.extend([22, 20, 21]);
        want.extend(23..=29);
        assert_eq!(tr909, want);
        for (cc, device) in [(64, Device::Tr808), (93, Device::Tr909)] {
            for (v, index) in [(0, 0), (10, 0), (11, 1), (64, 6), (127, 11)] {
                assert_eq!(one(&[0xB0, cc, v]), [Action::Instrument { device, index }]);
            }
        }
    }

    #[test]
    fn effect_controls_and_their_scaling() {
        assert_eq!(one(&[0xB0, 94, 54]), [dp(Device::Pcf, 4, 54)]);
        assert_eq!(one(&[0xB0, 94, 127]), [dp(Device::Pcf, 4, 54)]);
        assert_eq!(one(&[0xB0, 95, 64]), [dp(Device::Pcf, 6, 1)]);
        assert_eq!(one(&[0xB0, 96, 3]), [dp(Device::Pcf, 1, 3)]);
        assert_eq!(one(&[0xB0, 97, 4]), [dp(Device::Pcf, 2, 4)]);
        assert_eq!(one(&[0xB0, 98, 5]), [dp(Device::Pcf, 3, 5)]);
        assert_eq!(one(&[0xB0, 99, 6]), [dp(Device::Pcf, 5, 6)]);
        for (v, steps) in [(0, 1), (3, 1), (4, 2), (64, 17), (127, 32)] {
            assert_eq!(one(&[0xB0, 100, v]), [dp(Device::Delay, 1, steps)]);
        }
        assert_eq!(one(&[0xB0, 101, 63]), [dp(Device::Delay, 2, 0)]);
        assert_eq!(one(&[0xB0, 102, 7]), [dp(Device::Delay, 4, 7)]);
        assert_eq!(one(&[0xB0, 103, 8]), [dp(Device::Delay, 3, 8)]);
        assert_eq!(one(&[0xB0, 104, 9]), [dp(Device::Distortion, 2, 9)]);
        assert_eq!(one(&[0xB0, 105, 10]), [dp(Device::Distortion, 1, 10)]);
        assert_eq!(one(&[0xB0, 106, 11]), [dp(Device::Compressor, 1, 11)]);
        assert_eq!(one(&[0xB0, 107, 12]), [dp(Device::Compressor, 2, 12)]);
        assert_eq!(one(&[0xB0, 108, 13]), [Action::Shuffle(13)]);
    }

    #[test]
    fn unmapped_controllers_and_messages_do_nothing() {
        let mut bytes = vec![];
        for cc in (0..7).chain(8..=10).chain(109..=127) {
            bytes.extend([0xB0, cc, 64]);
        }
        // pitch bend, aftertouch, program change, real-time, sysex, unmapped notes
        bytes.extend([
            0xE0, 0, 64, 0xD0, 9, 0xA0, 60, 9, 0xC0, 3, 0xFA, 0xF0, 0x7E, 0xF7,
        ]);
        bytes.extend([0x90, 0, 100, 0x90, 11, 100, 0x90, 97, 100, 0x90, 127, 100]);
        assert!(one(&bytes).is_empty());
    }

    /// The original plays no device from notes (`docs/midi.md` section 4, task-183): a note is a
    /// panel function on the remote channel and nothing on the others, in both keyboard modes.
    #[test]
    fn no_note_sounds_a_device() {
        for mode in [KeyMode::Patterns, KeyMode::Synth] {
            let mut m = StandardMapping::new();
            m.mode = mode;
            // every note on and off on the other channels, and every note-off on the remote one
            let mut bytes = vec![];
            for ch in 1..16u8 {
                for n in 0..128u8 {
                    bytes.extend([0x90 | ch, n, 100, 0x80 | ch, n, 0]);
                }
            }
            for n in 0..128u8 {
                bytes.extend([0x80, n, 64, 0x90, n, 0]);
            }
            assert!(run(&mut m, &bytes).is_empty(), "{mode:?}");
            // a note-on on the remote channel: one panel function at most, never a voice;
            // the only device controllers a note moves are a section's on switch and pattern
            for n in 0..128u8 {
                let mut m = StandardMapping::new();
                m.mode = mode;
                let acts = run(&mut m, &[0x90, n, 127]);
                assert!(acts.len() <= 1, "note {n}: {acts:?}");
                for a in acts {
                    if let Action::DeviceParam { ctrl, .. } = a {
                        assert!(ctrl <= 1, "note {n}: {a:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn other_channels_are_ignored() {
        let mut m = StandardMapping::new();
        assert!(run(&mut m, &[0xB1, 25, 9, 0x9F, 69, 100]).is_empty());
        m.channel = 15;
        assert_eq!(run(&mut m, &[0xBF, 25, 9]), [dp(Device::Tb303_1, 3, 9)]);
        assert!(run(&mut m, &[0xB0, 25, 9]).is_empty());
    }

    #[test]
    fn pattern_selection_by_bank_and_pattern_notes() {
        let mut m = StandardMapping::new();
        // 303-1: pattern 3 of bank A, then bank C (note 15), pattern 8 (note 24) = 23
        assert_eq!(
            run(&mut m, &[0x90, 19, 100, 0x80, 19, 0]),
            [dp(Device::Tb303_1, 1, 2)]
        );
        assert_eq!(
            run(&mut m, &[0x90, 15, 100, 0x90, 24, 100]),
            [Action::Bank { row: 0, bank: 2 }, dp(Device::Tb303_1, 1, 23)]
        );
        // the 909: bank D (55), pattern 1 (56); 808 bank B (40), pattern 5 (47)
        assert_eq!(
            run(
                &mut m,
                &[0x90, 55, 1, 0x90, 56, 1, 0x90, 40, 1, 0x90, 47, 1]
            ),
            [
                Action::Bank { row: 3, bank: 3 },
                dp(Device::Tr909, 1, 24),
                Action::Bank { row: 2, bank: 1 },
                dp(Device::Tr808, 1, 12),
            ]
        );
        // on/off toggles on the note-on only (303-2: note 25)
        assert_eq!(
            run(&mut m, &[0x90, 25, 1, 0x80, 25, 0, 0x90, 25, 1]),
            [dp(Device::Tb303_2, 0, 0), dp(Device::Tb303_2, 0, 1)]
        );
        // a song's pattern change shows its bank
        let mut st = m.state.clone();
        st.pattern[1] = 17;
        m.set_state(st);
        assert_eq!(m.bank(1), 2);
        // pattern 2 (note 31) of the shown bank C
        assert_eq!(run(&mut m, &[0x90, 31, 1]), [dp(Device::Tb303_2, 1, 17)]);
    }

    #[test]
    fn keyboard_mode_notes_gate_pattern_selection() {
        let mut m = StandardMapping::new();
        assert_eq!(
            run(&mut m, &[0x90, 95, 1]),
            [Action::KeyMode(KeyMode::Synth)]
        );
        // Program Synth mode: notes below 64 are the step programming, not mapped
        assert!(run(&mut m, &[0x90, 19, 1, 0x90, 12, 1]).is_empty());
        // the other notes work in both modes
        assert_eq!(run(&mut m, &[0x90, 66, 1]), [Action::Focus(1)]);
        assert_eq!(
            run(&mut m, &[0x90, 64, 1, 0x80, 64, 0]),
            [Action::KeyMode(KeyMode::Patterns)]
        );
        assert_eq!(
            run(&mut m, &[0x90, 64, 1]),
            [Action::KeyMode(KeyMode::Synth)]
        );
        assert_eq!(
            run(&mut m, &[0x90, 96, 1]),
            [Action::KeyMode(KeyMode::Patterns)]
        );
        assert_eq!(run(&mut m, &[0x90, 19, 1]), [dp(Device::Tb303_1, 1, 2)]);
    }

    #[test]
    fn velocity_zero_note_on_is_a_note_off() {
        let mut m = StandardMapping::new();
        // a keyboard sending note-on 0 for its release toggles once per press
        assert_eq!(
            run(&mut m, &[0x90, 78, 100, 78, 0]),
            [Action::MixerChannel {
                channel: 0,
                field: 0,
                value: 0
            }]
        );
    }

    #[test]
    fn transport_notes() {
        let mut m = StandardMapping::new();
        assert_eq!(run(&mut m, &[0x90, 69, 1]), [Action::Play]);
        assert_eq!(run(&mut m, &[0x90, 70, 1]), [Action::Stop]);
        // stopped: locate to 0 (the loop start is at or after the position)
        assert_eq!(run(&mut m, &[0x90, 70, 1]), [Action::Locate(0)]);
        // record and ten-bar steps need song mode
        assert!(run(&mut m, &[0x90, 71, 1, 0x90, 72, 1, 0x90, 73, 1]).is_empty());
        let mut st = m.state.clone();
        st.song_mode = true;
        st.position = 5 * BAR + 100;
        st.loop_start = 2 * BAR;
        m.set_state(st);
        assert_eq!(
            run(&mut m, &[0x90, 73, 1, 0x90, 72, 1, 0x90, 72, 1]),
            [
                Action::Locate(15 * BAR),
                Action::Locate(5 * BAR),
                Action::Locate(0)
            ]
        );
        m.state.position = MAX_POSITION - 3 * BAR;
        assert_eq!(run(&mut m, &[0x90, 73, 1]), [Action::Locate(MAX_POSITION)]);
        m.state.position = 6 * BAR;
        m.state.playing = true;
        assert_eq!(
            run(&mut m, &[0x90, 71, 1, 0x90, 70, 1, 0x90, 70, 1]),
            [
                Action::Record(true),
                Action::Record(false),
                Action::Stop,
                Action::Locate(2 * BAR)
            ]
        );
    }

    #[test]
    fn effect_and_mixer_switch_notes_toggle() {
        let mut m = StandardMapping::new();
        assert_eq!(
            run(
                &mut m,
                &[
                    0x90, 74, 1, 0x90, 75, 1, 0x90, 76, 1, 0x90, 77, 1, 0x90, 74, 1
                ]
            ),
            [
                dp(Device::Pcf, 0, 1),
                dp(Device::Delay, 0, 1),
                dp(Device::Distortion, 0, 1),
                dp(Device::Compressor, 0, 1),
                dp(Device::Pcf, 0, 0),
            ]
        );
        let mixer: Vec<_> = (78..=94).flat_map(|n| run(&mut m, &[0x90, n, 1])).collect();
        let mut want = vec![];
        for c in 0..4u8 {
            want.push(Action::MixerChannel {
                channel: c,
                field: 0,
                value: 0,
            });
            want.push(Action::MixerChannel {
                channel: c,
                field: 4,
                value: 1,
            });
            want.push(Action::MixerGlobal {
                id: 2,
                value: c + 1,
            });
            want.push(Action::MixerGlobal {
                id: 1,
                value: c + 2,
            });
        }
        want.push(Action::MixerGlobal { id: 1, value: 1 });
        assert_eq!(mixer, want);
        // the PCF and compressor notes are radio buttons that also switch off
        assert_eq!(
            run(&mut m, &[0x90, 92, 1, 0x90, 94, 1]),
            [
                Action::MixerGlobal { id: 2, value: 0 },
                Action::MixerGlobal { id: 1, value: 0 }
            ]
        );
    }

    #[test]
    fn state_from_a_snapshot() {
        let mut s = Snapshot {
            tick: 1536,
            song_mode: true,
            ..Default::default()
        };
        s.mixer.pcf_id = 3;
        s.mixer.channels[2].enabled = 0;
        s.mixer.channels[1].dist = 1;
        s.live[Device::Delay as usize].set(&[1, 3, 0, 0, 0, 0]);
        s.live[Device::Tr909 as usize].set(&[0, 20, 0]);
        let mut m = StandardMapping::new();
        m.follow(&s);
        let st = &m.state;
        assert!(st.song_mode && st.effect_on[0] && !st.effect_on[1]);
        assert_eq!((st.position, st.pcf_id), (1536, 3));
        assert_eq!(st.channel_on, [true, true, false, true]);
        assert_eq!(st.channel_dist, [false, true, false, false]);
        assert_eq!(st.row_on, [true, true, true, false]);
        assert_eq!(st.pattern[3], 20);
        assert_eq!(m.bank(3), 2);
        // toggles read it
        assert_eq!(
            run(&mut m, &[0x90, 75, 1, 0x90, 51, 1]),
            [dp(Device::Delay, 0, 0), dp(Device::Tr909, 0, 1)]
        );
    }

    #[test]
    fn every_action_with_a_command_has_one() {
        for a in [
            dp(Device::Pcf, 1, 2),
            Action::MixerGlobal { id: 0, value: 1 },
            Action::MixerChannel {
                channel: 0,
                field: 1,
                value: 1,
            },
            Action::Shuffle(1),
            Action::Play,
            Action::Stop,
            Action::Record(true),
            Action::Locate(0),
        ] {
            assert!(a.command().is_some(), "{a:?}");
        }
        for a in [
            Action::Bank { row: 0, bank: 1 },
            Action::Focus(0),
            Action::Instrument {
                device: Device::Tr808,
                index: 0,
            },
            Action::KeyMode(KeyMode::Synth),
        ] {
            assert!(a.command().is_none(), "{a:?}");
        }
    }
}

// =========================================================================
// MIDI Clock sync (task-184): a slave that follows an external MIDI Clock.
// =========================================================================

/// The engine's resolution: 192 ticks per quarter note (`seq::TICKS_PER_BEAT`).
pub const TICKS_PER_BEAT: u32 = 192;
/// MIDI Clock pulses per quarter note.
pub const PULSES_PER_BEAT: u32 = 24;
/// Ticks per MIDI Clock pulse: `192 / 24 = 8`.
pub const TICKS_PER_PULSE: u32 = TICKS_PER_BEAT / PULSES_PER_BEAT;
/// A MIDI beat (the unit of the Song Position Pointer) is a 1/16 note: `192 / 4 = 48` ticks.
pub const TICKS_PER_MIDI_BEAT: u32 = TICKS_PER_BEAT / 4;
/// The largest bar start in ticks (the locate clamp, [`MAX_POSITION`]).
const MAX_TICK: u32 = MAX_POSITION;

/// Re-chase with [`Command::Locate`] when the engine's tick drifts this far from the clock's.
/// Mirrors `orb_plugin::core::sync`, which chases at a drift of one tick; we allow a few so a
/// 60 Hz UI-time dispatch (the original applied MIDI at idle) does not fight the engine.
const CHASE_TICKS: f64 = 4.0;
/// How many pulse intervals the tempo is smoothed over (one beat's worth of pulses).
const SMOOTH: usize = 24;
/// The slave stops this long after the last clock activity (D8): 500 ms.
const SLAVE_TIMEOUT_US: u64 = 500_000;
/// A tempo floor of 34 BPM (the delay's `length` guard, `delay.rs`): below it the engine faults.
const MIN_TEMPO: u32 = 34_000;
/// A tempo ceiling of 300 BPM (well past anything musical).
const MAX_TEMPO: u32 = 300_000;

/// MIDI Clock sync slave (task-184): turns MIDI real-time messages into the player's transport
/// and tempo [`Command`]s, the way `orb_plugin::core` follows the host's transport.
///
/// The caller feeds it the parsed MIDI messages (the [`Parser`] output) with their timestamps in
/// **microseconds** via [`ClockSync::message`], and before each engine block — or each UI idle
/// tick, as the original applied its MIDI input at the window's idle time (`docs/midi.md` §1) —
/// calls [`ClockSync::tick`] with the current [`Snapshot`] to emit the [`Command`]s that keep the
/// engine locked to the clock:
///
/// - a smoothed [`Command::Tempo`] (BPM*1000) derived from the intervals between 0xF8 pulses;
/// - a [`Command::Position`] at each pulse, chased with [`Command::Locate`] when the engine drifts,
///   so the position does not accumulate error (the original re-anchors on Start and on the Song
///   Position Pointer);
/// - the transport [`Command`]s of Start (0xFA), Continue (0xFB), Stop (0xFC) and Song Position
///   Pointer (0xF2).
///
/// While [`ClockSync::following`] is true the panel's tempo knob should be locked and the Sync
/// LED lit, as in the original (`sub_4094D4` ignores the manual tempo while synced).
///
/// `time` may be any monotonic unit, but the tempo is BPM*1000 only when it is microseconds
/// (the unit midir's input callback reports). Only differences matter.
pub struct ClockSync {
    /// A Start or Continue was seen and not yet stopped: we are following the clock.
    following: bool,
    /// The timestamp of the previous 0xF8 pulse, to measure the interval.
    last_pulse: Option<u64>,
    /// The timestamp of the last clock activity (a Start, Continue or pulse): the slave
    /// stops [`SLAVE_TIMEOUT_US`] after it (D8).
    last_activity: Option<u64>,
    /// The last `SMOOTH` pulse intervals, in `time` units, for a running mean.
    intervals: std::collections::VecDeque<u64>,
    /// The smoothed tempo, BPM*1000.
    tempo: u32,
    /// The tempo last sent to the engine (to skip a resend).
    sent_tempo: Option<u32>,
    /// The tick the current run's pulse 0 maps to: 0 after Start, `value*48` after a Song
    /// Position Pointer.
    anchor_tick: u32,
    /// 0xF8 pulses counted since the anchor.
    pulses: u64,
    /// The clock's tick at the last pulse (cached; the engine free-runs between pulses).
    clock_tick: f64,
    /// A new pulse arrived: the next [`ClockSync::tick`] sends [`Command::Position`].
    pos_dirty: bool,
    /// Transport [`Command`]s queued by Start/Stop/Continue/SPP, drained by [`ClockSync::tick`].
    pending: Vec<Command>,
}

impl Default for ClockSync {
    fn default() -> Self {
        Self {
            following: false,
            last_pulse: None,
            last_activity: None,
            intervals: std::collections::VecDeque::with_capacity(SMOOTH),
            tempo: 120_000,
            sent_tempo: None,
            anchor_tick: 0,
            pulses: 0,
            clock_tick: 0.0,
            pos_dirty: false,
            pending: Vec::new(),
        }
    }
}

impl ClockSync {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a Start or Continue was seen and not yet stopped.
    pub fn following(&self) -> bool {
        self.following
    }

    /// The smoothed tempo, BPM*1000.
    pub fn tempo(&self) -> u32 {
        self.tempo
    }

    /// Forget everything (the user turned sync off): no Commands are emitted afterwards until a
    /// new Start/Continue.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// One parsed MIDI message at `time` (microseconds). Real-time and Song Position Pointer
    /// messages drive the clock; everything else is ignored (channel-voice messages go to the
    /// [`StandardMapping`] by the caller).
    pub fn message(&mut self, time: u64, m: &Message) {
        match *m {
            Message::RealTime(0xF8) => self.pulse(time),
            Message::RealTime(0xFA) => self.start(time),
            Message::RealTime(0xFB) => self.continue_(time),
            Message::RealTime(0xFC) => self.stop(),
            Message::System { status: 0xF2, data } => self.song_position(data),
            _ => {}
        }
    }

    /// 0xF8 Clock: measure the interval, smooth the tempo, count the pulse.
    fn pulse(&mut self, time: u64) {
        if let Some(prev) = self.last_pulse {
            let dt = time.saturating_sub(prev);
            if dt > 0 {
                if self.intervals.len() >= SMOOTH {
                    self.intervals.pop_front();
                }
                self.intervals.push_back(dt);
                // BPM*1000 = 60e6 / (24 * dt) = 2_500_000_000 / dt (dt in microseconds).
                let mean = self.intervals.iter().sum::<u64>() / self.intervals.len() as u64;
                if let Some(q) = 2_500_000_000u64.checked_div(mean) {
                    self.tempo = (q as u32).clamp(MIN_TEMPO, MAX_TEMPO);
                }
            }
        }
        self.last_pulse = Some(time);
        self.last_activity = Some(time);
        if self.following {
            self.pulses = self.pulses.saturating_add(1);
            self.clock_tick = self.anchor_tick as f64 + self.pulses as f64 * TICKS_PER_PULSE as f64;
            self.pos_dirty = true;
        }
    }

    /// 0xFA Start: anchor at 0, relocate and play.
    fn start(&mut self, time: u64) {
        self.following = true;
        self.anchor_tick = 0;
        self.pulses = 0;
        self.clock_tick = 0.0;
        self.pos_dirty = true;
        self.last_pulse = None;
        self.last_activity = Some(time);
        self.intervals.clear();
        self.sent_tempo = None;
        self.pending.clear();
        self.pending.push(Command::Stop);
        self.pending.push(Command::Locate(0));
        self.pending.push(Command::Play);
    }

    /// 0xFB Continue: resume from where the engine is, without relocating.
    fn continue_(&mut self, time: u64) {
        self.following = true;
        // the gap since Stop makes the next interval meaningless: start a fresh one
        self.last_pulse = None;
        self.last_activity = Some(time);
        self.pending.push(Command::Play);
    }

    /// 0xFC Stop: stop following; the engine stops without relocating to the bar (the
    /// no-sync behaviour the original's `transport+0x160` gives).
    fn stop(&mut self) {
        self.following = false;
        self.pending.push(Command::Stop);
    }

    /// 0xF2 Song Position Pointer: `data` is `[lsb, msb]`; the value is `msb<<7 | lsb`, in MIDI
    /// beats (1/16 notes). Locate to `value * 48` ticks and re-anchor there.
    fn song_position(&mut self, data: [u8; 2]) {
        let value = ((data[1] as u32) << 7) | data[0] as u32;
        let tick = value.saturating_mul(TICKS_PER_MIDI_BEAT).min(MAX_TICK);
        self.anchor_tick = tick;
        self.pulses = 0;
        self.clock_tick = tick as f64;
        self.pos_dirty = true;
        self.pending.push(Command::Locate(tick));
    }

    /// Before each engine block (or UI idle tick): emit the pending transport Commands, then the
    /// tempo and position that keep the engine locked to the clock. `snap` is the player's
    /// current [`Snapshot`] (for the chase). `now` is the same monotonic microsecond clock the
    /// messages carry: the slave stops [`SLAVE_TIMEOUT_US`] after the last clock activity (D8).
    pub fn tick(&mut self, now: u64, snap: &Snapshot, out: &mut Vec<Command>) {
        out.append(&mut self.pending);
        if !self.following {
            return;
        }
        if let Some(last) = self.last_activity
            && now.saturating_sub(last) >= SLAVE_TIMEOUT_US
        {
            self.following = false;
            self.last_activity = None;
            out.push(Command::Stop);
            return;
        }
        if self.sent_tempo != Some(self.tempo) {
            out.push(Command::Tempo(self.tempo));
            self.sent_tempo = Some(self.tempo);
        }
        if self.pos_dirty {
            out.push(Command::Position(self.clock_tick));
            self.pos_dirty = false;
        }
        // chase: if the engine's own tick drifted from the clock's, relocate it back
        let engine = snap.tick.max(0) as f64;
        if (engine - self.clock_tick).abs() >= CHASE_TICKS {
            out.push(Command::Locate(self.clock_tick.round() as u32));
        }
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;

    /// Parse `bytes` at `time` into messages and feed the clock with each.
    fn feed(clock: &mut ClockSync, parser: &mut Parser, time: u64, bytes: &[u8]) {
        let mut msgs = Vec::new();
        parser.feed(time, bytes, &mut msgs);
        for m in &msgs {
            clock.message(m.time, &m.event);
        }
    }

    #[test]
    fn ignores_clock_until_start() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        // 24 pulses at 120 BPM (each 20_833 us apart) before any Start: nothing follows.
        for i in 0..24 {
            feed(&mut c, &mut p, i * 20_833, &[0xF8]);
        }
        let mut out = Vec::new();
        c.tick(0, &Snapshot::default(), &mut out);
        assert!(!c.following());
        assert!(out.is_empty(), "expected no commands before Start");
    }

    #[test]
    fn start_then_pulses_follow_at_120_bpm() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        feed(&mut c, &mut p, 0, &[0xF8, 0xFA]); // a stray pulse then Start
        // 120 BPM: 60_000_000 us per beat / 24 = 2_500_000 us per beat, /24 pulses = 20_833 us each
        for i in 1..=24 {
            feed(&mut c, &mut p, i * 20_833, &[0xF8]);
        }
        assert!(c.following());
        // 120 BPM -> 120_000 (2_500_000_000 / 20_833 = 120_001, the integer rounding)
        assert!((120_000..=121_000).contains(&c.tempo()), "{}", c.tempo());
        let mut out = Vec::new();
        c.tick(0, &Snapshot::default(), &mut out);
        // Start queued Stop, Locate(0), Play; tick emits them then Tempo + Position
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Stop)));
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Locate(0))));
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Play)));
        assert!(
            out.iter()
                .any(|cmd| matches!(cmd, Command::Tempo(t) if *t == c.tempo()))
        );
        // 24 pulses after the anchor at 0 -> tick 24*8 = 192
        assert!(
            out.iter()
                .any(|cmd| matches!(cmd, Command::Position(p) if (p - 192.0).abs() < 0.5))
        );
    }

    #[test]
    fn stop_then_continue_resumes() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        feed(&mut c, &mut p, 0, &[0xFA]);
        for i in 1..=12 {
            feed(&mut c, &mut p, i * 20_833, &[0xF8]);
        }
        let mut out = Vec::new();
        c.tick(0, &Snapshot::default(), &mut out);
        out.clear();
        feed(&mut c, &mut p, 99_999_999, &[0xFC]); // Stop
        c.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Stop)));
        assert!(!c.following());
        out.clear();
        feed(&mut c, &mut p, 100_000_000, &[0xFB]); // Continue
        c.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Play)));
        assert!(c.following());
        // no Locate on Continue
        assert!(!out.iter().any(|cmd| matches!(cmd, Command::Locate(0))));
    }

    #[test]
    fn slave_stops_500_ms_after_the_last_pulse() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        feed(&mut c, &mut p, 0, &[0xFA]);
        for i in 1..=24 {
            feed(&mut c, &mut p, i * 20_833, &[0xF8]);
        }
        let last = 24 * 20_833;
        let mut out = Vec::new();
        c.tick(last, &Snapshot::default(), &mut out); // drains the Start's pending
        assert!(c.following());
        out.clear();
        // 499_999 us after the last pulse: still following, no Stop
        c.tick(last + 499_999, &Snapshot::default(), &mut out);
        assert!(c.following());
        assert!(!out.iter().any(|cmd| matches!(cmd, Command::Stop)));
        // 500_000 us after the last pulse: the slave stops, once
        c.tick(last + 500_000, &Snapshot::default(), &mut out);
        assert!(!c.following());
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Stop)));
        out.clear();
        c.tick(last + 1_000_000, &Snapshot::default(), &mut out);
        assert!(out.is_empty());
        // a Continue re-arms the clock, and the timeout runs from it
        feed(&mut c, &mut p, last + 2_000_000, &[0xFB]);
        c.tick(last + 2_000_000, &Snapshot::default(), &mut out);
        assert!(c.following());
        out.clear();
        c.tick(last + 2_000_000 + 500_000, &Snapshot::default(), &mut out);
        assert!(!c.following());
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Stop)));
    }

    #[test]
    fn song_position_pointer_locates() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        feed(&mut c, &mut p, 0, &[0xFA]);
        // SPP value 4 -> 4 * 48 = 192 ticks (one beat)
        feed(&mut c, &mut p, 1, &[0xF2, 4, 0]);
        let mut out = Vec::new();
        c.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Locate(192))));
    }

    #[test]
    fn chase_relocates_when_engine_drifts() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        feed(&mut c, &mut p, 0, &[0xFA]);
        for i in 1..=24 {
            feed(&mut c, &mut p, i * 20_833, &[0xF8]);
        }
        // the engine is way ahead of the clock's 192
        let snap = Snapshot {
            tick: 1000,
            ..Snapshot::default()
        };
        let mut out = Vec::new();
        c.tick(0, &snap, &mut out);
        // a Locate back to the clock's tick (192) is emitted
        assert!(out.iter().any(|cmd| matches!(cmd, Command::Locate(192))));
    }

    #[test]
    fn tempo_tracks_a_changing_clock() {
        let mut c = ClockSync::new();
        let mut p = Parser::default();
        feed(&mut c, &mut p, 0, &[0xFA]);
        // 90 BPM: 60_000_000 / 90 / 24 = 27_777 us per pulse
        for i in 1..=48 {
            feed(&mut c, &mut p, i * 27_777, &[0xF8]);
        }
        assert!(
            (89_000..=91_000).contains(&c.tempo()),
            "90 BPM zone, got {}",
            c.tempo()
        );
    }
}

// =========================================================================
// MidiRouter: feeds the clock and the Standard Mapping from one byte stream
// =========================================================================

/// The standalone app's MIDI dispatcher (task-188, task-184): owns the [`Parser`], the
/// [`ClockSync`] slave and the [`StandardMapping`], so the UI thread only feeds it received
/// packets and reads the [`Snapshot`] back.
///
/// [`MidiRouter::feed`] parses each packet's bytes once and routes them: real-time messages and
/// the Song Position Pointer go to [`ClockSync`]; a note on a device channel (1..5) becomes a
/// [`LiveNote`] — it plays the device live and never reaches the Standard Mapping; other
/// channel-voice messages (notes, control changes) go to [`StandardMapping`] when remote control
/// is on. [`MidiRouter::tick`] then emits the [`Command`]s the engine needs — the clock's
/// transport, tempo and position, and the mapping's knob/switch/mixer commands — and leaves the
/// mapping's *view* [`Action`]s (bank, focus, instrument, keyboard mode) in
/// [`MidiRouter::take_actions`] for the panel and the live notes in
/// [`MidiRouter::take_live_notes`] for the caller to turn into commands.
///
/// When sync is on, the clock owns the transport, so the mapping's transport actions (Play, Stop,
/// Record, Locate, sent by the Standard Mapping's transport notes 69–73) are dropped — mirroring
/// the plugin, where the host owns the transport and the remote mapping's transport actions are
/// skipped (`orb_plugin::core`). When sync is off, those notes work as in the original.
pub struct MidiRouter {
    parser: Parser,
    /// The MIDI Clock slave. [`MidiRouter::tick`] calls it only while `sync` is on.
    pub clock: ClockSync,
    /// The Standard Mapping. [`MidiRouter::tick`] calls it only while `remote` is on.
    pub mapping: StandardMapping,
    messages: Vec<Timed<Message>>,
    actions: Vec<Timed<Action>>,
    /// The learned bindings' actions (a learned CC, or the CC that bound one): the
    /// router emits them even with remote off — they are the user's own bindings,
    /// not the Standard Mapping's.
    learned_actions: Vec<Timed<Action>>,
    /// The live notes [`MidiRouter::feed`] kept, drained by [`MidiRouter::take_live_notes`].
    live: Vec<Timed<LiveNote>>,
    /// The learned map (D5/D6): the adaptive anchors and the CC bindings.
    learned: LearnedMap,
    /// What Learn is armed to bind, if the UI armed it.
    learn_armed: Option<LearnTarget>,
    /// The binding Learn just made, for the UI's "last learned" field.
    last_learned: Option<LearnedBinding>,
    /// Whether the map changed since the caller last asked (a Learn bind or a Clear):
    /// the caller persists it then.
    learned_changed: bool,
    /// The 808's AC key armed accent for the next hit, per device.
    accent_armed: [bool; 5],
    /// Whether the engine follows a MIDI Clock (the clock owns the transport).
    sync: bool,
    /// Whether the Standard Mapping is on (channel-voice messages move the panel).
    remote: bool,
}

impl Default for MidiRouter {
    fn default() -> Self {
        Self {
            parser: Parser::default(),
            clock: ClockSync::new(),
            mapping: StandardMapping::new(),
            messages: Vec::new(),
            actions: Vec::new(),
            learned_actions: Vec::new(),
            live: Vec::new(),
            learned: LearnedMap::default(),
            learn_armed: None,
            last_learned: None,
            learned_changed: false,
            accent_armed: [false; 5],
            sync: false,
            remote: false,
        }
    }
}

impl MidiRouter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Configure from the user's settings: whether the engine follows a MIDI Clock, whether the
    /// Standard Mapping is on, and which channel (0..=15) it listens to.
    pub fn configure(&mut self, sync: bool, remote: bool, channel: u8) {
        let was = self.sync;
        self.sync = sync;
        self.remote = remote;
        self.mapping.channel = channel.min(15);
        if !sync {
            self.clock.reset();
        } else if !was {
            // a fresh enable: forget a half-followed clock
            self.clock.reset();
        }
    }

    /// Whether the engine is following a MIDI Clock.
    pub fn syncing(&self) -> bool {
        self.sync
    }

    /// Whether the Standard Mapping is on (channel-voice messages move the panel).
    pub fn remote(&self) -> bool {
        self.remote
    }

    /// The learned map (the adaptive anchors and the CC bindings).
    pub fn learned(&self) -> &LearnedMap {
        &self.learned
    }

    /// Replace the learned map (the settings' `[midi.learn]`, at configure).
    pub fn set_learned(&mut self, map: LearnedMap) {
        self.learned = map;
    }

    /// Whether the map changed since the caller last asked (a Learn bind or a Clear):
    /// the caller persists it then. Asking clears the flag.
    pub fn take_learned_changed(&mut self) -> bool {
        std::mem::replace(&mut self.learned_changed, false)
    }

    /// Arm Learn for a target (`None`: disarm).
    pub fn arm_learn(&mut self, target: Option<LearnTarget>) {
        self.learn_armed = target;
    }

    /// What Learn is armed to bind, if the UI armed it.
    pub fn learn_armed(&self) -> Option<LearnTarget> {
        self.learn_armed
    }

    /// The binding Learn just made, for the UI's "last learned" field.
    pub fn last_learned(&self) -> Option<LearnedBinding> {
        self.last_learned
    }

    /// Forget the whole learned map (the UI's Clear).
    pub fn clear_learned(&mut self) {
        self.learned.clear();
        self.last_learned = None;
        self.accent_armed = [false; 5];
        self.learned_changed = true;
    }

    /// Feed one received packet: `time` in microseconds, `bytes` the raw MIDI. Routes real-time
    /// and SPP to the clock (always, so a Start begins a run even before the first knob move), a
    /// note on a device channel to the live notes (always, so a keyboard plays without setup —
    /// the mapping's channel is outside 1..5), and other channel-voice to the mapping when
    /// remote is on. The [`Parser`] keeps running status across calls, as MIDI requires.
    pub fn feed(&mut self, time: u64, bytes: &[u8]) {
        self.messages.clear();
        self.parser.feed(time, bytes, &mut self.messages);
        // by index: the loop mutates the router (Learn, the live notes) while it reads
        for i in 0..self.messages.len() {
            let m = self.messages[i];
            self.clock.message(m.time, &m.event);
            if self.learn_feed(m.time, &m.event) {
                continue;
            }
            // a learned CC wins over the Standard Mapping, even with remote off: it is the
            // user's own binding
            if let Message::ControlChange {
                channel,
                controller,
                value,
            } = m.event
                && channel == self.mapping.channel
                && let Some(target) = self.learned.cc_target(controller)
            {
                self.learned_actions.push(Timed {
                    time: m.time,
                    event: target.action(value),
                });
                continue;
            }
            // a note on a device channel plays the device live, through the adaptive map
            let live = match m.event {
                Message::NoteOn {
                    channel,
                    note,
                    velocity,
                } => LiveDevice::of_channel(channel)
                    .map(|device| (device, note, velocity, velocity > 0)),
                Message::NoteOff {
                    channel,
                    note,
                    velocity,
                } => LiveDevice::of_channel(channel).map(|device| (device, note, velocity, false)),
                _ => None,
            };
            if let Some((device, note, velocity, on)) = live {
                let i = device as usize;
                match self.learned.adapt(device, note) {
                    AdaptedNote::Play(gm) => {
                        // the 808's AC key armed accent: this hit plays accented, then disarms
                        let velocity = if on && self.accent_armed[i] {
                            self.accent_armed[i] = false;
                            velocity.max(orb_engine::tb303::ACCENT_VELOCITY)
                        } else {
                            velocity
                        };
                        self.live.push(Timed {
                            time: m.time,
                            event: LiveNote {
                                device,
                                note: gm,
                                velocity,
                                on,
                            },
                        });
                    }
                    AdaptedNote::Accent => {
                        self.accent_armed[i] = on;
                    }
                    AdaptedNote::Drop => {}
                }
                continue;
            }
            if self.remote {
                self.mapping.message(m.time, &m.event, &mut self.actions);
            }
        }
    }

    /// What Learn does with one message (D6): with a knob/switch target armed, the next CC
    /// on the mapping channel binds to it (and drives it at once); with an anchor target
    /// armed, the next note-on binds its note as the anchor (and does not play). True when
    /// the message was consumed by Learn.
    fn learn_feed(&mut self, time: u64, m: &Message) -> bool {
        let Some(target) = self.learn_armed else {
            return false;
        };
        match (target, *m) {
            (
                LearnTarget::Param(learned),
                Message::ControlChange {
                    channel,
                    controller,
                    value,
                },
            ) if channel == self.mapping.channel => {
                self.learned.bind_cc(controller, learned);
                self.learned_actions.push(Timed {
                    time,
                    event: learned.action(value),
                });
                self.last_learned = Some(LearnedBinding::Cc {
                    cc: controller,
                    target: learned,
                });
                self.learn_armed = None;
                self.learned_changed = true;
                true
            }
            (LearnTarget::Anchor(device), Message::NoteOn { note, velocity, .. })
                if velocity > 0 =>
            {
                self.learned.set_anchor(device, note);
                self.last_learned = Some(LearnedBinding::Anchor { device, note });
                self.learn_armed = None;
                self.learned_changed = true;
                true
            }
            _ => false,
        }
    }

    /// Before each engine block (or UI idle tick): emit the clock's and the mapping's [`Command`]s
    /// into `out`. `snap` is the player's current [`Snapshot`] (the clock chases against it).
    /// `now` is the monotonic microsecond clock the messages carry (the clock's 500 ms stop).
    /// The learned bindings' actions go out even with remote off.
    pub fn tick(&mut self, now: u64, snap: &Snapshot, out: &mut Vec<Command>) {
        if self.sync {
            self.clock.tick(now, snap, out);
        }
        for a in self.learned_actions.drain(..) {
            if let Some(c) = a.event.command() {
                out.push(c);
            }
        }
        if self.remote {
            let mut kept = Vec::new();
            for a in self.actions.drain(..) {
                // while synced, the clock owns the transport: drop the mapping's transport actions
                if self.sync
                    && matches!(
                        a.event,
                        Action::Play | Action::Stop | Action::Record(_) | Action::Locate(_)
                    )
                {
                    continue;
                }
                match a.event.command() {
                    Some(c) => out.push(c),
                    // a view Action (Bank, Focus, Instrument, KeyMode): keep for the panel
                    None => kept.push(a),
                }
            }
            self.actions = kept;
        }
    }

    /// The view [`Action`]s the mapping produced (Bank, Focus, Instrument, KeyMode) that the panel
    /// applies itself — none carries a [`Command`]. Cleared by the caller after it applies them.
    pub fn take_actions(&mut self) -> Vec<Timed<Action>> {
        std::mem::take(&mut self.actions)
    }

    /// The live notes [`MidiRouter::feed`] kept, in input order. Cleared by the caller after it
    /// turns them into commands ([`LiveNote::command`]).
    pub fn take_live_notes(&mut self) -> Vec<Timed<LiveNote>> {
        std::mem::take(&mut self.live)
    }
}

// =========================================================================
// ClockMaster: the master side of MIDI Clock sync (the analysis's section 9)
// =========================================================================

/// The tempo a 120 BPM song reports, in BPM*1000.
#[cfg(test)]
const TEMPO_120: u32 = 120_000;

/// Microseconds per MIDI Clock pulse at `tempo` (BPM*1000): `60_000_000_000 / (tempo * 24)` =
/// `2_500_000_000 / tempo` (the reciprocal of [`ClockSync`]'s tempo derivation).
fn pulse_interval_us(tempo: u32) -> u64 {
    if tempo == 0 {
        return u64::MAX;
    }
    2_500_000_000 / tempo as u64
}

/// The master side of MIDI Clock sync: schedules 0xF8 pulses (24 per quarter note) at the
/// engine's own tempo, and Start (0xFA) / Continue (0xFB) / Stop (0xFC) on transport changes, so
/// other Reborn 338 instances (or any MIDI Clock slave) follow this one.
///
/// Pure: [`ClockMaster::tick`] takes the caller's monotonic `now` (microseconds), the engine's
/// tempo (BPM*1000) and whether it plays, and returns the raw MIDI bytes to send over the output
/// port. The caller sends them and discards them; nothing is kept across calls but the schedule.
#[derive(Default)]
pub struct ClockMaster {
    /// The microsecond of the next 0xF8 pulse, in the caller's clock.
    next_pulse: u64,
    /// Whether a Start or Continue has been sent (a pause-then-resume sends Continue, not Start).
    started: bool,
    /// The tempo last seen, to recompute the interval when it changes.
    last_tempo: Option<u32>,
    /// The play state last seen, to catch transitions.
    last_playing: Option<bool>,
}

impl ClockMaster {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forget the schedule (the user turned master mode off).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `now` is the caller's monotonic microsecond clock; `tempo` is BPM*1000; `playing` is the
    /// engine's play state. Returns the MIDI bytes to send: 0xFA on the first play, 0xFB on a
    /// resume after a stop, 0xFC on a stop, and the 0xF8 pulses that fell due since the last call
    /// (clamped to a sane maximum so a long pause does not dump thousands of pulses at once).
    pub fn tick(&mut self, now: u64, tempo: u32, playing: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let interval = pulse_interval_us(tempo);
        // a tempo change re-anchors the next pulse to now, so the new rate applies at once
        if self.last_tempo != Some(tempo) || self.next_pulse == 0 {
            self.next_pulse = now;
        }
        match (playing, self.last_playing) {
            (true, Some(true)) => {} // still playing: emit pulses below
            (true, _) => {
                // a play start (or resume)
                out.push(if self.started { 0xFB } else { 0xFA }); // Continue or Start
                self.started = true;
                self.next_pulse = now;
            }
            (false, Some(true)) => {
                // a stop
                out.push(0xFC);
            }
            (false, _) => {} // still stopped
        }
        if playing {
            // emit every pulse that fell due, capped at 96 (one bar) so a stall does not flood
            let mut n = 0;
            while self.next_pulse <= now && n < 96 {
                out.push(0xF8);
                self.next_pulse = self.next_pulse.saturating_add(interval);
                n += 1;
            }
            // if we hit the cap, jump the schedule forward to avoid a backlog
            if n == 96 && self.next_pulse <= now {
                self.next_pulse = now.saturating_add(interval);
            }
        }
        self.last_tempo = Some(tempo);
        self.last_playing = Some(playing);
        out
    }
}

#[cfg(test)]
mod router_tests {
    use super::*;

    fn router(sync: bool, remote: bool) -> MidiRouter {
        let mut r = MidiRouter::new();
        r.configure(sync, remote, 0);
        r
    }

    #[test]
    fn remote_off_drops_channel_voice() {
        let mut r = router(false, false);
        // CC 7 value 64 (master level) on channel 1
        r.feed(0, &[0xB0, 7, 64]);
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(out.is_empty(), "remote off -> no commands");
    }

    #[test]
    fn remote_on_master_level_cc_becomes_mixer_command() {
        let mut r = router(false, true);
        r.feed(0, &[0xB0, 7, 100]);
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(
            out.iter()
                .any(|c| matches!(c, Command::MixerGlobal { id: 0, value: 100 }))
        );
    }

    #[test]
    fn sync_on_drops_mapping_transport_actions() {
        let mut r = router(true, true);
        // note 69 (Play) on the mapping's channel 16, then a Start from the clock
        r.configure(true, true, 15);
        r.feed(0, &[0x9F, 69, 100, 0xFA]);
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        // the clock's Play is there, the mapping's Play (note 69) is not (no double Play)
        let plays = out.iter().filter(|c| matches!(c, Command::Play)).count();
        assert_eq!(plays, 1, "exactly one Play (the clock's)");
    }

    #[test]
    fn sync_off_keeps_mapping_transport_actions() {
        let mut r = router(false, true);
        // the mapping's channel is outside 1..5 (D2): note 69 (Play) on channel 16
        r.configure(false, true, 15);
        r.feed(0, &[0x9F, 69, 100]);
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|c| matches!(c, Command::Play)));
    }

    #[test]
    fn view_actions_are_kept_for_the_panel() {
        let mut r = router(false, true);
        // the mapping's channel is outside 1..5 (D2): note 65 on channel 16 -> Focus(0)
        r.configure(false, true, 15);
        r.feed(0, &[0x9F, 65, 100]);
        r.tick(0, &Snapshot::default(), &mut Vec::new());
        let acts = r.take_actions();
        assert!(acts.iter().any(|a| matches!(a.event, Action::Focus(0))));
        assert!(acts.iter().all(|a| a.event.command().is_none()));
    }

    /// A device-channel note is a live note, never a mapping action: note 69 on channel 1
    /// would be Play in the mapping, but here it plays 303-1.
    #[test]
    fn device_channel_note_is_a_live_note_not_a_mapping_action() {
        let mut r = router(false, true);
        r.feed(0, &[0x90, 69, 100]);
        let live = r.take_live_notes();
        assert_eq!(
            live.iter().map(|t| t.event).collect::<Vec<_>>(),
            [LiveNote {
                device: LiveDevice::Tb303_1,
                note: 69,
                velocity: 100,
                on: true,
            }]
        );
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(!out.iter().any(|c| matches!(c, Command::Play)));
        assert!(r.take_actions().is_empty());
    }

    #[test]
    fn channels_map_to_the_five_devices() {
        let mut r = router(false, false);
        r.feed(0, &[0x91, 60, 90, 0x92, 36, 80, 0x93, 38, 70, 0x94, 40, 60]);
        let live: Vec<_> = r.take_live_notes().into_iter().map(|t| t.event).collect();
        assert_eq!(
            live.iter().map(|n| n.device).collect::<Vec<_>>(),
            [
                LiveDevice::Tb303_2,
                LiveDevice::Tr808,
                LiveDevice::Tr909,
                LiveDevice::Sampler,
            ]
        );
        assert_eq!(live[1].note, 36);
    }

    #[test]
    fn velocity_zero_note_on_and_note_off_are_note_offs() {
        let mut r = router(false, false);
        r.feed(0, &[0x90, 60, 0, 0x80, 61, 64]);
        let live: Vec<_> = r.take_live_notes().into_iter().map(|t| t.event).collect();
        assert_eq!(
            live,
            [
                LiveNote {
                    device: LiveDevice::Tb303_1,
                    note: 60,
                    velocity: 0,
                    on: false,
                },
                LiveNote {
                    device: LiveDevice::Tb303_1,
                    note: 61,
                    velocity: 64,
                    on: false,
                },
            ]
        );
    }

    #[test]
    fn device_notes_play_with_remote_off() {
        let mut r = router(false, false);
        r.feed(0, &[0x90, 60, 100]);
        assert_eq!(r.take_live_notes().len(), 1);
    }

    #[test]
    fn mapping_channel_note_still_maps() {
        let mut r = router(false, true);
        r.configure(false, true, 15);
        // note 69 (Play) on channel 16: the mapping's, not a live note
        r.feed(0, &[0x9F, 69, 100]);
        assert!(r.take_live_notes().is_empty());
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|c| matches!(c, Command::Play)));
    }

    #[test]
    fn live_note_commands() {
        let on = LiveNote {
            device: LiveDevice::Tb303_1,
            note: 60,
            velocity: 100,
            on: true,
        };
        assert!(matches!(
            on.command(None),
            Some(Command::Note {
                device: Device::Tb303_1,
                note: 60,
                velocity: 100,
            })
        ));
        let off = LiveNote { on: false, ..on };
        assert!(matches!(
            off.command(None),
            Some(Command::Note {
                device: Device::Tb303_1,
                note: 60,
                velocity: 0,
            })
        ));
        let sampler = LiveNote {
            device: LiveDevice::Sampler,
            note: 36,
            velocity: 90,
            on: true,
        };
        // no sampler module yet: dropped
        assert!(sampler.command(None).is_none());
        assert!(matches!(
            sampler.command(Some(7)),
            Some(Command::ModuleMidi { module: 7, .. })
        ));
    }

    #[test]
    fn learned_cc_wins_over_the_mapping() {
        let mut r = router(false, true);
        r.configure(false, true, 15);
        r.set_learned(LearnedMap {
            anchors: [None; 5],
            cc: vec![(
                7,
                LearnedTarget::Knob {
                    device: Device::Tb303_1,
                    ctrl: 2,
                },
            )],
        });
        // CC 7 is the master level in the Standard Mapping; learned, it drives the knob
        r.feed(0, &[0xBF, 7, 90]);
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|c| matches!(
            c,
            Command::DeviceParam {
                device: Device::Tb303_1,
                ctrl: 2,
                value: 90,
            }
        )));
        assert!(
            !out.iter()
                .any(|c| matches!(c, Command::MixerGlobal { id: 0, .. }))
        );
    }

    #[test]
    fn learned_cc_works_with_remote_off() {
        let mut r = router(false, false);
        r.configure(false, false, 15);
        r.set_learned(LearnedMap {
            anchors: [None; 5],
            cc: vec![(
                7,
                LearnedTarget::Button {
                    device: Device::Tr808,
                    ctrl: 0,
                },
            )],
        });
        r.feed(0, &[0xBF, 7, 100]);
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|c| matches!(
            c,
            Command::DeviceParam {
                device: Device::Tr808,
                ctrl: 0,
                value: 1,
            }
        )));
    }

    #[test]
    fn learn_binds_a_cc_and_an_anchor() {
        let mut r = router(false, true);
        r.configure(false, true, 15);
        r.arm_learn(Some(LearnTarget::Param(LearnedTarget::Knob {
            device: Device::Tb303_1,
            ctrl: 2,
        })));
        // a CC on another channel does not bind; the mapping's channel does
        r.feed(0, &[0xB0, 23, 90]);
        assert!(r.learn_armed().is_some());
        r.feed(0, &[0xBF, 23, 90]);
        assert_eq!(r.learn_armed(), None);
        assert_eq!(
            r.last_learned(),
            Some(LearnedBinding::Cc {
                cc: 23,
                target: LearnedTarget::Knob {
                    device: Device::Tb303_1,
                    ctrl: 2,
                },
            })
        );
        assert_eq!(
            r.learned().cc_target(23),
            Some(LearnedTarget::Knob {
                device: Device::Tb303_1,
                ctrl: 2,
            })
        );
        assert!(r.take_learned_changed());
        // the binding CC also drove the knob at once
        let mut out = Vec::new();
        r.tick(0, &Snapshot::default(), &mut out);
        assert!(out.iter().any(|c| matches!(
            c,
            Command::DeviceParam {
                device: Device::Tb303_1,
                ctrl: 2,
                value: 90,
            }
        )));

        // an anchor: the note binds and does not play
        r.arm_learn(Some(LearnTarget::Anchor(LiveDevice::Tr808)));
        r.feed(0, &[0x92, 48, 100]);
        assert_eq!(r.learned().anchor(LiveDevice::Tr808), Some(48));
        assert!(r.take_live_notes().is_empty());
        assert_eq!(
            r.last_learned(),
            Some(LearnedBinding::Anchor {
                device: LiveDevice::Tr808,
                note: 48,
            })
        );
    }

    #[test]
    fn ac_key_arms_accent_for_the_next_hit() {
        let mut r = router(false, false);
        r.set_learned(LearnedMap {
            anchors: [None, None, Some(36), None, None],
            cc: vec![],
        });
        // the AC key (anchor+0) plays nothing but arms accent
        r.feed(0, &[0x92, 36, 100]);
        assert!(r.take_live_notes().is_empty());
        // the next hit (anchor+1 = BD) plays accented
        r.feed(0, &[0x92, 37, 64]);
        let live: Vec<_> = r.take_live_notes().into_iter().map(|t| t.event).collect();
        assert_eq!(
            live,
            [LiveNote {
                device: LiveDevice::Tr808,
                note: 36,
                velocity: 100,
                on: true,
            }]
        );
        // the arm is consumed: the following hit is unaccented
        r.feed(0, &[0x92, 37, 64]);
        let live: Vec<_> = r.take_live_notes().into_iter().map(|t| t.event).collect();
        assert_eq!(
            live,
            [LiveNote {
                device: LiveDevice::Tr808,
                note: 36,
                velocity: 64,
                on: true,
            }]
        );
    }

    #[test]
    fn clear_learned_resets_the_map() {
        let mut r = router(false, false);
        r.set_learned(LearnedMap {
            anchors: [Some(48), None, None, None, None],
            cc: vec![(
                7,
                LearnedTarget::Knob {
                    device: Device::Tb303_1,
                    ctrl: 2,
                },
            )],
        });
        r.clear_learned();
        assert!(r.learned().is_empty());
        assert!(r.take_learned_changed());
        // and the 303 plays untranslated again
        r.feed(0, &[0x90, 60, 100]);
        let live: Vec<_> = r.take_live_notes().into_iter().map(|t| t.event).collect();
        assert_eq!(
            live,
            [LiveNote {
                device: LiveDevice::Tb303_1,
                note: 60,
                velocity: 100,
                on: true,
            }]
        );
    }
}

#[cfg(test)]
mod learn_tests {
    use super::*;

    #[test]
    fn anchor_303_is_a_chromatic_window() {
        let mut map = LearnedMap::default();
        // no anchor: notes play as-is
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 60), AdaptedNote::Play(60));
        map.set_anchor(LiveDevice::Tb303_1, 48);
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 48), AdaptedNote::Play(48));
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 71), AdaptedNote::Play(71));
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 72), AdaptedNote::Drop);
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 47), AdaptedNote::Drop);
        // a second key replaces the anchor
        map.set_anchor(LiveDevice::Tb303_1, 36);
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 36), AdaptedNote::Play(36));
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 48), AdaptedNote::Play(48));
        assert_eq!(map.adapt(LiveDevice::Tb303_1, 60), AdaptedNote::Drop);
        // the other 303 is untouched
        assert_eq!(map.adapt(LiveDevice::Tb303_2, 60), AdaptedNote::Play(60));
    }

    #[test]
    fn anchor_808_maps_lanes_in_panel_order() {
        let mut map = LearnedMap::default();
        map.set_anchor(LiveDevice::Tr808, 36);
        // AC BD SD LT MT HT RS CP CB CY OH CH
        let want = [
            AdaptedNote::Accent,
            AdaptedNote::Play(36),
            AdaptedNote::Play(38),
            AdaptedNote::Play(43),
            AdaptedNote::Play(47),
            AdaptedNote::Play(50),
            AdaptedNote::Play(37),
            AdaptedNote::Play(39),
            AdaptedNote::Play(56),
            AdaptedNote::Play(49),
            AdaptedNote::Play(46),
            AdaptedNote::Play(42),
        ];
        for (i, w) in want.iter().enumerate() {
            assert_eq!(map.adapt(LiveDevice::Tr808, 36 + i as u8), *w, "lane {i}");
        }
        assert_eq!(map.adapt(LiveDevice::Tr808, 48), AdaptedNote::Drop);
        assert_eq!(map.adapt(LiveDevice::Tr808, 35), AdaptedNote::Drop);
    }

    #[test]
    fn anchor_909_maps_lanes_in_panel_order() {
        let mut map = LearnedMap::default();
        map.set_anchor(LiveDevice::Tr909, 48);
        // BD SD LT MT HT RS HC CH OH CR RD
        let want = [36, 38, 43, 47, 50, 37, 62, 42, 46, 49, 51];
        for (i, gm) in want.iter().enumerate() {
            assert_eq!(
                map.adapt(LiveDevice::Tr909, 48 + i as u8),
                AdaptedNote::Play(*gm),
                "lane {i}"
            );
        }
        assert_eq!(map.adapt(LiveDevice::Tr909, 59), AdaptedNote::Drop);
        // the sampler follows the 909's lanes
        map.set_anchor(LiveDevice::Sampler, 48);
        assert_eq!(map.adapt(LiveDevice::Sampler, 48), AdaptedNote::Play(36));
        assert_eq!(map.adapt(LiveDevice::Sampler, 58), AdaptedNote::Play(51));
    }

    #[test]
    fn clear_resets_the_map() {
        let mut map = LearnedMap::default();
        map.set_anchor(LiveDevice::Tr909, 48);
        map.bind_cc(
            23,
            LearnedTarget::Knob {
                device: Device::Tb303_1,
                ctrl: 2,
            },
        );
        assert!(!map.is_empty());
        map.clear();
        assert!(map.is_empty());
        assert_eq!(map.adapt(LiveDevice::Tr909, 48), AdaptedNote::Play(48));
        assert_eq!(map.cc_target(23), None);
    }

    #[test]
    fn a_later_cc_bind_wins() {
        let mut map = LearnedMap::default();
        map.bind_cc(
            23,
            LearnedTarget::Knob {
                device: Device::Tb303_1,
                ctrl: 2,
            },
        );
        map.bind_cc(
            23,
            LearnedTarget::Button {
                device: Device::Tr808,
                ctrl: 0,
            },
        );
        assert_eq!(map.cc.len(), 1);
        assert_eq!(
            map.cc_target(23),
            Some(LearnedTarget::Button {
                device: Device::Tr808,
                ctrl: 0,
            })
        );
    }
}

#[cfg(test)]
mod master_tests {
    use super::*;

    #[test]
    fn start_then_pulses_at_120_bpm() {
        let mut m = ClockMaster::new();
        let out0 = m.tick(0, TEMPO_120, true);
        // a play start: 0xFA then pulses due at now=0 (one)
        assert!(out0.first().is_some_and(|&b| b == 0xFA));
        assert!(out0.contains(&0xF8));
        // 20_833 us later, one more pulse is due
        let out1 = m.tick(20_833, TEMPO_120, true);
        assert_eq!(out1.iter().filter(|&&b| b == 0xF8).count(), 1);
        // 100_000 us after the first call (≈4.8 pulses): cumulatively ~5 pulses by then
        let out2 = m.tick(100_000, TEMPO_120, true);
        assert!(out2.iter().filter(|&&b| b == 0xF8).count() >= 3);
    }

    #[test]
    fn stop_sends_0xfc() {
        let mut m = ClockMaster::new();
        m.tick(0, TEMPO_120, true);
        let out = m.tick(1_000, TEMPO_120, false);
        assert!(out.contains(&0xFC));
    }

    #[test]
    fn resume_after_stop_sends_continue_not_start() {
        let mut m = ClockMaster::new();
        m.tick(0, TEMPO_120, true);
        m.tick(1_000, TEMPO_120, false);
        let out = m.tick(2_000, TEMPO_120, true);
        assert!(out.contains(&0xFB));
        assert!(!out.contains(&0xFA));
    }

    #[test]
    fn no_pulses_when_stopped() {
        let mut m = ClockMaster::new();
        m.tick(0, TEMPO_120, true);
        m.tick(1_000, TEMPO_120, false);
        let out = m.tick(1_000_000, TEMPO_120, false);
        assert!(out.iter().all(|&b| b != 0xF8));
    }
}
