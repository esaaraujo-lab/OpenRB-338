//! Standard MIDI Files for the pattern editor (`docs/midi.md` section 6): read a `.mid`,
//! classify its parts, detect its key and mode, and turn its notes into the patterns the
//! panel stores — and back, a pattern as a `.mid`.
//!
//! The mapping follows the plugin's note mapping (`docs/midi.md` section 5): the 303 plays
//! MIDI note `m` as `m - 36` semitones, accent at velocity 100, an overlapping note slides;
//! the drums use the General MIDI notes of section 5.4 and the 909's velocity bands of
//! section 5.5 (`tr909::velocity_band`). The export writes the velocities of section 5.6.
//! The plugin's own drag-out (`crates/orb-plugin/src/clip.rs`) has its own copy of the
//! export side; unifying the two is a follow-up, not this module.
//!
//! Nothing here depends on the engine: the 909 velocity bands are copied as data (and an
//! engine test checks them against `tr909::velocity_band` for every velocity).

/// The ticks of a quarter note in the files this module writes: a MIDI tick is an engine
/// tick, as in `clip.rs`.
pub const PPQ: u16 = 192;
/// The engine ticks of a 16th-note step at [`PPQ`].
pub const STEP_TICKS: u32 = 48;
/// The 303's gate: a step that does not slide closes it this many ticks after it opened
/// (`gate_off = v + 24`, 0x100254D3).
pub const GATE_TICKS: u32 = 24;
/// How long a legato note overlaps the note before it.
pub const OVERLAP_TICKS: u32 = 12;
/// The length of a drum note (a drum ignores the note-off).
pub const DRUM_TICKS: u32 = 24;

/// A Standard MIDI File: its format (0 or 1), its ticks per quarter note, and its tracks
/// (a format-0 file has one). Events carry absolute ticks.
#[derive(Clone, Debug)]
pub struct Smf {
    pub format: u16,
    pub ppq: u16,
    pub tracks: Vec<Track>,
}

/// One track: its name (the first 0x03 meta event, trailing NULs stripped) and its events.
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub name: String,
    pub events: Vec<Event>,
}

/// One event at an absolute tick.
#[derive(Clone, Debug)]
pub struct Event {
    pub tick: u32,
    pub kind: EventKind,
}

/// The events the editor reads. Anything else (SysEx, other metas) is skipped on read.
#[derive(Clone, Debug, PartialEq)]
pub enum EventKind {
    NoteOn {
        channel: u8,
        key: u8,
        velocity: u8,
    },
    NoteOff {
        channel: u8,
        key: u8,
    },
    PitchBend {
        channel: u8,
        value: u16,
    },
    Control {
        channel: u8,
        number: u8,
        value: u8,
    },
    Program {
        channel: u8,
        number: u8,
    },
    /// Microseconds per quarter note (0x51).
    Tempo(u32),
    /// Time signature (0x58): beats per bar, and the note value `2^denom`.
    TimeSig {
        numer: u8,
        denom: u8,
    },
    /// Key signature (0x59): sharps (negative for flats) and major/minor.
    KeySig {
        sharps: i8,
        minor: bool,
    },
    Marker(String),
    EndOfTrack,
}

/// A note: merged from its note-on and note-off, in the file's ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub start: u32,
    pub end: u32,
    pub key: u8,
    pub velocity: u8,
    pub channel: u8,
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    fn left(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn byte(&mut self) -> Result<u8, String> {
        if self.pos >= self.bytes.len() {
            return Err("unexpected end of MIDI file".to_string());
        }
        let b = self.bytes[self.pos];
        self.pos += 1;
        Ok(b)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        if self.left() < n {
            return Err("unexpected end of MIDI file".to_string());
        }
        let s = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn vlq(&mut self) -> Result<u32, String> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            let b = self.byte()?;
            v = (v << 7) | u32::from(b & 0x7F);
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err("variable-length quantity too long".to_string())
    }

    fn tag(&mut self, want: &[u8; 4]) -> Result<(), String> {
        let b = self.take(4)?;
        if b != want {
            return Err(format!(
                "expected {} in MIDI file",
                String::from_utf8_lossy(want)
            ));
        }
        Ok(())
    }
}

/// Parses a Standard MIDI File (format 0 or 1). Format 2 (independent patterns) and
/// SMPTE time division are refused: the editor has no use for them. A file without a key
/// signature parses fine — the key is inferred later.
pub fn parse(bytes: &[u8]) -> Result<Smf, String> {
    let mut r = Reader::new(bytes);
    r.tag(b"MThd")?;
    let hlen = r.u32()?;
    if hlen < 6 {
        return Err("MIDI header too short".to_string());
    }
    let format = r.u16()?;
    let ntracks = r.u16()?;
    let division = r.u16()?;
    if hlen > 6 {
        r.take((hlen - 6) as usize)?;
    }
    if format == 2 {
        return Err("MIDI format 2 (independent patterns) is not supported".to_string());
    }
    if format > 1 {
        return Err(format!("unknown MIDI format {format}"));
    }
    if division & 0x8000 != 0 {
        return Err("SMPTE time division is not supported".to_string());
    }
    let ppq = division;
    if ppq == 0 {
        return Err("MIDI file with zero ticks per quarter note".to_string());
    }
    let mut tracks = Vec::new();
    for _ in 0..ntracks {
        tracks.push(parse_track(&mut r)?);
    }
    Ok(Smf {
        format,
        ppq,
        tracks,
    })
}

