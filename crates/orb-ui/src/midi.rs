//! The standalone app's MIDI runtime (task-188, task-184): owns the MIDI input/output ports and
//! the [`orb_player::midi::MidiRouter`], and is driven by the App's update loop.
//!
//! [`MidiRuntime::configure`] opens or closes the input port (real or virtual) and the master
//! output port from the user's [`MidiSettings`], and configures the router (sync on/off, remote
//! on/off, channel). [`MidiRuntime::tick`], called each App idle, drains the input that arrived
//! since the last call, runs the router against the latest [`Snapshot`] (the clock chases against
//! it), and returns the [`Command`]s to send to the engine; if the app is a MIDI Clock master it
//! also sends the 0xF8 pulses and Start/Stop/Continue over the output port itself.
//!
//! The view [`Action`]s the Standard Mapping produces (Bank, Focus, Instrument, KeyMode) are kept
//! in the router's own state — the mapping updates its bank and keyboard mode internally, so
//! pattern selection and the Program/Select switch work — but are not yet reflected onto the
//! panel (a cosmetic follow-up; the plugin does not reflect them either). Everything that carries
//! a [`Command`] (knobs, switches, the mixer, transport, pattern selection) is sent.
//!
//! A local `led` counter bumps on every message received, for the panel's MIDI LED (the
//! [`Snapshot::midi_in`] counter is owned by the audio callback; on the UI thread we keep ours).

use std::time::Instant;

use orb_player::midi::{ClockMaster, LearnTarget, LearnedBinding, LearnedMap, MidiRouter};
use orb_player::midi_io::{MidiInputPort, MidiOutputPort};
use orb_player::{Command, Snapshot};

use crate::settings::MidiSettings;

/// The names of the virtual ports the app creates when no real port is chosen.
pub const VIRTUAL_IN: &str = "Reborn 338 Virtual In";
pub const VIRTUAL_OUT: &str = "Reborn 338 Virtual Out";

/// Which input port is open: none, the virtual port, or a real port by name.
#[derive(Clone, Debug, PartialEq, Eq)]
enum InputPort {
    Closed,
    Virtual,
    Real(String),
}

/// What the input re-scan does (D7).
#[derive(Clone, Debug, PartialEq, Eq)]
enum InputChoice {
    /// Keep the open port.
    Keep,
    /// Open the virtual port.
    Virtual,
    /// Open the named real port.
    Real(String),
}

/// The re-scan's decision (D7), from the open port, the chosen port (`None`: auto mode)
/// and the port list. Pure, so the tests drive it without MIDI hardware:
///
/// - Closed: auto mode opens the first real port, else the virtual one; a chosen port is (re)tried
///   by name.
/// - Virtual: auto mode switches to the first real port when one appears; a chosen port that
///   reappeared is retried.
/// - Real: kept while it is listed; when it disappears, auto mode falls to the first real port
///   still listed, else the virtual one (a chosen port falls to virtual and is retried from there
///   when it reappears).
fn rescan_decision(current: &InputPort, chosen: Option<&str>, ports: &[String]) -> InputChoice {
    match current {
        InputPort::Closed => match chosen {
            None => match ports.first() {
                Some(first) => InputChoice::Real(first.clone()),
                None => InputChoice::Virtual,
            },
            Some(name) => InputChoice::Real(name.to_string()),
        },
        InputPort::Virtual => match chosen {
            None => match ports.first() {
                Some(first) => InputChoice::Real(first.clone()),
                None => InputChoice::Keep,
            },
            Some(name) if ports.iter().any(|p| p == name) => InputChoice::Real(name.to_string()),
            Some(_) => InputChoice::Keep,
        },
        InputPort::Real(name) => {
            if ports.iter().any(|p| p == name) {
                InputChoice::Keep
            } else {
                match chosen {
                    None => match ports.first() {
                        Some(first) => InputChoice::Real(first.clone()),
                        None => InputChoice::Virtual,
                    },
                    Some(_) => InputChoice::Virtual,
                }
            }
        }
    }
}

