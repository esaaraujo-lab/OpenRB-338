//! Native MIDI input/output for the standalone app, behind the `midi` feature. A thin wrapper
//! over [`midir`] that the [`crate::midi`] layer is fed from.
//!
//! [`MidiInputPort`] owns a midir input connection — a real port chosen by name, or a virtual
//! port the app creates (macOS CoreMIDI and Linux ALSA support virtual ports natively; on Windows
//! WinMM has none — name a real port in Options > MIDI, e.g. a loopMIDI loopback). midir's input
//! callback runs on its own thread and pushes each packet into a [`crossbeam_channel`] the UI
//! thread drains with [`MidiInputPort::drain`], so no MIDI parsing touches the audio thread. The
//! packet's timestamp is midir's, in microseconds since the connection opened — the unit
//! [`crate::midi::ClockSync`] expects. midir's default is to ignore nothing, so the real-time
//! bytes MIDI Clock needs (0xF8/0xFA/0xFB/0xFC) and Song Position Pointer (0xF2) come through.
//!
//! [`MidiOutputPort`] is the master side of MIDI Clock sync: a real or virtual output port the
//! app sends 0xF8 pulses and Start/Stop/Continue to, so other Reborn 338 instances (or any MIDI
//! Clock slave) follow this one's tempo and transport.
//!
//! Errors are strings an error box can show (no panic): a missing port, a failed open, a port
//! that disappears. Development without MIDI hardware: virtual ports and `sendmidi`/`receivemidi`.

use crossbeam_channel::{Receiver, Sender, bounded};
use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
// Virtual ports: midir's `ext::VirtualInput`/`VirtualOutput` are implemented only by the CoreMIDI
// (macOS) and ALSA (Linux) backends. WinMM (Windows) has no virtual ports, so on Windows the user
// must name a real port (a loopback driver such as loopMIDI); the helpers below return an error
// there rather than fail to compile.
#[cfg(any(target_os = "macos", target_os = "linux"))]
use midir::ext::{VirtualInput, VirtualOutput};

/// One received MIDI packet: midir's timestamp (microseconds since the connection opened) and the
/// raw bytes of the message (a status byte and its data, a system real-time byte, or a system
/// exclusive dump — exactly what [`crate::midi::Parser`] takes).
pub struct MidiPacket {
    pub time: u64,
    pub bytes: Box<[u8]>,
}

/// The capacity of the input→UI channel: enough for a burst of input, after which packets are
/// dropped (a MIDI flood must not grow the queue without bound, and a dropped CC is a missed
/// knob move, not a crash).
const CHANNEL: usize = 1024;

/// Owns a midir input connection and the channel its callback feeds.
pub struct MidiInputPort {
    /// Kept alive so the callback keeps running: dropped (closing the port) when this is.
    _conn: MidiInputConnection<()>,
    rx: Receiver<MidiPacket>,
}

impl MidiInputPort {
    /// The MIDI input ports the system has, by name (the order midir reports them). Empty if
    /// MIDI is not available on the platform/build.
    pub fn list() -> Vec<String> {
        let Ok(input) = MidiInput::new("Reborn 338 (probe)") else {
            return Vec::new();
        };
        input
            .ports()
            .iter()
            .filter_map(|p| input.port_name(p).ok())
            .collect()
    }

    /// Open `name` if given, else create a virtual port named `virtual_name`. The packets that
    /// arrive are drained with [`MidiInputPort::drain`].
    pub fn open(name: Option<&str>, virtual_name: &str) -> Result<Self, String> {
        let input = MidiInput::new("Reborn 338").map_err(|e| e.to_string())?;
        let (tx, rx) = bounded::<MidiPacket>(CHANNEL);
        let conn = match name {
            Some(wanted) => {
                let port = input
                    .ports()
                    .into_iter()
                    .find(|p| input.port_name(p).ok().as_deref() == Some(wanted))
                    .ok_or_else(|| format!("MIDI input port {wanted:?} not found"))?;
                input
                    .connect(&port, virtual_name, mk_cb(tx), ())
                    .map_err(|e| e.to_string())?
            }
            None => open_virtual_input(input, virtual_name, tx)?,
        };
        Ok(Self { _conn: conn, rx })
    }