fn parse_track(r: &mut Reader) -> Result<Track, String> {
    r.tag(b"MTrk")?;
    let len = r.u32()? as usize;
    if r.left() < len {
        return Err("MIDI track overruns the file".to_string());
    }
    let end = r.pos + len;
    let mut track = Track::default();
    let mut tick: u32 = 0;
    let mut status: u8 = 0;
    while r.pos < end {
        let delta = r.vlq()?;
        tick = tick.saturating_add(delta);
        let mut b = r.byte()?;
        if b == 0xFF {
            let typ = r.byte()?;
            let n = r.vlq()? as usize;
            let data = r.take(n)?.to_vec();
            let kind = match typ {
                0x03 => {
                    let mut name = String::from_utf8_lossy(&data).into_owned();
                    while name.ends_with('\0') {
                        name.pop();
                    }
                    track.name = name;
                    continue;
                }
                0x06 => EventKind::Marker(String::from_utf8_lossy(&data).into_owned()),
                0x2F => EventKind::EndOfTrack,
                0x51 if data.len() == 3 => EventKind::Tempo(
                    u32::from_be_bytes([0, data[0], data[1], data[2]]),
                ),
                0x58 if data.len() >= 2 => EventKind::TimeSig {
                    numer: data[0],
                    denom: data[1],
                },
                0x59 if data.len() >= 2 => EventKind::KeySig {
                    sharps: data[0] as i8,
                    minor: data[1] != 0,
                },
                _ => continue,
            };
            track.events.push(Event { tick, kind });
        } else if b == 0xF0 || b == 0xF7 {
            let n = r.vlq()? as usize;
            r.take(n)?;
        } else {
            if b & 0x80 != 0 {
                status = b;
            } else {
                // A data byte with no status yet, or running status: the byte belongs to
                // the running status, so step back over it.
                if status == 0 {
                    return Err("MIDI data byte with no running status".to_string());
                }
                r.pos -= 1;
                b = status;
            }
            let typ = b & 0xF0;
            let channel = b & 0x0F;
            let kind = match typ {
                0x80 => EventKind::NoteOff {
                    channel,
                    key: r.byte()?,
                },
                0x90 => {
                    let key = r.byte()?;
                    let velocity = r.byte()?;
                    if velocity == 0 {
                        EventKind::NoteOff { channel, key }
                    } else {
                        EventKind::NoteOn {
                            channel,
                            key,
                            velocity,
                        }
                    }
                }
                0xA0 => {
                    r.byte()?;
                    r.byte()?;
                    continue;
                }
                0xB0 => EventKind::Control {
                    channel,
                    number: r.byte()?,
                    value: r.byte()?,
                },
                0xC0 => EventKind::Program {
                    channel,
                    number: r.byte()?,
                },
                0xD0 => {
                    r.byte()?;
                    continue;
                }
                0xE0 => {
                    let lo = r.byte()? as u16;
                    let hi = r.byte()? as u16;
                    EventKind::PitchBend {
                        channel,
                        value: (hi << 7) | lo,
                    }
                }
                _ => return Err(format!("unknown MIDI status {b:#04x}")),
            };
            // A note-off still reads its velocity byte.
            if typ == 0x80 {
                r.byte()?;
            }
            track.events.push(Event { tick, kind });
        }
    }
    Ok(track)
}

/// The notes of a track: note-ons merged with their note-offs (a velocity-0 note-on is a
/// note-off). An unmatched note-on closes at the track's last tick; an unmatched note-off
/// is dropped. Sorted by start tick.
pub fn notes_of(track: &Track) -> Vec<Note> {
    let mut open: Vec<Note> = Vec::new();
    let mut out: Vec<Note> = Vec::new();
    let mut last = 0;
    for e in &track.events {
        last = last.max(e.tick);
        match e.kind {
            EventKind::NoteOn {
                channel,
                key,
                velocity,
            } => open.push(Note {
                start: e.tick,
                end: e.tick,
                key,
                velocity,
                channel,
            }),
            EventKind::NoteOff { channel, key } => {
                if let Some(i) = open
                    .iter()
                    .position(|n| n.channel == channel && n.key == key)
                {
                    let mut n = open.remove(i);
                    n.end = e.tick.max(n.start);
                    out.push(n);
                }
            }
            _ => {}
        }
    }
    for mut n in open {
        n.end = last.max(n.start);
        out.push(n);
    }
    out.sort_by_key(|n| (n.start, n.key));
    out
}

/// The file's tempo in microseconds per quarter note (the first 0x51 meta event), if any.
pub fn tempo_of(smf: &Smf) -> Option<u32> {
    smf.tracks.iter().flat_map(|t| &t.events).find_map(|e| {
        if let EventKind::Tempo(us) = e.kind {
            Some(us)
        } else {
            None
        }
    })
}

/// The file's time signature (the first 0x58 meta event), if any.
pub fn time_sig_of(smf: &Smf) -> Option<(u8, u8)> {
    smf.tracks.iter().flat_map(|t| &t.events).find_map(|e| {
        if let EventKind::TimeSig { numer, denom } = e.kind {
            Some((numer, denom))
        } else {
            None
        }
    })
}

/// The file's key signature (the first 0x59 meta event), if any.
pub fn key_sig_of(smf: &Smf) -> Option<(i8, bool)> {
    smf.tracks.iter().flat_map(|t| &t.events).find_map(|e| {
        if let EventKind::KeySig { sharps, minor } = e.kind {
            Some((sharps, minor))
        } else {
            None
        }
    })
}

/// The BPM of a tempo in microseconds per quarter note.
pub fn bpm_of_tempo(us: u32) -> f32 {
    60_000_000.0 / us.max(1) as f32
}

/// A variable-length quantity of a Standard MIDI File.
fn vlq(out: &mut Vec<u8>, mut v: u32) {
    let mut b = [0u8; 5];
    let mut n = 0;
    loop {
        b[n] = (v & 0x7F) as u8;
        n += 1;
        v >>= 7;
        if v == 0 {
            break;
        }
    }
    for i in (0..n).rev() {
        out.push(b[i] | if i > 0 { 0x80 } else { 0 });
    }
}

/// A type-0 Standard MIDI File of `notes` on MIDI channel `channel` (0-based), named
/// `name`, that ends at tick `length`: 192 ticks a quarter note, a 4/4 time signature, no
/// tempo (the host's tempo plays it). At one tick note-offs come before note-ons — the
/// same shape as the plugin's drag-out (`clip::smf`).
pub fn write_smf(channel: u8, name: &str, notes: &[Note], length: u32) -> Vec<u8> {
    // (tick, order, bytes): order 0 the meta events, 1 note-offs, 2 note-ons
    let mut ev: Vec<(u32, u8, [u8; 3])> = Vec::new();
    for n in notes {
        ev.push((
            n.start,
            2,
            [0x90 | (channel & 15), n.key & 127, n.velocity.clamp(1, 127)],
        ));
        ev.push((
            n.end.max(n.start + 1),
            1,
            [0x80 | (channel & 15), n.key & 127, 0],
        ));
    }
    ev.sort_by_key(|e| (e.0, e.1));
    let mut t = Vec::new();
    t.extend([0x00, 0xFF, 0x03]);
    vlq(&mut t, name.len() as u32);
    t.extend(name.as_bytes());
    t.extend([0x00, 0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08]);
    let mut now = 0;
    for (tick, _, b) in ev {
        vlq(&mut t, tick - now);
        now = tick;
        t.extend(b);
    }
    vlq(&mut t, length.max(now) - now);
    t.extend([0xFF, 0x2F, 0x00]);
    let mut f = Vec::with_capacity(22 + t.len());
    f.extend(b"MThd");
    f.extend(6u32.to_be_bytes());
    f.extend(0u16.to_be_bytes());
    f.extend(1u16.to_be_bytes());
    f.extend(PPQ.to_be_bytes());
    f.extend(b"MTrk");
    f.extend((t.len() as u32).to_be_bytes());
    f.extend(t);
    f
}