/// The standalone app's MIDI subsystem: input port + output port (master clock) + router.
pub struct MidiRuntime {
    input: Option<MidiInputPort>,
    /// Which input port is open (what [`MidiRuntime::input_ports`] would call it).
    input_port: InputPort,
    /// Whether input is wanted at all (remote, sync, or a port chosen).
    want_input: bool,
    /// The chosen input port's name (`None`: auto mode — prefer a real port).
    chosen_input: Option<String>,
    /// Whether an input error was already reported (the App shows it once per event).
    input_error_reported: bool,
    output: Option<MidiOutputPort>,
    router: MidiRouter,
    master: ClockMaster,
    start: Instant,
    /// Bumped on every MIDI message received, for the LED.
    pub led: u64,
    /// The last port error (shown once in an error box by the App).
    pub error: Option<String>,
    /// Whether the master output is on (Send MIDI Clock).
    send_clock: bool,
    /// Offset IN (D8), in microseconds: added to an incoming message's time.
    input_offset_us: i64,
    /// Delay OUT (D8), in microseconds: the master clock runs on a delayed clock.
    output_delay_us: u64,
    /// The sampler module's id in the rack, if the session has one: the sampler's live
    /// notes go to it as [`Command::ModuleMidi`]. `None` until the sampler-909 front
    /// gives the sampler a module (its notes are dropped until then).
    sampler_module: Option<u32>,
}

impl Default for MidiRuntime {
    fn default() -> Self {
        Self {
            input: None,
            input_port: InputPort::Closed,
            want_input: false,
            chosen_input: None,
            input_error_reported: false,
            output: None,
            router: MidiRouter::new(),
            master: ClockMaster::new(),
            start: Instant::now(),
            led: 0,
            error: None,
            send_clock: false,
            input_offset_us: 0,
            output_delay_us: 0,
            sampler_module: None,
        }
    }
}

