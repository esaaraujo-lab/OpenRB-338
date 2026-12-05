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

/// The standalone app's MIDI subsystem: input port + output port (master clock) + router.
pub struct MidiRuntime {
    input: Option<MidiInputPort>,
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
    /// The sampler module's id in the rack, if the session has one: the sampler's live
    /// notes go to it as [`Command::ModuleMidi`]. `None` until the sampler-909 front
    /// gives the sampler a module (its notes are dropped until then).
    sampler_module: Option<u32>,
}

impl Default for MidiRuntime {
    fn default() -> Self {
        Self {
            input: None,
            output: None,
            router: MidiRouter::new(),
            master: ClockMaster::new(),
            start: Instant::now(),
            led: 0,
            error: None,
            send_clock: false,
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
        // input port: open unless remote and sync are both off and no port is wanted
        let want_input = s.remote_control || s.sync_to_clock || s.input_port.is_some();
        let input_name = s.input_port.as_deref();
        let desired = if want_input { Some(input_name) } else { None };
        let have = self.input.is_some();
        match (desired, have) {
            (Some(name), false) => match MidiInputPort::open(name, VIRTUAL_IN) {
                Ok(p) => self.input = Some(p),
                Err(e) => self.error = Some(format!("MIDI input: {e}")),
            },
            (None, true) => self.input = None, // closes (drops the connection)
            _ => {}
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
    }

    /// Drain the input, run the router against `snap`, send the master clock bytes if on, and
    /// return the [`Command`]s the App should send to the engine via the link.
    pub fn tick(&mut self, snap: &Snapshot) -> Vec<Command> {
        if let Some(input) = &self.input {
            let mut packets = Vec::new();
            input.drain(&mut packets);
            for p in &packets {
                self.feed(p.time, &p.bytes);
            }
            self.led = self.led.wrapping_add(packets.len() as u64);
        }
        let mut commands = Vec::new();
        self.router.tick(snap, &mut commands);
        // the live notes: the fixed devices play by Command::Note, the sampler by its module
        for n in self.router.take_live_notes() {
            if let Some(c) = n.event.command(self.sampler_module) {
                commands.push(c);
            }
        }
        // the master side: emit clock pulses and transport at the engine's own tempo
        if self.send_clock
            && let Some(out) = &mut self.output
        {
            let now = self.start.elapsed().as_micros() as u64;
            let bytes = self.master.tick(now, snap.tempo, snap.playing);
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
    /// closes its ports and the router's sync/remote/channel as needed.
    pub fn set_midi_settings(&mut self, midi: crate::settings::MidiSettings) {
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