/// The General MIDI drum notes (`docs/midi.md` 5.4): the keys that name a drum.
pub const GM_DRUM_KEYS: [u8; 17] = [
    36, 37, 38, 39, 42, 43, 46, 47, 49, 50, 51, 56, 62, 63, 64, 70, 75,
];

/// Whether a MIDI key names a drum in the General MIDI map.
pub fn is_gm_drum(key: u8) -> bool {
    GM_DRUM_KEYS.contains(&key)
}

/// A part of a file: one track's notes of one kind, classified for the import.
#[derive(Clone, Debug)]
pub struct Part {
    /// The track this part came from.
    pub track: usize,
    /// The track's name, when it has one.
    pub name: String,
    pub kind: PartKind,
    /// False when the class is a guess: the UI says so instead of hiding it.
    pub certain: bool,
    /// Why this class (the signal that decided it, or what was missing).
    pub reason: String,
    pub notes: Vec<Note>,
    /// The pitch-bend events on the part's track.
    pub bends: usize,
}

/// What a part is: a drum part, or a melodic part of one character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Drums,
    Lead,
    Bass,
    Pad,
    Arp,
    Scratch,
    /// Melodic, with no strong character signal.
    Melody,
}

impl PartKind {
    /// The name the UI shows for the kind.
    pub fn label(self) -> &'static str {
        match self {
            PartKind::Drums => "bateria",
            PartKind::Lead => "melodia/lead",
            PartKind::Bass => "baixo/synth",
            PartKind::Pad => "pad",
            PartKind::Arp => "arpejo",
            PartKind::Scratch => "scratch/efeito",
            PartKind::Melody => "melodia",
        }
    }

    /// The priority for the two 303s: a lead first, then a melody, then bass, then the
    /// rest (the plan's order).
    pub fn priority(self) -> usize {
        match self {
            PartKind::Lead => 0,
            PartKind::Melody => 1,
            PartKind::Bass => 2,
            PartKind::Arp => 3,
            PartKind::Pad => 4,
            PartKind::Scratch => 5,
            PartKind::Drums => 6,
        }
    }
}

/// The parts of a file: every track's notes split into drum and melodic parts. A track
/// with no notes gives no part.
pub fn parts_of(smf: &Smf) -> Vec<Part> {
    let mut parts = Vec::new();
    for (i, track) in smf.tracks.iter().enumerate() {
        let notes = notes_of(track);
        if notes.is_empty() {
            continue;
        }
        let bends = track
            .events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::PitchBend { .. }))
            .count();
        let name = track.name.clone();
        let lower = name.to_lowercase();
        let drum_named = ["drum", "beat", "perc", "kick", "snare", "hat"]
            .iter()
            .any(|w| lower.contains(w));
        let on_ten: Vec<Note> = notes.iter().copied().filter(|n| n.channel == 9).collect();
        let drum_notes: Vec<Note> = notes
            .iter()
            .copied()
            .filter(|n| is_gm_drum(n.key))
            .collect();
        let melodic_notes: Vec<Note> = notes
            .iter()
            .copied()
            .filter(|n| !is_gm_drum(n.key))
            .collect();
        let mut drum_keys: Vec<u8> = drum_notes.iter().map(|n| n.key).collect();
        drum_keys.sort_unstable();
        drum_keys.dedup();
        // A mixed track is only split when the two groups are really two voices in
        // one track: a drum hit sounds while a melodic note is still playing. A
        // monophonic line whose pitches happen to sit on GM drum keys (a bass line
        // on D#2 is a clap in GM; a one-pitch line on 51 is a ride) is one part,
        // not two. A drum-only track on a non-10 channel needs at least two
        // distinct drum keys, or a one-pitch synth line would read as drums.
        let two_voices = drum_notes.iter().any(|d| {
            melodic_notes
                .iter()
                .any(|m| d.start < m.end && m.start < d.end)
        });
        if !on_ten.is_empty() {
            // Channel 10 is drums: its notes are the drum part, the rest melodic.
            let melodic: Vec<Note> = notes
                .iter()
                .copied()
                .filter(|n| n.channel != 9)
                .collect();
            parts.push(Part {
                track: i,
                name: name.clone(),
                kind: PartKind::Drums,
                certain: true,
                reason: "canal 10".to_string(),
                notes: on_ten,
                bends,
            });
            if !melodic.is_empty() {
                parts.push(classify_melodic(i, &name, melodic, bends));
            }
        } else if drum_named {
            parts.push(Part {
                track: i,
                name,
                kind: PartKind::Drums,
                certain: true,
                reason: "nome da trilha".to_string(),
                notes,
                bends,
            });
        } else if drum_notes.len() == notes.len() {
            parts.push(Part {
                track: i,
                name,
                kind: PartKind::Drums,
                certain: true,
                reason: "só notas do mapa GM de bateria".to_string(),
                notes,
                bends,
            });
        } else if drum_notes.len() >= 4 && {
            let mut keys: Vec<u8> = drum_notes.iter().map(|n| n.key).collect();
            keys.sort_unstable();
            keys.dedup();
            keys.len() >= 2
        } {
            // A mixed track: split by note — the drum-map notes are the drum part.
            let melodic: Vec<Note> = notes
                .iter()
                .copied()
                .filter(|n| !is_gm_drum(n.key))
                .collect();
            parts.push(Part {
                track: i,
                name: name.clone(),
                kind: PartKind::Drums,
                certain: false,
                reason: "notas do mapa GM separadas das demais".to_string(),
                notes: drum_notes,
                bends,
            });
            if !melodic.is_empty() {
                parts.push(classify_melodic(i, &name, melodic, bends));
            }
        } else {
            parts.push(classify_melodic(i, &name, notes, bends));
        }
    }
    parts
}

fn median(mut v: Vec<u8>) -> u8 {
    v.sort_unstable();
    v.get(v.len() / 2).copied().unwrap_or(60)
}