impl MidiRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// The MIDI input ports the system has, by name (for the Options > MIDI list).
    pub fn input_ports() -> Vec<String> {
        MidiInputPort::list()
    }

    /// The MIDI output ports the system has, by name.
    pub fn output_ports() -> Vec<String> {
        MidiOutputPort::list()
    }

    /// Whether the engine is following a MIDI Clock (the Sync LED).
    pub fn syncing(&self) -> bool {
        self.router.syncing()
    }

    /// Whether the Standard Mapping is on.
    pub fn remote(&self) -> bool {
        self.router.remote()
    }

    /// Whether an input port is open.
    pub fn input_open(&self) -> bool {
        self.input.is_some()
    }

    /// The open input port's name, if it is a real port (`None`: virtual or closed).
    pub fn active_input_port(&self) -> Option<&str> {
        match &self.input_port {
            InputPort::Real(name) => Some(name),
            _ => None,
        }
    }

    /// Open the input port: the named real port, or the virtual one when `name` is
    /// `None`. A failure is reported once per event (the App shows it once).
    fn open_input(&mut self, name: Option<&str>) {
        match MidiInputPort::open(name, VIRTUAL_IN) {
            Ok(p) => {
                self.input = Some(p);
                self.input_port = match name {
                    Some(name) => InputPort::Real(name.to_string()),
                    None => InputPort::Virtual,
                };
                self.input_error_reported = false;
            }
            Err(e) => {
                if !self.input_error_reported {
                    self.error = Some(format!("MIDI input: {e}"));
                    self.input_error_reported = true;
                }
            }
        }
    }

    /// Close the input port, if one is open.
    fn close_input(&mut self) {
        self.input = None;
        self.input_port = InputPort::Closed;
    }

    /// The input re-scan (D7): re-list the ports and switch as [`rescan_decision`] says —
    /// a real port that appears wins over the virtual one in auto mode, and a port that
    /// disappears falls back without hanging.
    fn rescan_input(&mut self) {
        let ports = MidiInputPort::list();
        match rescan_decision(&self.input_port, self.chosen_input.as_deref(), &ports) {
            InputChoice::Keep => {}
            InputChoice::Virtual => {
                self.close_input();
                self.open_input(None);
            }
            InputChoice::Real(name) => {
                self.close_input();
                self.open_input(Some(&name));
            }
        }
    }

    /// The sampler module's id the runtime routes channel-5 notes to (`None`: dropped).
    /// The App sets it from the rack whenever the module list changes.
    pub fn set_sampler_module(&mut self, id: Option<u32>) {
        self.sampler_module = id;
    }

    /// The learned map (the adaptive anchors and the CC bindings).
    pub fn learned_map(&self) -> &LearnedMap {
        self.router.learned()
    }

    /// Whether the map changed since the App last asked (a Learn bind or a Clear):
    /// the App persists it then. Asking clears the flag.
    pub fn take_learned_changed(&mut self) -> bool {
        self.router.take_learned_changed()
    }

    /// Arm Learn for a target (`None`: disarm).
    pub fn arm_learn(&mut self, target: Option<LearnTarget>) {
        self.router.arm_learn(target);
    }

    /// What Learn is armed to bind, if the UI armed it.
    pub fn learn_armed(&self) -> Option<LearnTarget> {
        self.router.learn_armed()
    }

    /// The binding Learn just made, for the UI's "last learned" field.
    pub fn last_learned(&self) -> Option<LearnedBinding> {
        self.router.last_learned()
    }

    /// Forget the whole learned map (the UI's Clear).
    pub fn clear_learned(&mut self) {
        self.router.clear_learned();
    }

    /// Feed raw MIDI bytes to the router (the input port's drain calls this; tests feed
    /// bytes directly).
    pub fn feed(&mut self, time: u64, bytes: &[u8]) {
        self.router.feed(time, bytes);
    }

    /// Apply the user's MIDI settings: open or close the input and output ports and reconfigure
    /// the router. Port errors are kept in [`MidiRuntime::error`] for the App to show once.
    pub fn configure(&mut self, s: &MidiSettings) {
        self.error = None;
        self.input_error_reported = false;
        self.chosen_input = s.input_port.clone();
        // input port: open unless remote and sync are both off and no port is wanted
        self.want_input = s.remote_control || s.sync_to_clock || s.input_port.is_some();
        let want = if self.want_input {
            Some(self.chosen_input.clone())
        } else {
            None
        };
        let have = self.input.is_some().then(|| match &self.input_port {
            InputPort::Real(name) => Some(name.clone()),
            _ => None,
        });
        if want != have {
            self.close_input();
            if let Some(name) = want {
                self.open_input(name.as_deref());
            }
        }
        // output port (master clock)
        self.send_clock = s.send_clock;
        let want_out = s.send_clock;
        let have_out = self.output.is_some();
        match (want_out, have_out) {
            (true, false) => match MidiOutputPort::open(s.output_port.as_deref(), VIRTUAL_OUT) {
                Ok(p) => self.output = Some(p),
                Err(e) => {
                    if self.error.is_none() {
                        self.error = Some(format!("MIDI output: {e}"));
                    }
                }
            },
            (false, true) => {
                self.output = None;
                self.master.reset();
            }
            _ => {}
        }
        self.router
            .configure(s.sync_to_clock, s.remote_control, s.channel0());
        self.router.set_learned(s.learn.to_map());
        self.input_offset_us = s.input_offset_us;
        self.output_delay_us = s.output_delay_us;
    }

    /// Drain the input, run the router against `snap`, send the master clock bytes if on, and
    /// return the [`Command`]s the App should send to the engine via the link.
    pub fn tick(&mut self, snap: &Snapshot) -> Vec<Command> {
        let now = self.start.elapsed().as_micros() as u64;
        // auto-detect (D7): re-scan the ports each tick while input is wanted
        if self.want_input {
            self.rescan_input();
        }
        if let Some(input) = &self.input {
            let mut packets = Vec::new();
            input.drain(&mut packets);
            for p in &packets {
                // offset IN (D8): shift the incoming message's time (clamped at 0)
                self.feed(p.time.saturating_add_signed(self.input_offset_us), &p.bytes);
            }
            self.led = self.led.wrapping_add(packets.len() as u64);
        }
        let mut commands = Vec::new();
        self.router.tick(now, snap, &mut commands);
        // the live notes: the fixed devices play by Command::Note, the sampler by its module
        for n in self.router.take_live_notes() {
            if let Some(c) = n.event.command(self.sampler_module) {
                commands.push(c);
            }
        }
        // the master side: emit clock pulses and transport at the engine's own tempo, on a
        // clock delayed by the OUT delay (D8)
        if self.send_clock
            && let Some(out) = &mut self.output
        {
            let bytes = self.master.tick(
                now.saturating_sub(self.output_delay_us),
                snap.tempo,
                snap.playing,
            );
            if !bytes.is_empty()
                && let Err(e) = out.send(&bytes)
                && self.error.is_none()
            {
                self.error = Some(format!("MIDI output: {e}"));
            }
        }
        commands
    }
}