    /// Drain every packet waiting into `out` (non-blocking).
    pub fn drain(&self, out: &mut Vec<MidiPacket>) {
        while let Ok(p) = self.rx.try_recv() {
            out.push(p);
        }
    }
}

/// The midir callback: copies the bytes and forwards them. `try_send`: a full queue drops the
/// packet rather than blocking the MIDI thread.
fn mk_cb(tx: Sender<MidiPacket>) -> impl FnMut(u64, &[u8], &mut ()) + Send + 'static {
    move |time, bytes, _| {
        let _ = tx.try_send(MidiPacket {
            time,
            bytes: bytes.into(),
        });
    }
}

/// Create a virtual input port (macOS CoreMIDI, Linux ALSA).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn open_virtual_input(
    input: MidiInput,
    virtual_name: &str,
    tx: Sender<MidiPacket>,
) -> Result<MidiInputConnection<()>, String> {
    input
        .create_virtual(virtual_name, mk_cb(tx), ())
        .map_err(|e| e.to_string())
}

/// Backends without virtual ports (Windows WinMM): no virtual input can be created. The user
/// must name a real port — a loopback driver such as loopMIDI on Windows.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn open_virtual_input(
    _input: MidiInput,
    _virtual_name: &str,
    _tx: Sender<MidiPacket>,
) -> Result<MidiInputConnection<()>, String> {
    Err(
        "virtual MIDI input ports are not supported on this platform (on Windows install a \
         loopback driver such as loopMIDI and set Options > MIDI > Input Port to its name)"
            .to_string(),
    )
}

/// Owns a midir output connection for sending MIDI Clock (master) or any MIDI the app emits.
pub struct MidiOutputPort {
    conn: MidiOutputConnection,
}

impl MidiOutputPort {
    /// The MIDI output ports the system has, by name.
    pub fn list() -> Vec<String> {
        let Ok(output) = MidiOutput::new("Reborn 338 (probe)") else {
            return Vec::new();
        };
        output
            .ports()
            .iter()
            .filter_map(|p| output.port_name(p).ok())
            .collect()
    }

    /// Open `name` if given, else create a virtual port named `virtual_name`.
    pub fn open(name: Option<&str>, virtual_name: &str) -> Result<Self, String> {
        let output = MidiOutput::new("Reborn 338").map_err(|e| e.to_string())?;
        let conn = match name {
            Some(wanted) => {
                let port = output
                    .ports()
                    .into_iter()
                    .find(|p| output.port_name(p).ok().as_deref() == Some(wanted))
                    .ok_or_else(|| format!("MIDI output port {wanted:?} not found"))?;
                output
                    .connect(&port, virtual_name)
                    .map_err(|e| e.to_string())?
            }
            None => open_virtual_output(output, virtual_name)?,
        };
        Ok(Self { conn })
    }

    /// Send raw MIDI bytes (a clock pulse `[0xF8]`, a Start `[0xFA]`, ...).
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.conn.send(bytes).map_err(|e| e.to_string())
    }
}

/// Create a virtual output port (macOS CoreMIDI, Linux ALSA).
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn open_virtual_output(
    output: MidiOutput,
    virtual_name: &str,
) -> Result<MidiOutputConnection, String> {
    output
        .create_virtual(virtual_name)
        .map_err(|e| e.to_string())
}

/// Backends without virtual ports (Windows WinMM): no virtual output can be created.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn open_virtual_output(
    _output: MidiOutput,
    _virtual_name: &str,
) -> Result<MidiOutputConnection, String> {
    Err(
        "virtual MIDI output ports are not supported on this platform (on Windows install a \
         loopback driver such as loopMIDI and set Options > MIDI > Output Port to its name)"
            .to_string(),
    )
}