/// The melodic class of a part's notes: track name first, then pitch range, density and
/// character (the plan's v1 rules).
fn classify_melodic(track: usize, name: &str, notes: Vec<Note>, bends: usize) -> Part {
    let lower = name.to_lowercase();
    let named = if ["bass", "baixo", "sub"].iter().any(|w| lower.contains(w)) {
        Some((PartKind::Bass, "nome da trilha"))
    } else if ["lead", "solo", "melod"].iter().any(|w| lower.contains(w)) {
        Some((PartKind::Lead, "nome da trilha"))
    } else if lower.contains("pad") {
        Some((PartKind::Pad, "nome da trilha"))
    } else if lower.contains("arp") {
        Some((PartKind::Arp, "nome da trilha"))
    } else if ["scratch", "fx", "sfx", "effect"].iter().any(|w| lower.contains(w)) {
        Some((PartKind::Scratch, "nome da trilha"))
    } else {
        None
    };
    if let Some((kind, why)) = named {
        return Part {
            track,
            name: name.to_string(),
            kind,
            certain: true,
            reason: why.to_string(),
            notes,
            bends,
        };
    }
    let keys: Vec<u8> = notes.iter().map(|n| n.key).collect();
    let med = median(keys.clone());
    let lo = *keys.iter().min().unwrap_or(&60);
    let hi = *keys.iter().max().unwrap_or(&60);
    let mut distinct = keys.clone();
    distinct.sort_unstable();
    distinct.dedup();
    let rep = distinct.len() as f32 / notes.len().max(1) as f32;
    let span_ticks = notes
        .iter()
        .map(|n| n.end)
        .max()
        .unwrap_or(0)
        .saturating_sub(notes.iter().map(|n| n.start).min().unwrap_or(0));
    // A bar at 96 PPQ is 384 ticks; the density is notes per bar, roughly.
    let bars = (span_ticks as f32 / 384.0).max(1.0);
    let per_bar = notes.len() as f32 / bars;
    let mean_dur = notes.iter().map(|n| n.end - n.start).sum::<u32>() as f32
        / notes.len().max(1) as f32
        / 24.0;
    let (kind, certain, reason) = if bends >= 10
        && bends as f32 / notes.len().max(1) as f32 >= 1.0
    {
        (
            PartKind::Scratch,
            true,
            format!("{bends} pitch-bends em {} notas", notes.len()),
        )
    } else if med < 48 && hi - lo <= 24 && rep < 0.6 {
        (
            PartKind::Bass,
            true,
            format!("linha grave e repetitiva (mediana {med})"),
        )
    } else if mean_dur >= 2.0 && per_bar <= 4.0 {
        (
            PartKind::Pad,
            true,
            format!("notas longas ({mean_dur:.1} steps), baixa densidade"),
        )
    } else if per_bar >= 12.0 && hi - lo <= 12 {
        (
            PartKind::Arp,
            true,
            format!("{per_bar:.0} notas por compasso, faixa estreita"),
        )
    } else if med >= 60 {
        (
            PartKind::Lead,
            true,
            format!("linha aguda (mediana {med})"),
        )
    } else {
        (
            PartKind::Melody,
            false,
            "sem sinal forte de caráter".to_string(),
        )
    };
    Part {
        track,
        name: name.to_string(),
        kind,
        certain,
        reason,
        notes,
        bends,
    }
}

/// A mode: its semitone set above the tonic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Major,
    Minor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
}

impl Mode {
    pub const ALL: [Mode; 7] = [
        Mode::Major,
        Mode::Minor,
        Mode::Dorian,
        Mode::Phrygian,
        Mode::Lydian,
        Mode::Mixolydian,
        Mode::Locrian,
    ];

    /// The scale's semitones above its tonic.
    pub fn intervals(self) -> [u8; 7] {
        match self {
            Mode::Major => [0, 2, 4, 5, 7, 9, 11],
            Mode::Minor => [0, 2, 3, 5, 7, 8, 10],
            Mode::Dorian => [0, 2, 3, 5, 7, 9, 10],
            Mode::Phrygian => [0, 1, 3, 5, 7, 8, 10],
            Mode::Lydian => [0, 2, 4, 6, 7, 9, 11],
            Mode::Mixolydian => [0, 2, 4, 5, 7, 9, 10],
            Mode::Locrian => [0, 1, 3, 5, 6, 8, 10],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Major => "maior",
            Mode::Minor => "menor",
            Mode::Dorian => "dórico",
            Mode::Phrygian => "frígio",
            Mode::Lydian => "lídio",
            Mode::Mixolydian => "mixolídio",
            Mode::Locrian => "lócrio",
        }
    }
}

/// The names of the twelve pitch classes (sharps).
pub const PITCH_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// A detected key and mode: its tonic pitch class, its mode, how well the notes fit it
/// (1.0 is every note in the scale), and whether it came from the file's key signature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyMode {
    pub tonic: u8,
    pub mode: Mode,
    pub fit: f32,
    pub from_meta: bool,
}

impl KeyMode {
    /// The key as the UI shows it: "F frígio", "A maior".
    pub fn label(&self) -> String {
        format!("{} {}", PITCH_NAMES[self.tonic as usize % 12], self.mode.label())
    }
}

/// Detects the key and mode of melodic notes: the file's key signature first (its tonic
/// from the circle of fifths), else the best fit of the pitch-class histogram over the
/// seven modes and twelve tonics. A tie goes to the tonic with the most notes.
pub fn detect_key_mode(smf: &Smf, melodic: &[Note]) -> KeyMode {
    if let Some((sharps, minor)) = key_sig_of(smf) {
        let tonic = if minor {
            (7 * i32::from(sharps) - 3).rem_euclid(12) as u8
        } else {
            (7 * i32::from(sharps)).rem_euclid(12) as u8
        };
        return KeyMode {
            tonic,
            mode: if minor { Mode::Minor } else { Mode::Major },
            fit: 1.0,
            from_meta: true,
        };
    }
    let mut hist = [0u32; 12];
    for n in melodic {
        hist[(n.key % 12) as usize] += 1;
    }
    let total: u32 = hist.iter().sum();
    if total == 0 {
        return KeyMode {
            tonic: 0,
            mode: Mode::Major,
            fit: 0.0,
            from_meta: false,
        };
    }
    // The lowest note's pitch class: the root of a bass line, and the tie-break when
    // several keys fit the notes equally well (a phrygian loop's flat second is often
    // its most frequent pitch class, so frequency alone would pick the wrong tonic).
    // Lowest by pitch, not the smallest pitch class: note 61 (C#) is higher than
    // note 30 (F#) even though its pitch class is smaller.
    let lowest_pc = melodic
        .iter()
        .min_by_key(|n| n.key)
        .map(|n| n.key % 12);
    let mut best = (0u8, Mode::Major, 0.0f32, 0u32, false);
    for tonic in 0..12u8 {
        for mode in Mode::ALL {
            let set = mode.intervals();
            let inside: u32 = hist
                .iter()
                .enumerate()
                .filter(|(pc, _)| {
                    set.contains(&((*pc as u8 + 12 - tonic) % 12))
                })
                .map(|(_, c)| *c)
                .sum();
            let fit = inside as f32 / total as f32;
            let tonic_count = hist[tonic as usize];
            let tonic_is_lowest = lowest_pc == Some(tonic);
            let better = fit > best.2
                || (fit == best.2 && tonic_is_lowest && !best.4)
                || (fit == best.2 && tonic_is_lowest == best.4 && tonic_count > best.3);
            if better {
                best = (tonic, mode, fit, tonic_count, tonic_is_lowest);
            }
        }
    }
    KeyMode {
        tonic: best.0,
        mode: best.1,
        fit: best.2,
        from_meta: false,
    }
}