impl crate::app::App {
    /// Apply new MIDI settings (from the Options menu's toggles): store them, mark the file dirty,
    /// reconfigure the runtime, surface any port error once, and save. The runtime opens or
    /// closes its ports and the router's sync/remote/channel as needed. The runtime owns the
    /// learned map (Learn and Clear write it), so the settings take the runtime's map: a
    /// settings change never clobbers a bind made since the last save.
    pub fn set_midi_settings(&mut self, midi: crate::settings::MidiSettings) {
        let mut midi = midi;
        if let Some(m) = self.midi.as_mut() {
            midi.learn = crate::settings::LearnedSettings::from_map(m.learned_map());
        }
        self.settings.set_midi(midi.clone());
        let mut err = None;
        if let Some(m) = self.midi.as_mut() {
            m.configure(&midi);
            err = m.error.take();
        }
        if let Some(e) = err {
            self.fail(e);
        }
        let _ = self.settings.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn rescan_prefers_a_real_port_when_closed() {
        // auto mode, nothing open: the first real port wins, else the virtual one
        assert_eq!(
            rescan_decision(&InputPort::Closed, None, &ports(&["Keys", "Pad"])),
            InputChoice::Real("Keys".to_string())
        );
        assert_eq!(
            rescan_decision(&InputPort::Closed, None, &ports(&[])),
            InputChoice::Virtual
        );
        // a chosen port is (re)tried by name
        assert_eq!(
            rescan_decision(&InputPort::Closed, Some("Keys"), &ports(&[])),
            InputChoice::Real("Keys".to_string())
        );
    }

    #[test]
    fn rescan_switches_from_virtual_to_real() {
        assert_eq!(
            rescan_decision(&InputPort::Virtual, None, &ports(&["Keys"])),
            InputChoice::Real("Keys".to_string())
        );
        assert_eq!(
            rescan_decision(&InputPort::Virtual, None, &ports(&[])),
            InputChoice::Keep
        );
        // a chosen port that reappeared is retried from the virtual fallback
        assert_eq!(
            rescan_decision(&InputPort::Virtual, Some("Keys"), &ports(&["Keys"])),
            InputChoice::Real("Keys".to_string())
        );
        assert_eq!(
            rescan_decision(&InputPort::Virtual, Some("Keys"), &ports(&[])),
            InputChoice::Keep
        );
    }

    #[test]
    fn rescan_falls_back_when_the_open_port_disappears() {
        let open = InputPort::Real("Keys".to_string());
        assert_eq!(
            rescan_decision(&open, None, &ports(&["Keys", "Pad"])),
            InputChoice::Keep
        );
        // another real port is still listed: fall to it
        assert_eq!(
            rescan_decision(&open, None, &ports(&["Pad"])),
            InputChoice::Real("Pad".to_string())
        );
        // nothing real left: fall to the virtual port, in auto and chosen mode alike
        assert_eq!(
            rescan_decision(&open, None, &ports(&[])),
            InputChoice::Virtual
        );
        assert_eq!(
            rescan_decision(&open, Some("Keys"), &ports(&[])),
            InputChoice::Virtual
        );
    }
}