/// The bytes of a 303 pattern: the shuffle flag, the length, 16 steps of 6 bytes.
pub const LEN_303: usize = 98;
/// The bytes of a drum pattern: the shuffle flag, the length, 16 steps of 12 bytes.
pub const LEN_DRUM: usize = 194;

/// The 303's step fields (docs/song_load.md section 4.6).
pub const STEP_NOTE: usize = 0;
pub const STEP_SLIDE: usize = 1;
pub const STEP_ACCENT: usize = 2;
pub const STEP_UP: usize = 3;
pub const STEP_DOWN: usize = 4;
pub const STEP_REST: usize = 5;

/// A drum step's columns in RBS order: the accent first, then the instruments.
pub const COL_AC: usize = 0;
/// The 808's columns (docs/song_load.md section 4.7).
pub const COLS_808: [usize; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
/// The 909's columns (docs/song_load.md section 4.8).
pub const COLS_909: [usize; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

/// The 808's column of a GM drum key, if the 808 has that voice (`docs/midi.md` 5.4).
/// A conga, claves or maracas note lands on its shared slot; the slot's switch is not
/// changed, so the pattern plays the voice the switch selects.
pub fn col_808(key: u8) -> Option<usize> {
    Some(match key {
        36 => 1,
        38 => 2,
        43 | 64 => 3,
        47 | 63 => 4,
        50 | 62 => 5,
        37 | 75 => 6,
        39 | 70 => 7,
        56 => 8,
        49 => 9,
        46 => 10,
        42 => 11,
        _ => return None,
    })
}

/// The 909's (and the sampler's) column of a GM drum key (`docs/midi.md` 5.4).
pub fn col_909(key: u8) -> Option<usize> {
    Some(match key {
        36 => 1,
        38 => 2,
        43 => 3,
        47 => 4,
        50 => 5,
        37 => 6,
        39 => 7,
        42 => 8,
        46 => 9,
        49 => 10,
        51 => 11,
        _ => return None,
    })
}

/// The 909's step value and AC byte of a velocity (`tr909::velocity_band`, `docs/midi.md`
/// 5.5): the bands, with a flam slice at the bottom of each.
pub fn velocity_band_909(velocity: u8) -> (u8, u8) {
    match velocity {
        0..=7 => (3, 0),
        8..=47 => (1, 0),
        48..=55 => (4, 0),
        56..=95 => (2, 0),
        96..=99 => (3, 2),
        100..=111 => (1, 2),
        112..=115 => (4, 2),
        _ => (2, 2),
    }
}

/// The 16th-note steps of a bar of `numer/denom` time (4/4 is 16, 3/4 is 12).
pub fn steps_per_bar(numer: u8, denom: u8) -> u8 {
    let denom = denom.max(1);
    ((u16::from(numer) * 16 / u16::from(denom)) as u8).clamp(1, 16)
}

/// The file ticks of a bar at `ppq`.
pub fn bar_ticks(ppq: u16, numer: u8, denom: u8) -> u32 {
    u32::from(ppq) * u32::from(numer) * 4 / u32::from(denom.max(1))
}

/// The file ticks of a 16th-note step at `ppq`.
pub fn ticks_per_step(ppq: u16) -> u32 {
    (u32::from(ppq) / 4).max(1)
}

/// The octave shift (a multiple of 12 semitones) that fits a part's notes in the 303's
/// range (`-12..=24` semitones above C): the shift that leaves the fewest notes outside,
/// and among those the smallest shift, so a part that fits is never transposed. Returns
/// the shift and whether any note still falls outside (a span wider than the range,
/// clamped note by note then).
pub fn octave_shift(keys: &[u8]) -> (i32, bool) {
    if keys.is_empty() {
        return (0, false);
    }
    let s: Vec<i32> = keys.iter().map(|k| i32::from(*k) - 36).collect();
    let mut best = (0i32, usize::MAX);
    for shift in (-60..=60).step_by(12) {
        let clamped = s
            .iter()
            .filter(|v| **v + shift < -12 || **v + shift > 24)
            .count();
        let better = clamped < best.1
            || (clamped == best.1 && shift.unsigned_abs() < best.0.unsigned_abs());
        if better {
            best = (shift, clamped);
        }
    }
    (best.0, best.1 > 0)
}

/// The notes of a part split into bars (one entry per bar from the first note to the last,
/// empty bars kept so the bars stay aligned).
fn split_bars<'a>(notes: &[&'a Note], ppq: u16, numer: u8, denom: u8) -> Vec<Vec<&'a Note>> {
    if notes.is_empty() {
        return Vec::new();
    }
    let bt = bar_ticks(ppq, numer, denom);
    let first = notes.iter().map(|n| n.start).min().unwrap_or(0) / bt;
    let last = notes.iter().map(|n| n.start).max().unwrap_or(0) / bt;
    let mut bars: Vec<Vec<&Note>> = vec![Vec::new(); (last - first + 1) as usize];
    for n in notes {
        bars[((n.start / bt) - first) as usize].push(n);
    }
    bars
}

/// A melodic part's notes as 303 patterns, one per bar (`docs/midi.md` 5.3): 16th-note
/// quantize, accent at velocity 100, slide on a step whose note overlaps the next, the
/// mode preserved (only octaves move). Returns the patterns and the number of notes that
/// fell outside the 303's range even after the octave shift (clamped to it).
pub fn melodic_to_303(
    notes: &[Note],
    ppq: u16,
    numer: u8,
    denom: u8,
) -> (Vec<[u8; LEN_303]>, usize) {
    let steps = steps_per_bar(numer, denom);
    let tps = ticks_per_step(ppq);
    let bt = bar_ticks(ppq, numer, denom);
    let keys: Vec<u8> = notes.iter().map(|n| n.key).collect();
    let (shift, _) = octave_shift(&keys);
    let refs: Vec<&Note> = notes.iter().collect();
    let bars = split_bars(&refs, ppq, numer, denom);
    let mut out = Vec::new();
    let mut clamped = 0;
    for (bi, bar) in bars.iter().enumerate() {
        let mut pat = [0u8; LEN_303];
        pat[1] = steps;
        let bar_start = (bi as u32) * bt + refs.iter().map(|n| n.start).min().unwrap_or(0)
            / bt
            * bt;
        // The first note of each step wins (notes are sorted by start).
        let mut step_note: Vec<Option<&Note>> = vec![None; steps as usize];
        for n in bar {
            let rel = n.start.saturating_sub(bar_start);
            let s = ((rel + tps / 2) / tps).min(u32::from(steps) - 1) as usize;
            if step_note[s].is_none() {
                step_note[s] = Some(n);
            }
        }
        let mut prev: Option<(u8, u8, u8)> = None;
        for (s, played) in step_note.iter().enumerate() {
            let at = 2 + 6 * s;
            match played {
                Some(n) => {
                    let mut semis = i32::from(n.key) - 36 + shift;
                    if semis < -12 || semis > 24 {
                        clamped += 1;
                        semis = semis.clamp(-12, 24);
                    }
                    let (note, up, down) = if semis >= 0 && semis <= 12 {
                        (semis as u8, 0, 0)
                    } else if semis > 12 {
                        ((semis - 12) as u8, 1, 0)
                    } else {
                        ((semis + 12) as u8, 0, 1)
                    };
                    pat[at + STEP_NOTE] = note;
                    pat[at + STEP_ACCENT] = u8::from(n.velocity >= 100);
                    pat[at + STEP_UP] = up;
                    pat[at + STEP_DOWN] = down;
                    pat[at + STEP_REST] = 0;
                    prev = Some((note, up, down));
                }
                None => {
                    pat[at + STEP_REST] = 1;
                    if let Some((note, up, down)) = prev {
                        pat[at + STEP_NOTE] = note;
                        pat[at + STEP_UP] = up;
                        pat[at + STEP_DOWN] = down;
                    }
                }
            }
        }
        // A slide on the step whose note the next note overlaps (legato); a rest step
        // never slides.
        for s in 0..steps as usize - 1 {
            if let (Some(a), Some(b)) = (step_note[s], step_note[s + 1]) {
                if b.start < a.end {
                    pat[2 + 6 * s + STEP_SLIDE] = 1;
                }
            }
        }
        out.push(pat);
    }
    (out, clamped)
}

/// A drum part's notes as drum patterns of one machine, one per bar: the GM map of the
/// machine, accent at velocity 100 on the 808, the 909's velocity bands on the 909 and
/// the sampler. On the 909 and the sampler the hi-hats exclude each other on a step, as
/// the panel does: the later note wins.
pub fn drums_to_machine(
    notes: &[Note],
    ppq: u16,
    numer: u8,
    denom: u8,
    machine_909: bool,
) -> Vec<[u8; LEN_DRUM]> {
    let steps = steps_per_bar(numer, denom);
    let tps = ticks_per_step(ppq);
    let bt = bar_ticks(ppq, numer, denom);
    let refs: Vec<&Note> = notes.iter().collect();
    let bars = split_bars(&refs, ppq, numer, denom);
    let mut out = Vec::new();
    for (bi, bar) in bars.iter().enumerate() {
        let mut pat = [0u8; LEN_DRUM];
        pat[1] = steps;
        let bar_start = (bi as u32) * bt + refs.iter().map(|n| n.start).min().unwrap_or(0)
            / bt
            * bt;
        // (step, tick, column, value, ac): the later hi-hat note wins its step.
        let mut hits: Vec<(usize, u32, usize, u8, u8)> = Vec::new();
        for n in bar {
            let col = if machine_909 {
                col_909(n.key)
            } else {
                col_808(n.key)
            };
            let Some(col) = col else { continue };
            let rel = n.start.saturating_sub(bar_start);
            let s = ((rel + tps / 2) / tps).min(u32::from(steps) - 1) as usize;
            let (value, ac) = if machine_909 {
                velocity_band_909(n.velocity)
            } else {
                (1, u8::from(n.velocity >= 100))
            };
            if machine_909 && (col == 8 || col == 9) {
                hits.retain(|h| !(h.0 == s && (h.2 == 8 || h.2 == 9)));
            }
            hits.push((s, n.start, col, value, ac));
        }
        for (s, _, col, value, ac) in hits {
            let at = 2 + 12 * s;
            pat[at + col] = value;
            if ac != 0 {
                pat[at + COL_AC] = ac;
            }
        }
        out.push(pat);
    }
    out
}

/// A device a smart import can write to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Tb3031,
    Tb3032,
    Tr808,
    Tr909,
    Sampler,
}

impl Device {
    /// The MIDI channel of the device (0-based), `docs/midi.md` 5.1 + the sampler's 5.
    pub fn channel(self) -> u8 {
        match self {
            Device::Tb3031 => 0,
            Device::Tb3032 => 1,
            Device::Tr808 => 2,
            Device::Tr909 => 3,
            Device::Sampler => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Device::Tb3031 => "303-1",
            Device::Tb3032 => "303-2",
            Device::Tr808 => "808",
            Device::Tr909 => "909",
            Device::Sampler => "sampler",
        }
    }
}

/// One pattern a smart import writes: the device, the pattern slot (0..31) and the
/// pattern's bytes.
#[derive(Clone, Debug)]
pub struct Write {
    pub device: Device,
    pub pattern: u8,
    pub bytes: Vec<u8>,
}

/// A part placed by a smart import: what it is, where it went, and how many bars.
#[derive(Clone, Debug)]
pub struct PlacedPart {
    pub kind: PartKind,
    pub certain: bool,
    pub reason: String,
    pub name: String,
    pub device: Device,
    pub first_pattern: u8,
    pub bars: usize,
}

/// The result of a smart import: the key and mode, the tempo, every part placed, the
/// pattern writes the UI applies, and what did not fit (nothing is dropped silently).
#[derive(Clone, Debug)]
pub struct ImportResult {
    pub key_mode: KeyMode,
    pub bpm: f32,
    pub parts: Vec<PlacedPart>,
    pub writes: Vec<Write>,
    pub dropped: Vec<String>,
    pub empty_tracks: usize,
}

/// The smart import: read the file, classify its parts, detect its key and mode, and
/// distribute the parts over the devices — melodies to the 303s (lead first, then bass;
/// further parts become extra patterns in the 303 banks), drums to the 808, the 909 and
/// the sampler. Patterns fill consecutive slots from `start_pattern` (0..31); a part
/// that would pass slot 31 is recorded in `dropped`, never cut silently.
pub fn import(bytes: &[u8], name: &str, start_pattern: u8) -> Result<ImportResult, String> {
    let smf = parse(bytes)?;
    let (numer, denom) = time_sig_of(&smf).unwrap_or((4, 4));
    let bpm = match tempo_of(&smf) {
        Some(us) => bpm_of_tempo(us),
        None => bpm_from_name(name).unwrap_or(120.0),
    };
    let parts = parts_of(&smf);
    let empty_tracks = smf
        .tracks
        .iter()
        .filter(|t| notes_of(t).is_empty())
        .count();
    let melodic: Vec<&Note> = parts
        .iter()
        .filter(|p| p.kind != PartKind::Drums)
        .flat_map(|p| &p.notes)
        .collect();
    let key_mode = detect_key_mode(&smf, &melodic.iter().copied().copied().collect::<Vec<_>>());
    let mut result = ImportResult {
        key_mode,
        bpm,
        parts: Vec::new(),
        writes: Vec::new(),
        dropped: Vec::new(),
        empty_tracks,
    };
    let mut next: [u8; 5] = [start_pattern; 5];
    let dev_idx = |d: Device| d as usize;
    let mut melodic_parts: Vec<&Part> = parts
        .iter()
        .filter(|p| p.kind != PartKind::Drums)
        .collect();
    melodic_parts.sort_by_key(|p| (p.kind.priority(), p.track));
    let mut drum_parts: Vec<&Part> = parts
        .iter()
        .filter(|p| p.kind == PartKind::Drums)
        .collect();
    drum_parts.sort_by_key(|p| p.track);
    // The two main melodic parts take the two 303s; the rest become extra patterns in
    // the 303 banks, 303-1's slots first.
    for (i, part) in melodic_parts.iter().enumerate() {
        let (patterns, clamped) =
            melodic_to_303(&part.notes, smf.ppq, numer, denom);
        let device = if i == 0 {
            Device::Tb3031
        } else if i == 1 {
            Device::Tb3032
        } else {
            Device::Tb3031
        };
        let first = next[dev_idx(device)];
        let mut written = 0;
        for pat in &patterns {
            let slot = next[dev_idx(device)];
            if slot > 31 {
                result.dropped.push(format!(
                    "{}: compasso {} não cabe no banco da {}",
                    part.name,
                    written + 1,
                    device.label()
                ));
                continue;
            }
            result.writes.push(Write {
                device,
                pattern: slot,
                bytes: pat.to_vec(),
            });
            next[dev_idx(device)] += 1;
            written += 1;
        }
        if clamped > 0 {
            result.dropped.push(format!(
                "{}: {clamped} notas fora do alcance da 303, cortadas para o limite",
                part.name
            ));
        }
        result.parts.push(PlacedPart {
            kind: part.kind,
            certain: part.certain,
            reason: part.reason.clone(),
            name: part.name.clone(),
            device,
            first_pattern: first,
            bars: patterns.len(),
        });
    }
    // One drum part feeds the 808, the 909 and the sampler, each with its own map; the
    // three advance through the slots together.
    for part in drum_parts {
        let p808 = drums_to_machine(&part.notes, smf.ppq, numer, denom, false);
        let p909 = drums_to_machine(&part.notes, smf.ppq, numer, denom, true);
        let first = next[dev_idx(Device::Tr808)];
        let mut written = 0;
        for (b, (a, c)) in p808.iter().zip(p909.iter()).enumerate() {
            let _ = b;
            let slot = next[dev_idx(Device::Tr808)];
            if slot > 31 {
                result.dropped.push(format!(
                    "{}: compasso {} não cabe no banco da bateria",
                    part.name,
                    written + 1
                ));
                continue;
            }
            for (device, pat) in [
                (Device::Tr808, a.as_slice()),
                (Device::Tr909, c.as_slice()),
                (Device::Sampler, c.as_slice()),
            ] {
                result.writes.push(Write {
                    device,
                    pattern: slot,
                    bytes: pat.to_vec(),
                });
            }
            next[dev_idx(Device::Tr808)] += 1;
            next[dev_idx(Device::Tr909)] += 1;
            next[dev_idx(Device::Sampler)] += 1;
            written += 1;
        }
        result.parts.push(PlacedPart {
            kind: PartKind::Drums,
            certain: part.certain,
            reason: part.reason.clone(),
            name: part.name.clone(),
            device: Device::Tr808,
            first_pattern: first,
            bars: p808.len(),
        });
    }
    Ok(result)
}

/// A BPM read from a file name (`160BPM`, `120bpm`), if it carries one.
fn bpm_from_name(name: &str) -> Option<f32> {
    let lower = name.to_lowercase();
    let at = lower.find("bpm")?;
    let digits: String = lower[..at]
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse::<f32>().ok()
}

/// The values the export takes from the controls besides the pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportControls {
    /// The shuffle amount (song msg 35 id 20, 0..127).
    pub shuffle: u8,
    /// The 808's shared-slot switches in the order LT/LC, MT/MC, HT/HC, RS/CL, CP/MA:
    /// `true` is the tom, rim shot or clap.
    pub switches_808: [bool; 5],
}

impl Default for ExportControls {
    fn default() -> Self {
        ExportControls {
            shuffle: 0,
            switches_808: [true; 5],
        }
    }
}

/// The export velocities (`docs/midi.md` 5.6).
pub const VEL_NORMAL: u8 = 80;
pub const VEL_ACCENT: u8 = 127;
/// The 909's, by flam (values 1 and 2, then 3 and 4), then low and high, each without
/// and with AC.
pub const VEL_909: [[[u8; 2]; 2]; 2] = [[[40, 104], [80, 127]], [[4, 98], [52, 114]]];

/// The 303's key of pattern note 0 (C) with no Up or Down (`docs/midi.md` 5.3).
pub const TB303_C: i32 = 36;

/// The steps a pattern plays: its length byte, 1..16.
fn pattern_steps(pattern: &[u8]) -> u32 {
    pattern.get(1).copied().unwrap_or(16).clamp(1, 16) as u32
}

/// The ticks a shuffled step moves: `shuffle / 6` when the pattern's Shuffle is on.
fn shift(pattern: &[u8], c: &ExportControls) -> u32 {
    if pattern.first().copied().unwrap_or(0) != 0 {
        c.shuffle as u32 / 6
    } else {
        0
    }
}

fn step_on(k: u32, s: u32) -> u32 {
    STEP_TICKS * k + if k % 2 == 1 { s } else { 0 }
}

fn gate_off(k: u32, s: u32) -> u32 {
    STEP_TICKS * k + GATE_TICKS + s
}

fn step_bytes<const N: usize>(pattern: &[u8], k: u32) -> [u8; N] {
    let at = 2 + N * k as usize;
    std::array::from_fn(|i| pattern.get(at + i).copied().unwrap_or(0))
}

/// A 303 pattern's notes, in 192-PPQ ticks (`docs/midi.md` 5.6): the gate opens at a
/// played step and closes 24 ticks later unless the step slides; a step after a sliding
/// one is legato; a rest after a slide keeps the pitch. The channel is the caller's.
pub fn pattern_303_to_notes(pattern: &[u8], c: &ExportControls) -> Vec<Note> {
    let s = shift(pattern, c);
    let len = STEP_TICKS * pattern_steps(pattern);
    let mut out: Vec<(Note, bool)> = Vec::new();
    let mut sounding: Option<usize> = None;
    let mut slide = false;
    for k in 0..pattern_steps(pattern) {
        let [note, step_slide, accent, up, down, rest] = step_bytes::<6>(pattern, k);
        let semis = (note as i32 + 12 * up as i32 - 12 * down as i32) as i16 as i32;
        let key = TB303_C + semis;
        let valid = (0..=127).contains(&key);
        let key = key.clamp(0, 127) as u8;
        let velocity = if accent != 0 { VEL_ACCENT } else { VEL_NORMAL };
        let on = step_on(k, s);
        match sounding {
            Some(i) if slide => {
                if out[i].0.key != key || out[i].1 != valid {
                    out[i].0.end = on + OVERLAP_TICKS;
                    out.push((
                        Note {
                            start: on,
                            end: len,
                            key,
                            velocity,
                            channel: 0,
                        },
                        valid,
                    ));
                    sounding = Some(out.len() - 1);
                }
            }
            _ => {
                if let Some(i) = sounding {
                    out[i].0.end = on;
                }
                sounding = None;
                if rest == 0 {
                    out.push((
                        Note {
                            start: on,
                            end: len,
                            key,
                            velocity,
                            channel: 0,
                        },
                        valid,
                    ));
                    sounding = Some(out.len() - 1);
                }
            }
        }
        slide = step_slide != 0;
        if !slide && let Some(i) = sounding.take() {
            out[i].0.end = gate_off(k, s).min(len);
        }
    }
    out.into_iter().filter(|n| n.1).map(|n| n.0).collect()
}

/// A drum machine's pattern notes, in 192-PPQ ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrumMachine {
    Tr808,
    Tr909,
}

fn key_808(i: usize, c: &ExportControls) -> Option<u8> {
    let sw = |n: usize, first: u8, second: u8| if c.switches_808[n] { first } else { second };
    Some(match i {
        1 => 36,
        2 => 38,
        3 => sw(0, 43, 64),
        4 => sw(1, 47, 63),
        5 => sw(2, 50, 62),
        6 => sw(3, 37, 75),
        7 => sw(4, 39, 70),
        8 => 56,
        9 => 49,
        10 => 46,
        11 => 42,
        _ => return None,
    })
}

fn key_909(i: usize) -> Option<u8> {
    Some(match i {
        1 => 36,
        2 => 38,
        3 => 43,
        4 => 47,
        5 => 50,
        6 => 37,
        7 => 39,
        8 => 42,
        9 => 46,
        10 => 49,
        11 => 51,
        _ => return None,
    })
}

pub fn pattern_drums_to_notes(
    machine: DrumMachine,
    pattern: &[u8],
    c: &ExportControls,
) -> Vec<Note> {
    let s = shift(pattern, c);
    let mut out = Vec::new();
    for k in 0..pattern_steps(pattern) {
        let row = step_bytes::<12>(pattern, k);
        let start = step_on(k, s);
        for (i, &v) in row.iter().enumerate().skip(1) {
            if v == 0 {
                continue;
            }
            let (key, velocity) = match machine {
                DrumMachine::Tr808 => {
                    let Some(key) = key_808(i, c) else { continue };
                    (key, if row[COL_AC] != 0 { VEL_ACCENT } else { VEL_NORMAL })
                }
                DrumMachine::Tr909 => {
                    let Some(key) = key_909(i) else { continue };
                    let high = !matches!(v, 1 | 3);
                    let flam = matches!(v, 3 | 4);
                    (
                        key,
                        VEL_909[flam as usize][high as usize][(row[COL_AC] != 0) as usize],
                    )
                }
            };
            out.push(Note {
                start,
                end: start + DRUM_TICKS,
                key,
                velocity,
                channel: 0,
            });
        }
    }
    out
}

/// A pattern's notes as a Standard MIDI File on `channel` (0-based), named `name`
/// (`docs/midi.md` 5.6): the 303's notes follow its gate, the drums write one hit per
/// step, the shuffle is baked in.
pub fn export_pattern(
    device: Device,
    pattern: &[u8],
    name: &str,
    c: &ExportControls,
) -> Vec<u8> {
    let (notes, channel) = match device {
        Device::Tb3031 | Device::Tb3032 => (
            pattern_303_to_notes(pattern, c),
            device.channel(),
        ),
        Device::Tr808 => (
            pattern_drums_to_notes(DrumMachine::Tr808, pattern, c),
            device.channel(),
        ),
        Device::Tr909 | Device::Sampler => (
            pattern_drums_to_notes(DrumMachine::Tr909, pattern, c),
            device.channel(),
        ),
    };
    let length = STEP_TICKS * pattern_steps(pattern);
    write_smf(channel, name, &notes, length)
}
