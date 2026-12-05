//! The RBS 4.2 song file format (see `docs/RBS42.txt`): reader and writer.
//!
//! The model mirrors `tools/rbs.py`. The field meanings follow `docs/song_load.md` section 10
//! (the errata of RBS42.txt): a TRAK position is in 32nd notes (engine tick = position * 24),
//! 303 step flag bit 4 set means rest, delay mode 0 is triplets, PCF ids are 1..4, comp id 1 is
//! the master, USRI is 712 bytes.
//!
//! Bytes the model does not name (reserved bytes, the USRI tail, junk after a string's
//! terminator, the version signature) are carried in each chunk's private raw copy and written
//! back as read, so `Song::parse` followed by `Song::write` reproduces the input exactly. A field
//! is rewritten only when its value differs from what the raw bytes decode to. Unknown chunks
//! directly under the `RB40` catalog are kept and written back at the same position.
//!
//! # Round trip and leniency
//!
//! The reader is lenient on purpose, because user files will be rendered: RB40 items in any order
//! (RBS42.txt line 78: the order at RB40 level is not fixed), non-minimal (non-canonical) delta
//! encodings, a TRAK with zero events or a first event after position 0, and bytes after the last
//! event of a TRAK (kept in the model). The writer is canonical by design: the RB40 order is HEAD,
//! GLOB, USRI, DEVL, TRKL, deltas are minimal. So `write(parse(x)) == x` byte for byte for
//! canonical files (all shipped and corpus songs are), and any other file is normalized: it
//! re-parses to the same model but its bytes change. Unknown chunks inside DEVL or TRKL are an
//! error (RBS42.txt fixes their order); unknown chunks directly under RB40 are kept.
//!
//! # Field meanings
//!
//! Delay `mode` (`DELAY_PARAMS[2]`): 0 = triplets (1/3 beat), 1 = sixteenths (1/4 beat). TB-303
//! `waveform`: 0 = saw, 1 = square. PCF `mode`: 0 = bandpass, 1 = lowpass. Mixer `comp_id`: 0 off,
//! 1 master, 2..5 = 303 #1, 303 #2, 808, 909. Mixer `pcf_id`: 0 off, 1..4 = 303 #1, 303 #2, 808,
//! 909. Mixer track controllers 6.. are `<channel>_<level|pan|delay_send|dist>` at 6 + 6 * channel
//! + k (so the 909 delay send and dist are 0x1A, 0x1B).

use std::fmt;

pub mod json;
pub mod rb1x;

/// Names of the nine TRAK tracks, in file order.
pub const TRACK_NAMES: [&str; 9] = [
    "mixer", "tb303_1", "tb303_2", "tr808", "tr909", "delay", "dist", "pcf", "comp",
];
/// Names of the four mixer channels (index 0..3).
pub const CHANNELS: [&str; 4] = ["tb303_1", "tb303_2", "tr808", "tr909"];

pub const DELAY_PARAMS: [&str; 5] = ["enabled", "steps", "mode", "feedback", "pan"];
pub const PCF_PARAMS: [&str; 7] = [
    "enabled",
    "frequency",
    "resonance",
    "amount",
    "wave",
    "decay",
    "mode",
];
pub const DIST_PARAMS: [&str; 3] = ["enabled", "amount", "shape"];
pub const COMP_PARAMS: [&str; 3] = ["enabled", "amount", "threshold"];
pub const TB303_PARAMS: [&str; 9] = [
    "enabled",
    "pattern",
    "tune",
    "cutoff",
    "resonance",
    "env_mod",
    "decay",
    "accent",
    "waveform",
];
pub const TR808_PARAMS: [&str; 29] = [
    "enabled",
    "pattern",
    "accent_level",
    "bass_level",
    "bass_tone",
    "bass_decay",
    "snare_level",
    "snare_tone",
    "snare_snappy",
    "low_tom_level",
    "low_tom_tuning",
    "low_tom_selector",
    "mid_tom_level",
    "mid_tom_tuning",
    "mid_tom_selector",
    "hi_tom_level",
    "hi_tom_tuning",
    "hi_tom_selector",
    "rim_shot_level",
    "rim_shot_selector",
    "clap_level",
    "clap_selector",
    "cow_bell_level",
    "cymbal_level",
    "cymbal_tone",
    "cymbal_decay",
    "open_hihat_level",
    "open_hihat_decay",
    "closed_hihat_level",
];
pub const TR909_PARAMS: [&str; 30] = [
    "enabled",
    "pattern",
    "accent_level",
    "bass_level",
    "bass_tune",
    "bass_attack",
    "bass_decay",
    "snare_level",
    "snare_tune",
    "snare_tone",
    "snare_snappy",
    "low_tom_level",
    "low_tom_tune",
    "low_tom_decay",
    "mid_tom_level",
    "mid_tom_tune",
    "mid_tom_decay",
    "hi_tom_level",
    "hi_tom_tune",
    "hi_tom_decay",
    "rim_shot_level",
    "clap_level",
    "hihat_level",
    "closed_hihat_decay",
    "open_hihat_decay",
    "crash_level",
    "crash_tune",
    "ride_level",
    "ride_tune",
    "flam_interval",
];
/// Step columns of the 808 patterns, in file order (0 off, 1 on).
pub const TR808_COLUMNS: [&str; 12] = [
    "accent",
    "bass",
    "snare",
    "low_tom",
    "mid_tom",
    "hi_tom",
    "rim_shot",
    "clap",
    "cow_bell",
    "cymbal",
    "open_hihat",
    "closed_hihat",
];
/// Step columns of the 909 patterns, in file order (0 off, 1 on, 2 accent, 3 flam).
pub const TR909_COLUMNS: [&str; 12] = [
    "accent",
    "bass",
    "snare",
    "low_tom",
    "mid_tom",
    "hi_tom",
    "rim_shot",
    "clap",
    "closed_hihat",
    "open_hihat",
    "crash",
    "ride",
];

/// A malformed input or an unwritable model: the chunk, the absolute file offset, the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub chunk: String,
    pub offset: usize,
    pub msg: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "chunk {} at offset {}: {}",
            self.chunk, self.offset, self.msg
        )
    }
}

impl std::error::Error for Error {}

fn err<T>(chunk: &str, offset: usize, msg: impl Into<String>) -> Result<T, Error> {
    Err(Error {
        chunk: chunk.trim_end().to_string(),
        offset,
        msg: msg.into(),
    })
}

/// A tag for messages: trailing spaces trimmed, non-printable bytes escaped.
fn tag_str(tag: &[u8; 4]) -> String {
    let n = tag.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    tag[..n]
        .iter()
        .flat_map(|&c| std::ascii::escape_default(c))
        .map(char::from)
        .collect()
}

// ------------------------------------------------------------------ IFF helpers

struct RawChunk<'a> {
    tag: [u8; 4],
    /// Absolute file offset of the chunk body.
    start: usize,
    body: &'a [u8],
}

/// Splits `data[pos..end]` into chunks. `parent` names the container for errors.
fn read_chunks<'a>(
    data: &'a [u8],
    mut pos: usize,
    end: usize,
    parent: &str,
) -> Result<Vec<RawChunk<'a>>, Error> {
    let mut out = Vec::new();
    while pos < end {
        if pos + 8 > end {
            return err(parent, pos, "truncated chunk header");
        }
        let tag: [u8; 4] = data[pos..pos + 4].try_into().unwrap();
        let size = u32::from_be_bytes(data[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let start = pos + 8;
        if start.checked_add(size).is_none_or(|e| e > end) {
            return err(
                &tag_str(&tag),
                pos,
                format!("chunk of {size} bytes overruns its parent"),
            );
        }
        out.push(RawChunk {
            tag,
            start,
            body: &data[start..start + size],
        });
        pos = start + size;
        if size & 1 == 1 {
            if pos >= end {
                return err(&tag_str(&tag), pos, "missing pad byte");
            }
            if data[pos] != 0 {
                return err(&tag_str(&tag), pos, "nonzero pad byte");
            }
            pos += 1;
        }
    }
    Ok(out)
}

fn chunk(tag: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(body.len() + 9);
    v.extend_from_slice(tag);
    v.extend_from_slice(&(body.len() as u32).to_be_bytes());
    v.extend_from_slice(body);
    if body.len() & 1 == 1 {
        v.push(0);
    }
    v
}

fn cat(kind: &[u8; 4], children: &[Vec<u8>]) -> Vec<u8> {
    let mut body = kind.to_vec();
    for c in children {
        body.extend_from_slice(c);
    }
    chunk(b"CAT ", &body)
}

// ------------------------------------------------------------- field handling

fn get_u32(raw: &[u8], off: usize) -> u32 {
    u32::from_be_bytes(raw[off..off + 4].try_into().unwrap())
}

fn get_z(raw: &[u8], off: usize, size: usize) -> String {
    let b = &raw[off..off + size];
    let n = b.iter().position(|&c| c == 0).unwrap_or(size);
    b[..n].iter().map(|&c| c as char).collect() // latin-1
}

fn put_z(raw: &mut [u8], off: usize, size: usize, s: &str, chunk: &str) -> Result<(), Error> {
    if get_z(raw, off, size) == s {
        return Ok(());
    }
    let mut b = Vec::new();
    for c in s.chars() {
        match u8::try_from(c as u32) {
            Ok(x) => b.push(x),
            Err(_) => return err(chunk, 0, format!("string {s:?} is not latin-1")),
        }
    }
    if b.len() > size - 1 {
        return err(chunk, 0, format!("string {s:?} longer than {}", size - 1));
    }
    b.resize(size, 0);
    raw[off..off + size].copy_from_slice(&b);
    Ok(())
}

/// The raw bytes of a chunk, or a zeroed chunk of `size` for a model built from scratch.
fn raw_or(raw: &[u8], size: usize) -> Vec<u8> {
    if raw.is_empty() {
        vec![0; size]
    } else {
        raw.to_vec()
    }
}

fn check_size(name: &str, start: usize, body: &[u8], want: usize) -> Result<(), Error> {
    if body.len() != want {
        return err(
            name,
            start - 8,
            format!("size {} but {} expected", body.len(), want),
        );
    }
    Ok(())
}

// --------------------------------------------------------------------- chunks

#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    pub major: u8,
    pub minor: u8,
    /// HEAD byte 7. Rebirth.exe compares the whole version (major, minor, revision): its "4.0"
    /// and "4.1" paths need exactly revision 0 (docs/song_load.md section 2).
    pub revision: u8,
    pub copyright: String,
    raw: Vec<u8>,
}

impl Head {
    pub const SIZE: usize = 256;

    pub fn version(&self) -> String {
        format!("{}.{}", self.major, self.minor)
    }

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        check_size("HEAD", c.start, c.body, Self::SIZE)?;
        let raw = c.body;
        Ok(Head {
            major: raw[5],
            minor: raw[6],
            revision: raw[7],
            copyright: get_z(raw, 9, 129),
            raw: raw.to_vec(),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut raw = if self.raw.is_empty() {
            let mut v = vec![0x5b, 0x54, 0x5b, 0x54, 0xbc, 4, 2, 0, 0];
            v.resize(Self::SIZE, 0);
            v
        } else {
            self.raw.clone()
        };
        raw[5] = self.major;
        raw[6] = self.minor;
        raw[7] = self.revision;
        put_z(&mut raw, 9, 129, &self.copyright, "HEAD")?;
        Ok(raw)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Glob {
    /// 0 pattern mode, 1 song mode.
    pub song_mode: u8,
    pub loop_on: u8,
    /// BPM * 1000.
    pub tempo: u32,
    /// Bar * 768.
    pub loop_start: u32,
    pub loop_end: u32,
    pub shuffle: u8,
    pub mod_name: String,
    pub mod_ftp: String,
    pub mod_www: String,
    /// 0 ReBirth 2.0 sound, 1 vintage sound.
    pub vintage: u8,
    raw: Vec<u8>,
}

impl Glob {
    pub const SIZE: usize = 512;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        check_size("GLOB", c.start, c.body, Self::SIZE)?;
        let r = c.body;
        Ok(Glob {
            song_mode: r[0],
            loop_on: r[1],
            tempo: get_u32(r, 2),
            loop_start: get_u32(r, 6),
            loop_end: get_u32(r, 10),
            shuffle: r[14],
            mod_name: get_z(r, 15, 65),
            mod_ftp: get_z(r, 80, 201),
            mod_www: get_z(r, 281, 201),
            vintage: r[482],
            raw: r.to_vec(),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut r = raw_or(&self.raw, Self::SIZE);
        r[0] = self.song_mode;
        r[1] = self.loop_on;
        r[2..6].copy_from_slice(&self.tempo.to_be_bytes());
        r[6..10].copy_from_slice(&self.loop_start.to_be_bytes());
        r[10..14].copy_from_slice(&self.loop_end.to_be_bytes());
        r[14] = self.shuffle;
        put_z(&mut r, 15, 65, &self.mod_name, "GLOB")?;
        put_z(&mut r, 80, 201, &self.mod_ftp, "GLOB")?;
        put_z(&mut r, 281, 201, &self.mod_www, "GLOB")?;
        r[482] = self.vintage;
        Ok(r)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Usri {
    pub window_title: String,
    /// 0x0d is a newline.
    pub text: String,
    pub web_page: String,
    pub show_on_open: u8,
    /// Real files hold 712 bytes (RBS42.txt says 512); bytes 544.. are junk the engine ignores.
    raw: Vec<u8>,
}

impl Usri {
    pub const SIZE: usize = 712;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        check_size("USRI", c.start, c.body, Self::SIZE)?;
        let r = c.body;
        Ok(Usri {
            window_title: get_z(r, 0, 41),
            text: get_z(r, 41, 401),
            web_page: get_z(r, 442, 101),
            show_on_open: r[543],
            raw: r.to_vec(),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut r = raw_or(&self.raw, Self::SIZE);
        put_z(&mut r, 0, 41, &self.window_title, "USRI")?;
        put_z(&mut r, 41, 401, &self.text, "USRI")?;
        put_z(&mut r, 442, 101, &self.web_page, "USRI")?;
        r[543] = self.show_on_open;
        Ok(r)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MixChannel {
    pub enabled: u8,
    pub level: u8,
    pub pan: u8,
    pub delay_send: u8,
    /// Distortion insert on/off.
    pub dist: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mixer {
    pub master: u8,
    /// 0 off, 1 master, 2..5 = channel 0..3.
    pub comp_id: u8,
    /// 0 off, 1..4 = channel 0..3.
    pub pcf_id: u8,
    pub channels: [MixChannel; 4],
    raw: Vec<u8>,
}

impl Mixer {
    pub const SIZE: usize = 64;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        check_size("MIXR", c.start, c.body, Self::SIZE)?;
        let r = c.body;
        let ch = |i: usize| {
            let o = 16 + 12 * i;
            MixChannel {
                enabled: r[o],
                level: r[o + 1],
                pan: r[o + 2],
                delay_send: r[o + 3],
                dist: r[o + 4],
            }
        };
        Ok(Mixer {
            master: r[0],
            comp_id: r[1],
            pcf_id: r[2],
            channels: [ch(0), ch(1), ch(2), ch(3)],
            raw: r.to_vec(),
        })
    }

    /// The 64-byte MIXR body as it is written. A version 4.0 file stores 7-byte channels at the
    /// same offsets (16 + 12 * channel), whose bytes 5 and 6 (PCF and compressor flags) only
    /// this gives access to (docs/song_load.md section 4.1).
    pub fn bytes(&self) -> Vec<u8> {
        self.build()
    }

    fn build(&self) -> Vec<u8> {
        let mut r = raw_or(&self.raw, Self::SIZE);
        r[0] = self.master;
        r[1] = self.comp_id;
        r[2] = self.pcf_id;
        for (i, c) in self.channels.iter().enumerate() {
            let o = 16 + 12 * i;
            r[o..o + 5].copy_from_slice(&[c.enabled, c.level, c.pan, c.delay_send, c.dist]);
        }
        r
    }
}

/// A plain parameter chunk (DELY, PCF, DIST, COMP): one byte per parameter, in the order of the
/// matching `*_PARAMS` name table.
#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    pub values: Vec<u8>,
    raw: Vec<u8>,
}

impl Params {
    fn parse(name: &str, c: &RawChunk, size: usize, count: usize) -> Result<Self, Error> {
        check_size(name, c.start, c.body, size)?;
        Ok(Params {
            values: c.body[..count].to_vec(),
            raw: c.body.to_vec(),
        })
    }

    fn build(&self, name: &str, size: usize, count: usize) -> Result<Vec<u8>, Error> {
        if self.values.len() != count {
            return err(
                name,
                0,
                format!("{} values but {count} expected", self.values.len()),
            );
        }
        let mut r = raw_or(&self.raw, size);
        r[..count].copy_from_slice(&self.values);
        Ok(r)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step303 {
    /// 0..12.
    pub note: u8,
    /// Flags bit 0.
    pub slide: u8,
    /// Bit 1.
    pub accent: u8,
    /// Bit 2 (transpose up).
    pub up: u8,
    /// Bit 3 (transpose down).
    pub down: u8,
    /// Bit 4: SET = rest (docs/song_load.md 4.6).
    pub rest: u8,
    /// Bits 5..7, unused by the original.
    pub flags_hi: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern303 {
    pub shuffle: u8,
    pub length: u8,
    pub steps: [Step303; 16],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tb303 {
    /// Indexed as `TB303_PARAMS`.
    pub params: [u8; 9],
    pub patterns: Vec<Pattern303>,
    raw: Vec<u8>,
}

impl Tb303 {
    pub const SIZE: usize = 1097;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        check_size("303 ", c.start, c.body, Self::SIZE)?;
        let r = c.body;
        let patterns = (0..32)
            .map(|p| {
                let o = 9 + 34 * p;
                let steps = std::array::from_fn(|s| {
                    let (note, fl) = (r[o + 2 + 2 * s], r[o + 3 + 2 * s]);
                    Step303 {
                        note,
                        slide: fl & 1,
                        accent: fl >> 1 & 1,
                        up: fl >> 2 & 1,
                        down: fl >> 3 & 1,
                        rest: fl >> 4 & 1,
                        flags_hi: fl >> 5,
                    }
                });
                Pattern303 {
                    shuffle: r[o],
                    length: r[o + 1],
                    steps,
                }
            })
            .collect();
        Ok(Tb303 {
            params: r[..9].try_into().unwrap(),
            patterns,
            raw: r.to_vec(),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        if self.patterns.len() != 32 {
            return err("303 ", 0, "must hold exactly 32 patterns");
        }
        let mut r = raw_or(&self.raw, Self::SIZE);
        r[..9].copy_from_slice(&self.params);
        for (p, pat) in self.patterns.iter().enumerate() {
            let o = 9 + 34 * p;
            r[o] = pat.shuffle;
            r[o + 1] = pat.length;
            for (s, st) in pat.steps.iter().enumerate() {
                if st.flags_hi > 7 {
                    return err("303 ", 0, "flags_hi above 7");
                }
                r[o + 2 + 2 * s] = st.note;
                r[o + 3 + 2 * s] = st.slide
                    | st.accent << 1
                    | st.up << 2
                    | st.down << 3
                    | st.rest << 4
                    | st.flags_hi << 5;
            }
        }
        Ok(r)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PatternDrum {
    pub shuffle: u8,
    pub length: u8,
    /// `steps[s][i]`, i over `TR808_COLUMNS` / `TR909_COLUMNS`.
    pub steps: [[u8; 12]; 16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrumKind {
    Tr808,
    Tr909,
}

impl DrumKind {
    pub fn size(self) -> usize {
        match self {
            DrumKind::Tr808 => 6238,
            DrumKind::Tr909 => 6239,
        }
    }
    fn base(self) -> usize {
        match self {
            DrumKind::Tr808 => 30,
            DrumKind::Tr909 => 31,
        }
    }
    fn count(self) -> usize {
        match self {
            DrumKind::Tr808 => TR808_PARAMS.len(),
            DrumKind::Tr909 => TR909_PARAMS.len(),
        }
    }
    fn name(self) -> &'static str {
        match self {
            DrumKind::Tr808 => "808 ",
            DrumKind::Tr909 => "909 ",
        }
    }
}

/// TR-808 (6238 bytes) or TR-909 (6239 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct Drums {
    pub kind: DrumKind,
    /// Indexed as `TR808_PARAMS` / `TR909_PARAMS`.
    pub params: Vec<u8>,
    pub patterns: Vec<PatternDrum>,
    raw: Vec<u8>,
}

impl Drums {
    fn parse(kind: DrumKind, c: &RawChunk) -> Result<Self, Error> {
        check_size(kind.name(), c.start, c.body, kind.size())?;
        let r = c.body;
        let patterns = (0..32)
            .map(|p| {
                let o = kind.base() + 194 * p;
                let steps =
                    std::array::from_fn(|s| r[o + 2 + 12 * s..o + 14 + 12 * s].try_into().unwrap());
                PatternDrum {
                    shuffle: r[o],
                    length: r[o + 1],
                    steps,
                }
            })
            .collect();
        Ok(Drums {
            kind,
            params: r[..kind.count()].to_vec(),
            patterns,
            raw: r.to_vec(),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let name = self.kind.name();
        if self.patterns.len() != 32 {
            return err(name, 0, "must hold exactly 32 patterns");
        }
        if self.params.len() != self.kind.count() {
            return err(name, 0, "wrong parameter count");
        }
        let mut r = raw_or(&self.raw, self.kind.size());
        r[..self.params.len()].copy_from_slice(&self.params);
        for (p, pat) in self.patterns.iter().enumerate() {
            let o = self.kind.base() + 194 * p;
            r[o] = pat.shuffle;
            r[o + 1] = pat.length;
            for (s, st) in pat.steps.iter().enumerate() {
                r[o + 2 + 12 * s..o + 14 + 12 * s].copy_from_slice(st);
            }
        }
        Ok(r)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Absolute, in 32nd notes (32 per bar); engine tick = pos * 24.
    pub pos: u32,
    pub ctrl: u8,
    pub value: u8,
}

/// Encodes a delta in the fewest 7-bit groups: up to 4 bytes as RBS42.txt, 5 for a delta of
/// 2^28 or more (which only a file with such a delta gives, see [`decode_delta`]).
fn encode_delta(v: u32, out: &mut Vec<u8>) -> Result<(), Error> {
    let mut groups = vec![(v & 0x7f) as u8];
    let mut v = v >> 7;
    while v != 0 {
        groups.push(0x80 | (v & 0x7f) as u8);
        v >>= 7;
    }
    out.extend(groups.iter().rev());
    Ok(())
}

/// Decodes a delta; returns the value and the next index. RBS42.txt's ReadDeltaPos allows 4
/// bytes, but the exe's reader `sub_4A09D1` has no limit: it reads while bit 7 is set and keeps
/// `v = (v << 7) | (c & 0x7f)` in 32 bits (`shl eax, 7` at 0x4A0A1D), so the bits shifted out
/// are lost (docs/song_load.md section 5).
fn decode_delta(body: &[u8], mut p: usize, base: usize) -> Result<(u32, usize), Error> {
    let at = |p: usize| -> Result<u8, Error> {
        match body.get(p) {
            Some(&c) => Ok(c),
            None => err("TRAK", base + p, "truncated event"),
        }
    };
    let mut c = at(p)?;
    p += 1;
    let mut v = c as u32;
    if c & 0x80 != 0 {
        v &= 0x7f;
        loop {
            c = at(p)?;
            p += 1;
            v = (v << 7) | (c & 0x7f) as u32;
            if c & 0x80 == 0 {
                break;
            }
        }
    }
    Ok((v, p))
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Track {
    pub events: Vec<Event>,
    /// Bytes after the last event, if any.
    trailer: Vec<u8>,
}

impl Track {
    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        if body.len() < 4 {
            return err("TRAK", c.start - 8, "chunk shorter than its event count");
        }
        let n = get_u32(body, 0) as usize;
        let (mut pos, mut p) = (0u32, 4usize);
        let mut events = Vec::with_capacity(n.min(body.len()));
        for _ in 0..n {
            let (d, q) = decode_delta(body, p, c.start)?;
            // u32, as the exe's `abs + delta` (0x436CE5); the engine takes the deltas back with
            // a wrapping subtraction (orb_engine::load::track_batches)
            pos = pos.wrapping_add(d);
            if q + 2 > body.len() {
                return err("TRAK", c.start + q, "truncated event");
            }
            events.push(Event {
                pos,
                ctrl: body[q],
                value: body[q + 1],
            });
            p = q + 2;
        }
        Ok(Track {
            events,
            trailer: body[p..].to_vec(),
        })
    }

    /// The TRAK body. Each delta is `pos - prev` modulo 2^32, the inverse of the reader's u32
    /// add, so every parsed track writes back its own deltas, one whose positions wrap past
    /// 2^32 (a file's huge deltas) included. A position below the previous one is written as
    /// such a wrap, not refused: the callers that build tracks from a model (orb-ui's
    /// `document.rs`) check that their lists are sorted.
    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut out = (self.events.len() as u32).to_be_bytes().to_vec();
        let mut prev = 0u32;
        for e in &self.events {
            encode_delta(e.pos.wrapping_sub(prev), &mut out)?;
            out.extend([e.ctrl, e.value]);
            prev = e.pos;
        }
        out.extend(&self.trailer);
        Ok(out)
    }
}

/// An unknown chunk directly under `RB40`, kept as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unknown {
    /// Index among the RB40 items at which it was found (and is written back).
    pub index: usize,
    pub tag: [u8; 4],
    pub body: Vec<u8>,
}

// ------------------------------------------------- the fork's chunks (RKIT, RACK)
//
// The fork's own state travels in the song, in two chunks written directly under `RB40`
// after `TRKL` (ROADMAP 5.2, T3; memory/t9-rack.md, T9.1). The original ReBirth ignores
// an unknown chunk at RB40 level — RBS42.txt fixes only the DEVL/TRKL order and says
// the RB40 order is not fixed — so a song with these chunks opens there with the
// defaults, no error. That is an ASSUMPTION: the original has not been seen to skip one
// yet (recorded in memory/state.md and the ROADMAP); what the fork can prove is that
// its own loader keeps an unparsable one byte for byte (see `Song::parse`) and that a
// song without the chunks loads with the defaults and writes back unchanged.
//
// Both bodies are little-endian and versioned (ROADMAP 5.2), unlike the big-endian
// original chunks: the tag is the magic, the body starts with a `u16` version.

/// A kit reference: which samples a drum machine plays (ROADMAP 5.1). `Standard` is the
/// built-in kit; `Mod` is a recrypted `.rbm`, by its INFO menu name — never a file name,
/// like the GLOB mod name; `User` is a folder of WAV/AIFF per channel (T2: a loader that
/// cannot resolve it keeps the standard kit and warns).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KitRef {
    Standard,
    Mod { name: String },
    User { dir: String },
}

/// One kit reference on the wire: a `u8` kind (0 standard, 1 mod, 2 user) and a 256-byte
/// Z-string (the mod's INFO name, or the user folder; zeroed for the standard kit).
const KIT_REF_SIZE: usize = 257;
/// The Z-string inside a kit reference: 255 characters plus the terminator.
const KIT_REF_TEXT: usize = 256;

impl KitRef {
    fn parse(body: &[u8], off: usize, chunk: &str, start: usize) -> Result<Self, Error> {
        if body.len() < off + KIT_REF_SIZE {
            return err(chunk, start, "kit reference overruns the chunk");
        }
        let text = get_z(body, off + 1, KIT_REF_TEXT);
        Ok(match body[off] {
            0 => KitRef::Standard,
            1 => KitRef::Mod { name: text },
            2 => KitRef::User { dir: text },
            k => {
                return err(chunk, start, format!("unknown kit kind {k}"));
            }
        })
    }

    fn build(&self, chunk: &str) -> Result<Vec<u8>, Error> {
        let mut out = vec![0; KIT_REF_SIZE];
        let (kind, text) = match self {
            KitRef::Standard => (0, ""),
            KitRef::Mod { name } => (1, name.as_str()),
            KitRef::User { dir } => (2, dir.as_str()),
        };
        out[0] = kind;
        put_z(&mut out, 1, KIT_REF_TEXT, text, chunk)?;
        Ok(out)
    }
}

/// The fork's `RKIT` chunk (ROADMAP 5.2, T3): the kit assignment of the two fixed drum
/// machines. Absent, both machines play the song's mod (the GLOB name) — today's
/// behaviour, and what every old song loads with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rkit {
    pub tr808: KitRef,
    pub tr909: KitRef,
}

impl Rkit {
    /// The only version written and read so far.
    pub const VERSION: u16 = 1;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        if body.len() != 2 + 2 * KIT_REF_SIZE {
            return err(
                "RKIT",
                c.start - 8,
                format!("size {} but {} expected", body.len(), 2 + 2 * KIT_REF_SIZE),
            );
        }
        if u16::from_le_bytes(body[..2].try_into().unwrap()) != Self::VERSION {
            return err("RKIT", c.start - 8, "unsupported version");
        }
        Ok(Rkit {
            tr808: KitRef::parse(body, 2, "RKIT", c.start - 8)?,
            tr909: KitRef::parse(body, 2 + KIT_REF_SIZE, "RKIT", c.start - 8)?,
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::with_capacity(2 + 2 * KIT_REF_SIZE);
        out.extend_from_slice(&Self::VERSION.to_le_bytes());
        out.extend_from_slice(&self.tr808.build("RKIT")?);
        out.extend_from_slice(&self.tr909.build("RKIT")?);
        Ok(out)
    }
}

/// One module kind of the fork's `RACK` chunk (T9.1, the modular rack), in wire order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RackKind {
    Tb303,
    Tr808,
    Tr909,
    Sampler,
    Vsti,
    Pcf,
    Delay,
    Dist,
    Comp,
}

impl RackKind {
    fn from_byte(b: u8) -> Option<Self> {
        Some(match b {
            0 => RackKind::Tb303,
            1 => RackKind::Tr808,
            2 => RackKind::Tr909,
            3 => RackKind::Sampler,
            4 => RackKind::Pcf,
            5 => RackKind::Delay,
            6 => RackKind::Dist,
            7 => RackKind::Comp,
            8 => RackKind::Vsti,
            _ => return None,
        })
    }

    fn byte(self) -> u8 {
        match self {
            RackKind::Tb303 => 0,
            RackKind::Tr808 => 1,
            RackKind::Tr909 => 2,
            RackKind::Sampler => 3,
            RackKind::Pcf => 4,
            RackKind::Delay => 5,
            RackKind::Dist => 6,
            RackKind::Comp => 7,
            RackKind::Vsti => 8,
        }
    }

    /// Whether the kind plays drum samples and so carries a kit reference.
    fn is_drum(self) -> bool {
        matches!(self, RackKind::Tr808 | RackKind::Tr909)
    }
}

/// One dedicated FX rack's settings in the fork's chunks (Module 5, Passo 5): the
/// four effects' settings as the protocol's values — the plates' faders and knobs
/// 0..1000 as `u16`, the delay's length in sixteenth steps 1..16 and the PCF's
/// pattern 1..25 as `u8`, the mode/triplet switches and the on switches as `u8`.
/// The delay's level and damp knobs are gone from the plate (the engine keeps
/// 0.7/0.3), so the block carries no bytes for them. 28 bytes on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DedicatedFx {
    pub pcf_enabled: bool,
    pub pcf_pattern: u8,
    pub pcf_mode: u8,
    pub pcf_freq: u16,
    pub pcf_q: u16,
    pub pcf_amt: u16,
    pub pcf_dec: u16,
    pub delay_enabled: bool,
    pub delay_steps: u8,
    pub delay_triplet: bool,
    pub delay_pan: u16,
    pub delay_feedback: u16,
    pub dist_enabled: bool,
    pub dist_amount: u16,
    pub dist_shape: u16,
    pub comp_enabled: bool,
    pub comp_ratio: u16,
    pub comp_threshold: u16,
}

impl Default for DedicatedFx {
    /// A fresh rack: every effect off, every knob at the plate's demo value (the
    /// PCF's faders 0/550/999/300, the pattern 25, the delay's length 3, the
    /// triplet on, the pan centered, the delay's feedback at the art's 420).
    fn default() -> Self {
        DedicatedFx {
            pcf_enabled: false,
            pcf_pattern: 25,
            pcf_mode: 1,
            pcf_freq: 0,
            pcf_q: 550,
            pcf_amt: 999,
            pcf_dec: 300,
            delay_enabled: false,
            delay_steps: 3,
            delay_triplet: true,
            delay_pan: 500,
            delay_feedback: 420,
            dist_enabled: false,
            dist_amount: 500,
            dist_shape: 500,
            comp_enabled: false,
            comp_ratio: 500,
            comp_threshold: 500,
        }
    }
}

impl DedicatedFx {
    /// The block's wire size.
    pub const SIZE: usize = 28;

    fn parse(body: &[u8], off: usize, chunk: &str, start: usize) -> Result<Self, Error> {
        if body.len() < off + Self::SIZE {
            return err(chunk, start, "dedicated FX block overruns the chunk");
        }
        let u16_at = |i: usize| u16::from_le_bytes(body[off + i..off + i + 2].try_into().unwrap());
        Ok(DedicatedFx {
            pcf_enabled: body[off] != 0,
            pcf_pattern: body[off + 1],
            pcf_mode: body[off + 2],
            pcf_freq: u16_at(3),
            pcf_q: u16_at(5),
            pcf_amt: u16_at(7),
            pcf_dec: u16_at(9),
            delay_enabled: body[off + 11] != 0,
            delay_steps: body[off + 12],
            delay_triplet: body[off + 13] != 0,
            delay_pan: u16_at(14),
            delay_feedback: u16_at(16),
            dist_enabled: body[off + 18] != 0,
            dist_amount: u16_at(19),
            dist_shape: u16_at(21),
            comp_enabled: body[off + 23] != 0,
            comp_ratio: u16_at(24),
            comp_threshold: u16_at(26),
        })
    }

    fn build(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::SIZE);
        out.push(u8::from(self.pcf_enabled));
        out.push(self.pcf_pattern);
        out.push(self.pcf_mode);
        out.extend_from_slice(&self.pcf_freq.to_le_bytes());
        out.extend_from_slice(&self.pcf_q.to_le_bytes());
        out.extend_from_slice(&self.pcf_amt.to_le_bytes());
        out.extend_from_slice(&self.pcf_dec.to_le_bytes());
        out.push(u8::from(self.delay_enabled));
        out.push(self.delay_steps);
        out.push(u8::from(self.delay_triplet));
        out.extend_from_slice(&self.delay_pan.to_le_bytes());
        out.extend_from_slice(&self.delay_feedback.to_le_bytes());
        out.push(u8::from(self.dist_enabled));
        out.extend_from_slice(&self.dist_amount.to_le_bytes());
        out.extend_from_slice(&self.dist_shape.to_le_bytes());
        out.push(u8::from(self.comp_enabled));
        out.extend_from_slice(&self.comp_ratio.to_le_bytes());
        out.extend_from_slice(&self.comp_threshold.to_le_bytes());
        out
    }
}

/// One module of the fork's `RACK` chunk: its kind, its unique id in the session, and —
/// for a drum machine only — the kit it plays. Any other kind carries no kit reference.
/// Since v2: its dedicated FX rack, when it has one, and its mixer level and pan
/// (0..1000; the engine's defaults 800/500 — the mixer strips that would edit them
/// land in Fase 1, so a v2 entry written today always carries the defaults).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RackEntry {
    pub kind: RackKind,
    pub id: u32,
    pub kit: Option<KitRef>,
    pub dedicated: Option<DedicatedFx>,
    pub level: u16,
    pub pan: u16,
}

/// The fork's `RACK` chunk (memory/t9-rack.md, T9.1): the modular rack's module list.
/// Body: `u16` version, `u8` count, then per entry a `u8` kind, a `u32` id and, for
/// a drum machine, its kit reference. Version 1 ends there. Version 2 (Module 5,
/// Passo 5) adds per entry a `u8` flags (bit 0: the entry has a dedicated FX rack,
/// bit 1: it has plugin patterns — Passo 6's `RPLG`, an error here), the rack's
/// 28-byte block when bit 0 is set, and two `u16` (the mixer's level and pan).
/// Absent, the rack is the fixed one (no modules). A parse failure (an unknown kind
/// byte, trailing bytes, a bad version, a v2 entry with plugin patterns) does not
/// fail the song: `Song::parse` keeps the chunk as an [`Unknown`] instead, so a
/// newer fork's rack survives an older fork's save byte for byte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rack {
    pub entries: Vec<RackEntry>,
}

impl Rack {
    /// The version written: 2 (1 is still read).
    pub const VERSION: u16 = 2;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        if body.len() < 3 {
            return err("RACK", c.start - 8, "chunk too short for a module list");
        }
        let version = u16::from_le_bytes(body[..2].try_into().unwrap());
        if version != 1 && version != Self::VERSION {
            return err("RACK", c.start - 8, "unsupported version");
        }
        let mut entries = Vec::new();
        let mut off = 3;
        for _ in 0..body[2] {
            if body.len() < off + 5 {
                return err("RACK", c.start - 8, "module entry overruns the chunk");
            }
            let kind = RackKind::from_byte(body[off]).ok_or_else(|| Error {
                chunk: "RACK".into(),
                offset: c.start - 8,
                msg: format!("unknown module kind {}", body[off]),
            })?;
            let id = u32::from_le_bytes(body[off + 1..off + 5].try_into().unwrap());
            off += 5;
            let kit = if kind.is_drum() {
                let kit = KitRef::parse(body, off, "RACK", c.start - 8)?;
                off += KIT_REF_SIZE;
                Some(kit)
            } else {
                None
            };
            // version 2: the flags, the dedicated rack's block and the mixer's
            // level and pan; version 1 has none of them
            let (dedicated, level, pan) = if version == Self::VERSION {
                if body.len() < off + 1 {
                    return err("RACK", c.start - 8, "module entry overruns the chunk");
                }
                let flags = body[off];
                off += 1;
                if flags & 0b10 != 0 {
                    return err(
                        "RACK",
                        c.start - 8,
                        "plugin patterns are Passo 6 (RPLG), not RACK v2",
                    );
                }
                let dedicated = if flags & 1 != 0 {
                    let fx = DedicatedFx::parse(body, off, "RACK", c.start - 8)?;
                    off += DedicatedFx::SIZE;
                    Some(fx)
                } else {
                    None
                };
                if body.len() < off + 4 {
                    return err("RACK", c.start - 8, "module entry overruns the chunk");
                }
                let level = u16::from_le_bytes(body[off..off + 2].try_into().unwrap());
                let pan = u16::from_le_bytes(body[off + 2..off + 4].try_into().unwrap());
                off += 4;
                (dedicated, level, pan)
            } else {
                (None, 800, 500)
            };
            entries.push(RackEntry {
                kind,
                id,
                kit,
                dedicated,
                level,
                pan,
            });
        }
        if off != body.len() {
            return err("RACK", c.start - 8, "trailing bytes after the module list");
        }
        Ok(Rack { entries })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        if self.entries.len() > u8::MAX as usize {
            return err("RACK", 0, "too many modules for one chunk");
        }
        let mut out = Vec::new();
        out.extend_from_slice(&Self::VERSION.to_le_bytes());
        out.push(self.entries.len() as u8);
        for entry in &self.entries {
            out.push(entry.kind.byte());
            out.extend_from_slice(&entry.id.to_le_bytes());
            if entry.kind.is_drum() {
                let kit = entry.kit.as_ref().unwrap_or(&KitRef::Standard);
                out.extend_from_slice(&kit.build("RACK")?);
            }
            let mut flags = 0u8;
            if entry.dedicated.is_some() {
                flags |= 1;
            }
            out.push(flags);
            if let Some(fx) = &entry.dedicated {
                out.extend_from_slice(&fx.build());
            }
            out.extend_from_slice(&entry.level.to_le_bytes());
            out.extend_from_slice(&entry.pan.to_le_bytes());
        }
        Ok(out)
    }
}

/// One fixed machine's dedicated FX rack in the fork's `RFXD` chunk (Module 5,
/// Passo 5): the owner (0 the first 303, 1 the second, 2 the 808, 3 the 909, 4 the
/// 3-M4T1C sampler) and its rack's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RfxdEntry {
    pub owner: u8,
    pub fx: DedicatedFx,
}

/// The fork's `RFXD` chunk (Module 5, Passo 5): the fixed machines' dedicated FX
/// racks. Body: `u16` version = 1, `u8` count, then per rack a `u8` owner and its
/// 28-byte settings block. Absent, no fixed machine has a dedicated rack. A parse
/// failure (a bad version, an unknown owner, a duplicate owner, trailing bytes)
/// does not fail the song: `Song::parse` keeps the chunk as an [`Unknown`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rfxd {
    pub entries: Vec<RfxdEntry>,
}

impl Rfxd {
    /// The only version written and read so far.
    pub const VERSION: u16 = 1;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        if body.len() < 3 {
            return err("RFXD", c.start - 8, "chunk too short for a rack list");
        }
        if u16::from_le_bytes(body[..2].try_into().unwrap()) != Self::VERSION {
            return err("RFXD", c.start - 8, "unsupported version");
        }
        let mut entries = Vec::new();
        let mut off = 3;
        for _ in 0..body[2] {
            if body.len() < off + 1 + DedicatedFx::SIZE {
                return err("RFXD", c.start - 8, "rack entry overruns the chunk");
            }
            let owner = body[off];
            if owner > 4 {
                return err("RFXD", c.start - 8, format!("unknown rack owner {owner}"));
            }
            if entries.iter().any(|e: &RfxdEntry| e.owner == owner) {
                return err("RFXD", c.start - 8, format!("duplicate rack owner {owner}"));
            }
            let fx = DedicatedFx::parse(body, off + 1, "RFXD", c.start - 8)?;
            off += 1 + DedicatedFx::SIZE;
            entries.push(RfxdEntry { owner, fx });
        }
        if off != body.len() {
            return err("RFXD", c.start - 8, "trailing bytes after the rack list");
        }
        Ok(Rfxd { entries })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        if self.entries.len() > u8::MAX as usize {
            return err("RFXD", 0, "too many racks for one chunk");
        }
        let mut out = Vec::new();
        out.extend_from_slice(&Self::VERSION.to_le_bytes());
        out.push(self.entries.len() as u8);
        for entry in &self.entries {
            out.push(entry.owner);
            out.extend_from_slice(&entry.fx.build());
        }
        Ok(out)
    }
}

/// The fork's `RGEN` chunk (the GENERATE menu, memory/orb-338x-features-plano.md 1.5):
/// the menu's settings as text lines, one `name=value` each (the ORB-338X fork's
/// `rbsx::encode` format, restricted to the GENERATE subset; the lines are parsed by
/// `orb-ui`'s `rgen`, which owns the scale and button names). Absent, the menu starts
/// empty, as a song without one loads. The chunk is extensible: later stages add new line
/// keys to the same chunk (LFO, FLIP, effects, SOLO/MUTE) without a version change — the
/// reader skips lines it does not know; the version only changes if the wire format
/// itself changes. Like the other fork chunks it sits directly under `RB40`,
/// after `TRKL`, and a song without it loads with the defaults and writes back unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgen {
    /// The chunk's body after its `u16` version: the text lines.
    pub lines: Vec<u8>,
}

impl Rgen {
    /// The only version written and read so far.
    pub const VERSION: u16 = 1;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        if body.len() < 2 {
            return err("RGEN", c.start - 8, "chunk too short for a version");
        }
        if u16::from_le_bytes(body[..2].try_into().unwrap()) != Self::VERSION {
            return err("RGEN", c.start - 8, "unsupported version");
        }
        if std::str::from_utf8(&body[2..]).is_err() {
            return err("RGEN", c.start - 8, "body is not text");
        }
        Ok(Rgen {
            lines: body[2..].to_vec(),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::with_capacity(2 + self.lines.len());
        out.extend_from_slice(&Self::VERSION.to_le_bytes());
        out.extend_from_slice(&self.lines);
        Ok(out)
    }
}

/// The Master Rack's bitcrusher settings in the fork's `BCSH` chunk
/// (best-of-three P0-7): the unit's settings as plain values. Body: `u16`
/// version = 1, `u8` enabled (0/1), `u8` mode (0 Bitcrush, 1 High Crush,
/// 2 Sine Crush), then `f32` rate, bits, mix and level_db, little-endian.
/// Absent, the unit is off with its defaults, as a song without one loads.
/// A parse failure (a bad version, an unknown mode, trailing bytes) does not
/// fail the song: `Song::parse` keeps the chunk as an [`Unknown`].
#[derive(Debug, Clone, PartialEq)]
pub struct Bcsh {
    pub enabled: bool,
    pub mode: u8,
    pub rate: f32,
    pub bits: f32,
    pub mix: f32,
    pub level_db: f32,
}

impl Bcsh {
    /// The only version written and read so far.
    pub const VERSION: u16 = 1;
    /// The body length of version 1.
    pub const SIZE: usize = 20;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        if body.len() != Self::SIZE {
            return err(
                "BCSH",
                c.start - 8,
                format!("chunk is {} bytes, want {}", body.len(), Self::SIZE),
            );
        }
        if u16::from_le_bytes(body[..2].try_into().unwrap()) != Self::VERSION {
            return err("BCSH", c.start - 8, "unsupported version");
        }
        let mode = body[3];
        if mode > 2 {
            return err("BCSH", c.start - 8, format!("unknown crush mode {mode}"));
        }
        let f = |off: usize| f32::from_le_bytes(body[off..off + 4].try_into().unwrap());
        Ok(Bcsh {
            enabled: body[2] != 0,
            mode,
            rate: f(4),
            bits: f(8),
            mix: f(12),
            level_db: f(16),
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::with_capacity(Self::SIZE);
        out.extend_from_slice(&Self::VERSION.to_le_bytes());
        out.push(u8::from(self.enabled));
        out.push(self.mode);
        for v in [self.rate, self.bits, self.mix, self.level_db] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        Ok(out)
    }
}

/// The 3-M4T1C's patterns in the `SMPL` chunk: 32 patterns of 194 bytes.
pub const SMPL_PATTERNS_LEN: usize = 32 * 194;
/// The 3-M4T1C's parameters in the `SMPL` chunk: the 909's 33 parameter bytes.
pub const SMPL_PARAMS_LEN: usize = 33;
/// The 3-M4T1C's lanes in the `SMPL` chunk: one per instrument (AC has none).
pub const SMPL_LANES: usize = 11;

/// One 3-M4T1C lane's sample in the fork's `SMPL` chunk: the file name, its
/// format (the extension, lower-case: wav, mp3, flac...) and the original
/// bytes, so a song reopens with the same samples it was saved with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmplLane {
    pub name: String,
    pub format: String,
    pub bytes: Vec<u8>,
}

/// The fork's `SMPL` chunk (memory/sampler-909-plano.md §4, Option A): the
/// 3-M4T1C's patterns, parameters and samples. Body: `u16` version = 1, the
/// 32 patterns in 909 form (32 x 194 bytes: shuffle flag + length + 16 steps
/// x 12 columns), the 33 parameter bytes, then one entry per lane (11): a `u8`
/// present flag and, when present, a `u8` name length + name, a `u8` format
/// length + format, a `u32` little-endian length + the original sample bytes.
/// Absent, the sampler loads empty, and a song without it writes back
/// unchanged. A parse failure (a bad version, a short body, a bad flag, a bad
/// name or format, trailing bytes) does not fail the song: `Song::parse`
/// keeps the chunk as an [`Unknown`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Smpl {
    pub patterns: [u8; SMPL_PATTERNS_LEN],
    pub params: [u8; SMPL_PARAMS_LEN],
    pub lanes: [Option<SmplLane>; SMPL_LANES],
}

impl Smpl {
    /// The only version written and read so far.
    pub const VERSION: u16 = 1;

    fn parse(c: &RawChunk) -> Result<Self, Error> {
        let body = c.body;
        let start = c.start - 8;
        if body.len() < 2 + SMPL_PATTERNS_LEN + SMPL_PARAMS_LEN {
            return err("SMPL", start, "chunk too short for patterns and params");
        }
        if u16::from_le_bytes(body[..2].try_into().unwrap()) != Self::VERSION {
            return err("SMPL", start, "unsupported version");
        }
        let mut patterns = [0u8; SMPL_PATTERNS_LEN];
        patterns.copy_from_slice(&body[2..2 + SMPL_PATTERNS_LEN]);
        let params_at = 2 + SMPL_PATTERNS_LEN;
        let mut params = [0u8; SMPL_PARAMS_LEN];
        params.copy_from_slice(&body[params_at..params_at + SMPL_PARAMS_LEN]);
        let mut off = params_at + SMPL_PARAMS_LEN;
        let mut lanes: [Option<SmplLane>; SMPL_LANES] = Default::default();
        for lane in lanes.iter_mut() {
            if body.len() < off + 1 {
                return err("SMPL", start, "lane entry overruns the chunk");
            }
            let present = body[off];
            off += 1;
            match present {
                0 => continue,
                1 => {
                    let name = text(body, &mut off, "SMPL", start)?;
                    let format = text(body, &mut off, "SMPL", start)?;
                    if body.len() < off + 4 {
                        return err("SMPL", start, "lane bytes overrun the chunk");
                    }
                    let len = u32::from_le_bytes(body[off..off + 4].try_into().unwrap()) as usize;
                    off += 4;
                    if body.len() < off + len {
                        return err("SMPL", start, "lane bytes overrun the chunk");
                    }
                    *lane = Some(SmplLane {
                        name,
                        format,
                        bytes: body[off..off + len].to_vec(),
                    });
                    off += len;
                }
                f => return err("SMPL", start, format!("unknown lane flag {f}")),
            }
        }
        if off != body.len() {
            return err("SMPL", start, "trailing bytes after the lanes");
        }
        Ok(Smpl {
            patterns,
            params,
            lanes,
        })
    }

    fn build(&self) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();
        out.extend_from_slice(&Self::VERSION.to_le_bytes());
        out.extend_from_slice(&self.patterns);
        out.extend_from_slice(&self.params);
        for lane in &self.lanes {
            match lane {
                None => out.push(0),
                Some(lane) => {
                    out.push(1);
                    put_len_text(&mut out, &lane.name, "SMPL")?;
                    put_len_text(&mut out, &lane.format, "SMPL")?;
                    out.extend_from_slice(&(lane.bytes.len() as u32).to_le_bytes());
                    out.extend_from_slice(&lane.bytes);
                }
            }
        }
        Ok(out)
    }
}

/// A length-prefixed string in a fork chunk: a `u8` length + UTF-8 bytes.
fn text(body: &[u8], off: &mut usize, chunk: &str, start: usize) -> Result<String, Error> {
    if body.len() < *off + 1 {
        return err(chunk, start, "string overruns the chunk");
    }
    let len = body[*off] as usize;
    *off += 1;
    if body.len() < *off + len {
        return err(chunk, start, "string overruns the chunk");
    }
    let s = std::str::from_utf8(&body[*off..*off + len])
        .map_err(|_| Error {
            chunk: chunk.trim_end().to_string(),
            offset: start,
            msg: "string is not UTF-8".into(),
        })?
        .to_string();
    *off += len;
    Ok(s)
}

fn put_len_text(out: &mut Vec<u8>, s: &str, chunk: &str) -> Result<(), Error> {
    if s.len() > u8::MAX as usize {
        return err(chunk, 0, format!("string {s:?} longer than 255"));
    }
    out.push(s.len() as u8);
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Song {
    pub head: Head,
    pub glob: Glob,
    pub usri: Usri,
    pub mixer: Mixer,
    pub delay: Params,
    pub pcf: Params,
    pub dist: Params,
    pub comp: Params,
    pub tb303: [Tb303; 2],
    pub tr808: Drums,
    pub tr909: Drums,
    /// By `TRACK_NAMES`.
    pub tracks: [Track; 9],
    /// The fork's `RKIT` chunk when present: the fixed drum machines' kit assignment.
    pub rkit: Option<Rkit>,
    /// The fork's `RACK` chunk when present: the modular rack's module list.
    pub rack: Option<Rack>,
    /// The fork's `RFXD` chunk when present (Module 5, Passo 5): the fixed
    /// machines' dedicated FX racks.
    pub rfxd: Option<Rfxd>,
    /// The fork's `RGEN` chunk when present: the GENERATE menu's settings.
    pub rgen: Option<Rgen>,
    /// The fork's `SMPL` chunk when present: the 3-M4T1C's patterns, parameters
    /// and samples.
    pub smpl: Option<Smpl>,
    /// The fork's `BCSH` chunk when present: the Master Rack's bitcrusher
    /// settings.
    pub bcsh: Option<Bcsh>,
    pub unknown: Vec<Unknown>,
}

fn is_cat(c: &RawChunk, kind: &[u8; 4]) -> bool {
    &c.tag == b"CAT " && c.body.len() >= 4 && &c.body[..4] == kind
}

impl Song {
    /// An empty 4.2 song for a writer to fill: every parameter 0, 32 empty patterns of 16 steps
    /// in each pattern device, no automation, the built-in sounds ("Standard ReBirth").
    pub fn empty() -> Song {
        let params = |n: usize| Params {
            values: vec![0; n],
            raw: Vec::new(),
        };
        let drums = |kind: DrumKind| Drums {
            kind,
            params: vec![0; kind.count()],
            patterns: (0..32)
                .map(|_| PatternDrum {
                    shuffle: 0,
                    length: 16,
                    steps: [[0; 12]; 16],
                })
                .collect(),
            raw: Vec::new(),
        };
        let tb303 = || Tb303 {
            params: [0; 9],
            patterns: (0..32)
                .map(|_| Pattern303 {
                    shuffle: 0,
                    length: 16,
                    steps: [Step303 {
                        note: 0,
                        slide: 0,
                        accent: 0,
                        up: 0,
                        down: 0,
                        rest: 1,
                        flags_hi: 0,
                    }; 16],
                })
                .collect(),
            raw: Vec::new(),
        };
        let channel = MixChannel {
            enabled: 1,
            level: 0,
            pan: 64,
            delay_send: 0,
            dist: 0,
        };
        Song {
            head: Head {
                major: 4,
                minor: 2,
                revision: 0,
                copyright: String::new(),
                raw: Vec::new(),
            },
            glob: Glob {
                song_mode: 0,
                loop_on: 0,
                tempo: 140_000,
                loop_start: 0,
                loop_end: 4 * 768,
                shuffle: 0,
                mod_name: "Standard ReBirth".into(),
                mod_ftp: String::new(),
                mod_www: String::new(),
                vintage: 0,
                raw: Vec::new(),
            },
            usri: Usri {
                window_title: String::new(),
                text: String::new(),
                web_page: String::new(),
                show_on_open: 0,
                raw: Vec::new(),
            },
            mixer: Mixer {
                master: 0,
                comp_id: 0,
                pcf_id: 0,
                channels: [channel; 4],
                raw: Vec::new(),
            },
            delay: params(DELAY_PARAMS.len()),
            pcf: params(PCF_PARAMS.len()),
            dist: params(DIST_PARAMS.len()),
            comp: params(COMP_PARAMS.len()),
            tb303: [tb303(), tb303()],
            tr808: drums(DrumKind::Tr808),
            tr909: drums(DrumKind::Tr909),
            tracks: Default::default(),
            rkit: None,
            rack: None,
            rfxd: None,
            rgen: None,
            smpl: None,
            bcsh: None,
            unknown: Vec::new(),
        }
    }

    pub fn parse(data: &[u8]) -> Result<Song, Error> {
        let top = read_chunks(data, 0, data.len(), "file")?;
        if top.len() != 1 || !is_cat(&top[0], b"RB40") {
            return err("file", 0, "not an RB40 song");
        }
        let (start, size) = (top[0].start, top[0].body.len());
        let items = read_chunks(data, start + 4, start + size, "RB40")?;
        let (mut head, mut glob, mut usri, mut devl, mut trkl) = (None, None, None, None, None);
        let (mut rkit, mut rack, mut rfxd, mut rgen, mut smpl) = (None, None, None, None, None);
        let mut bcsh = None;
        let mut unknown = Vec::new();
        for (index, c) in items.iter().enumerate() {
            let dup = || err(&tag_str(&c.tag), c.start - 8, "duplicate chunk");
            // A fork chunk that does not parse is not an error: it is kept as an unknown
            // chunk, so a newer fork's RKIT/RACK survives an older fork's save byte for byte.
            let keep_unknown = |unknown: &mut Vec<Unknown>| {
                unknown.push(Unknown {
                    index,
                    tag: c.tag,
                    body: c.body.to_vec(),
                });
            };
            match &c.tag {
                b"HEAD" if head.is_some() => dup()?,
                b"GLOB" if glob.is_some() => dup()?,
                b"USRI" if usri.is_some() => dup()?,
                b"HEAD" => head = Some(Head::parse(c)?),
                b"GLOB" => glob = Some(Glob::parse(c)?),
                b"USRI" => usri = Some(Usri::parse(c)?),
                b"RKIT" if rkit.is_some() => dup()?,
                b"RACK" if rack.is_some() => dup()?,
                b"RFXD" if rfxd.is_some() => dup()?,
                b"RGEN" if rgen.is_some() => dup()?,
                b"SMPL" if smpl.is_some() => dup()?,
                b"BCSH" if bcsh.is_some() => dup()?,
                b"RKIT" => match Rkit::parse(c) {
                    Ok(r) => rkit = Some(r),
                    Err(_) => keep_unknown(&mut unknown),
                },
                b"RACK" => match Rack::parse(c) {
                    Ok(r) => rack = Some(r),
                    Err(_) => keep_unknown(&mut unknown),
                },
                b"RFXD" => match Rfxd::parse(c) {
                    Ok(r) => rfxd = Some(r),
                    Err(_) => keep_unknown(&mut unknown),
                },
                b"RGEN" => match Rgen::parse(c) {
                    Ok(r) => rgen = Some(r),
                    Err(_) => keep_unknown(&mut unknown),
                },
                b"SMPL" => match Smpl::parse(c) {
                    Ok(r) => smpl = Some(r),
                    Err(_) => keep_unknown(&mut unknown),
                },
                b"BCSH" => match Bcsh::parse(c) {
                    Ok(r) => bcsh = Some(r),
                    Err(_) => keep_unknown(&mut unknown),
                },
                _ if is_cat(c, b"DEVL") && devl.is_some() => dup()?,
                _ if is_cat(c, b"TRKL") && trkl.is_some() => dup()?,
                _ if is_cat(c, b"DEVL") => devl = Some(c),
                _ if is_cat(c, b"TRKL") => trkl = Some(c),
                _ => unknown.push(Unknown {
                    index,
                    tag: c.tag,
                    body: c.body.to_vec(),
                }),
            }
        }
        let missing = |n: &str| Error {
            chunk: n.into(),
            offset: start - 8,
            msg: "missing chunk".into(),
        };
        let head = head.ok_or_else(|| missing("HEAD"))?;
        let glob = glob.ok_or_else(|| missing("GLOB"))?;
        let usri = usri.ok_or_else(|| missing("USRI"))?;
        let devl = devl.ok_or_else(|| missing("DEVL"))?;
        let trkl = trkl.ok_or_else(|| missing("TRKL"))?;

        let d = read_chunks(data, devl.start + 4, devl.start + devl.body.len(), "DEVL")?;
        let want: [&[u8; 4]; 9] = [
            b"MIXR", b"DELY", b"PCF ", b"DIST", b"COMP", b"303 ", b"303 ", b"808 ", b"909 ",
        ];
        if d.len() != 9 || d.iter().zip(want).any(|(c, w)| &c.tag != w) {
            return err(
                "DEVL",
                devl.start - 8,
                "chunks are not MIXR DELY PCF DIST COMP 303 303 808 909 in order",
            );
        }
        let t = read_chunks(data, trkl.start + 4, trkl.start + trkl.body.len(), "TRKL")?;
        if t.len() != 9 || t.iter().any(|c| &c.tag != b"TRAK") {
            return err("TRKL", trkl.start - 8, "must hold 9 TRAK chunks");
        }
        let tracks = [
            Track::parse(&t[0])?,
            Track::parse(&t[1])?,
            Track::parse(&t[2])?,
            Track::parse(&t[3])?,
            Track::parse(&t[4])?,
            Track::parse(&t[5])?,
            Track::parse(&t[6])?,
            Track::parse(&t[7])?,
            Track::parse(&t[8])?,
        ];
        Ok(Song {
            head,
            glob,
            usri,
            mixer: Mixer::parse(&d[0])?,
            delay: Params::parse("DELY", &d[1], 8, DELAY_PARAMS.len())?,
            pcf: Params::parse("PCF ", &d[2], 12, PCF_PARAMS.len())?,
            dist: Params::parse("DIST", &d[3], 8, DIST_PARAMS.len())?,
            comp: Params::parse("COMP", &d[4], 8, COMP_PARAMS.len())?,
            tb303: [Tb303::parse(&d[5])?, Tb303::parse(&d[6])?],
            tr808: Drums::parse(DrumKind::Tr808, &d[7])?,
            tr909: Drums::parse(DrumKind::Tr909, &d[8])?,
            tracks,
            rkit,
            rack,
            rfxd,
            rgen,
            smpl,
            bcsh,
            unknown,
        })
    }

    pub fn write(&self) -> Result<Vec<u8>, Error> {
        let devl = cat(
            b"DEVL",
            &[
                chunk(b"MIXR", &self.mixer.build()),
                chunk(b"DELY", &self.delay.build("DELY", 8, DELAY_PARAMS.len())?),
                chunk(b"PCF ", &self.pcf.build("PCF ", 12, PCF_PARAMS.len())?),
                chunk(b"DIST", &self.dist.build("DIST", 8, DIST_PARAMS.len())?),
                chunk(b"COMP", &self.comp.build("COMP", 8, COMP_PARAMS.len())?),
                chunk(b"303 ", &self.tb303[0].build()?),
                chunk(b"303 ", &self.tb303[1].build()?),
                chunk(b"808 ", &self.tr808.build()?),
                chunk(b"909 ", &self.tr909.build()?),
            ],
        );
        let mut traks = Vec::new();
        for t in &self.tracks {
            traks.push(chunk(b"TRAK", &t.build()?));
        }
        let trkl = cat(b"TRKL", &traks);
        let mut items = vec![
            chunk(b"HEAD", &self.head.build()?),
            chunk(b"GLOB", &self.glob.build()?),
            chunk(b"USRI", &self.usri.build()?),
            devl,
            trkl,
        ];
        let mut unk: Vec<&Unknown> = self.unknown.iter().collect();
        unk.sort_by_key(|u| u.index);
        for u in unk {
            items.insert(u.index.min(items.len()), chunk(&u.tag, &u.body));
        }
        // The fork's chunks go last, after TRKL (and after any unknown chunk, whose index
        // is its position as read): the RB40 order is not fixed, and the original reads
        // only the chunks it knows.
        if let Some(rkit) = &self.rkit {
            items.push(chunk(b"RKIT", &rkit.build()?));
        }
        if let Some(rack) = &self.rack {
            items.push(chunk(b"RACK", &rack.build()?));
        }
        if let Some(rfxd) = &self.rfxd {
            items.push(chunk(b"RFXD", &rfxd.build()?));
        }
        if let Some(rgen) = &self.rgen {
            items.push(chunk(b"RGEN", &rgen.build()?));
        }
        if let Some(smpl) = &self.smpl {
            items.push(chunk(b"SMPL", &smpl.build()?));
        }
        if let Some(bcsh) = &self.bcsh {
            items.push(chunk(b"BCSH", &bcsh.build()?));
        }
        Ok(cat(b"RB40", &items))
    }
}

// ---------------------------------------------------------- controller names

fn mixer_name(id: u8) -> Option<String> {
    match id {
        1 => Some("comp_id".into()),
        2 => Some("pcf_id".into()),
        6..=29 => {
            let i = (id - 6) as usize;
            Some(format!(
                "{}_{}",
                CHANNELS[i / 6],
                ["level", "pan", "delay_send", "dist"].get(i % 6)?
            ))
        }
        _ => None,
    }
}

/// The name of controller `id` of the track `track` (an index into `TRACK_NAMES`), if it has one.
pub fn controller_name(track: usize, id: u8) -> Option<String> {
    let table: &[&str] = match track {
        0 => return mixer_name(id),
        1 | 2 => &TB303_PARAMS,
        3 => &TR808_PARAMS,
        4 => &TR909_PARAMS,
        5 => &DELAY_PARAMS,
        6 => &DIST_PARAMS,
        7 => &PCF_PARAMS,
        8 => &COMP_PARAMS,
        _ => return None,
    };
    table.get(id as usize).map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent() -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/songs/shipped/Silent Default Song.rbs");
        std::fs::read(p).unwrap()
    }

    /// The RB40 items of a song as (tag, whole chunk bytes).
    fn items(data: &[u8]) -> Vec<([u8; 4], Vec<u8>)> {
        let top = read_chunks(data, 0, data.len(), "file").unwrap();
        let (s, n) = (top[0].start, top[0].body.len());
        read_chunks(data, s + 4, s + n, "RB40")
            .unwrap()
            .iter()
            .map(|c| (c.tag, chunk(&c.tag, c.body)))
            .collect()
    }

    fn assemble(items: &[Vec<u8>]) -> Vec<u8> {
        cat(b"RB40", items)
    }

    #[test]
    fn reordered_items_parse_and_write_canonically() {
        let data = silent();
        let mut it: Vec<Vec<u8>> = items(&data).into_iter().map(|(_, b)| b).collect();
        it.swap(0, 1); // GLOB, HEAD, ...
        let odd = assemble(&it);
        assert_ne!(odd, data);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.write().unwrap(), data);
        assert_eq!(Song::parse(&song.write().unwrap()).unwrap(), song);
    }

    /// Replaces the body of the mixer TRAK (the first) in a song file.
    fn with_mixer_track(data: &[u8], body: &[u8]) -> Vec<u8> {
        let mut it = items(data);
        let trkl = it.iter_mut().find(|(_, b)| &b[8..12] == b"TRKL").unwrap();
        let top = read_chunks(&trkl.1, 0, trkl.1.len(), "t").unwrap();
        let traks = read_chunks(top[0].body, 4, top[0].body.len(), "TRKL").unwrap();
        let mut ch: Vec<Vec<u8>> = traks.iter().map(|c| chunk(b"TRAK", c.body)).collect();
        ch[0] = chunk(b"TRAK", body);
        trkl.1 = cat(b"TRKL", &ch);
        assemble(&it.into_iter().map(|(_, b)| b).collect::<Vec<_>>())
    }

    #[test]
    fn noncanonical_delta_and_trailer_are_normalized_but_kept() {
        // count 1, delta 0x80 0x80 0x01 (= 1, three bytes), ctrl 6, value 9, then 2 trailing bytes.
        let body = [0, 0, 0, 1, 0x80, 0x80, 0x01, 6, 9, 0xAA, 0xBB];
        let odd = with_mixer_track(&silent(), &body);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(
            song.tracks[0].events,
            [Event {
                pos: 1,
                ctrl: 6,
                value: 9
            }]
        );
        let out = song.write().unwrap();
        assert_ne!(out, odd);
        let again = Song::parse(&out).unwrap();
        assert_eq!(again, song);
        assert_eq!(again.write().unwrap(), out);
        // the canonical body: count, delta 1, ctrl, value, trailer kept
        assert!(
            out.windows(9)
                .any(|w| w == [0, 0, 0, 1, 1, 6, 9, 0xAA, 0xBB])
        );
    }

    #[test]
    fn a_delta_of_any_length_reads_as_the_exe_does() {
        // A 5-byte delta (8f ff fa 94 00, from a third-party song): 0xFFFE8A00, as sub_4A09D1's
        // 32-bit shift gives; then 6 bytes, whose top bits are shifted out (0x81 x5, 0x02 is
        // 2^35 + .. + 2 modulo 2^32). Both read, and the 5-byte one writes back unchanged.
        let body = [0, 0, 0, 2, 0, 6, 9, 0x8f, 0xff, 0xfa, 0x94, 0x00, 7, 1];
        let odd = with_mixer_track(&silent(), &body);
        let song = Song::parse(&odd).unwrap();
        let ev = |pos, ctrl, value| Event { pos, ctrl, value };
        assert_eq!(song.tracks[0].events, [ev(0, 6, 9), ev(0xFFFE_8A00, 7, 1)]);
        assert_eq!(song.write().unwrap(), odd);

        let body = [0, 0, 0, 1, 0x81, 0x81, 0x81, 0x81, 0x81, 0x02, 6, 9];
        let song = Song::parse(&with_mixer_track(&silent(), &body)).unwrap();
        let v = (0..6).fold(0u32, |v, i| (v << 7) | [1, 1, 1, 1, 1, 2][i]);
        assert_eq!(song.tracks[0].events, [ev(v, 6, 9)]);
        let back = Song::parse(&song.write().unwrap()).unwrap();
        assert_eq!(back, song);
    }

    #[test]
    fn a_track_that_wraps_past_2_32_writes_back_its_deltas() {
        // deltas 0xFFFFFFF0 (8f ff ff ff 70) then 0x20: positions 0xFFFFFFF0 and 0x10
        let body = [0, 0, 0, 2, 0x8f, 0xff, 0xff, 0xff, 0x70, 6, 9, 0x20, 7, 1];
        let odd = with_mixer_track(&silent(), &body);
        let song = Song::parse(&odd).unwrap();
        let ev = |pos, ctrl, value| Event { pos, ctrl, value };
        assert_eq!(
            song.tracks[0].events,
            [ev(0xFFFF_FFF0, 6, 9), ev(0x10, 7, 1)]
        );
        assert_eq!(song.write().unwrap(), odd);

        // every backward step is a wrap, whatever its delta: 0x10 then 0 (delta 0xFFFFFFF0),
        // 0x80000000 then 0 (delta 2^31) and 5 then 4 (delta 2^32 - 1) all write and read back
        for evs in [
            vec![ev(0x10, 6, 9), ev(0, 7, 1)],
            vec![ev(0x8000_0000, 6, 9), ev(0, 7, 1)],
            vec![ev(5, 6, 9), ev(4, 7, 1)],
        ] {
            let mut s = song.clone();
            s.tracks[0].events = evs.clone();
            let bytes = s.write().unwrap();
            let back = Song::parse(&bytes).unwrap();
            assert_eq!(back.tracks[0].events, evs);
            assert_eq!(back.write().unwrap(), bytes);
        }
        // 0x10 then delta 0xFFFFFFF0, as a file holds it, round-trips byte for byte
        let body = [0, 0, 0, 2, 0x10, 6, 9, 0x8f, 0xff, 0xff, 0xff, 0x70, 7, 1];
        let odd = with_mixer_track(&silent(), &body);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.tracks[0].events, [ev(0x10, 6, 9), ev(0, 7, 1)]);
        assert_eq!(song.write().unwrap(), odd);
    }

    #[test]
    fn the_empty_song_writes_and_reads_back() {
        let s = Song::empty();
        let bytes = s.write().unwrap();
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.head.version(), "4.2");
        assert_eq!(back.glob.mod_name, "Standard ReBirth");
        assert_eq!(back.tb303[1].patterns.len(), 32);
        assert_eq!(back.tr909.patterns[31].length, 16);
        assert_eq!(back.write().unwrap(), bytes);
    }

    #[test]
    fn empty_track_is_accepted() {
        let odd = with_mixer_track(&silent(), &[0, 0, 0, 0]);
        let song = Song::parse(&odd).unwrap();
        assert!(song.tracks[0].events.is_empty());
        assert_eq!(song.write().unwrap(), odd);
    }

    #[test]
    fn wrong_model_shapes_are_errors_not_panics() {
        let base = Song::parse(&silent()).unwrap();
        let mut s = base.clone();
        s.delay.values.push(1);
        assert!(s.write().is_err());
        let mut s = base.clone();
        s.pcf.values.clear();
        assert!(s.write().is_err());
        let mut s = base.clone();
        s.tb303[0].patterns.pop();
        assert!(s.write().is_err());
        let mut s = base.clone();
        s.tr909.patterns.pop();
        assert!(s.write().is_err());
        let mut s = base.clone();
        s.tr808.params.pop();
        assert!(s.write().is_err());
        let mut s = base.clone();
        s.glob.mod_name = "x".repeat(65);
        assert!(s.write().is_err());
        // A position below the one before is no error since task-129: the writer stores it as
        // a u32 wrap, which reads back the same; the order of a model's tracks is checked where
        // they are built (orb-ui `document::set_engine_tracks`).
        let mut s = base;
        s.tracks[0].events = vec![
            Event {
                pos: 5,
                ctrl: 0,
                value: 0,
            },
            Event {
                pos: 1,
                ctrl: 0,
                value: 0,
            },
        ];
        let back = Song::parse(&s.write().unwrap()).unwrap();
        assert_eq!(back.tracks[0].events, s.tracks[0].events);
    }

    #[test]
    fn error_tags_are_trimmed_and_escaped() {
        assert_eq!(tag_str(b"PCF "), "PCF");
        assert_eq!(tag_str(&[0xff, b'A', 0, b' ']), "\\xffA\\x00");
        let e = err::<()>("303 ", 7, "x").unwrap_err();
        assert_eq!(e.chunk, "303");
    }

    // ------------------------------------------------------- the fork's chunks

    /// A song with a divergent kit assignment and a rack of one of each module kind.
    fn forked() -> Song {
        let mut song = Song::empty();
        song.rkit = Some(Rkit {
            tr808: KitRef::Mod {
                name: "Acid Test".into(),
            },
            tr909: KitRef::Standard,
        });
        song.rack = Some(Rack {
            entries: vec![
                RackEntry {
                    kind: RackKind::Tb303,
                    id: 1,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Tr808,
                    id: 2,
                    kit: Some(KitRef::Mod {
                        name: "Acid Test".into(),
                    }),
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Tr909,
                    id: 3,
                    kit: Some(KitRef::User {
                        dir: "kits/909-live".into(),
                    }),
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Sampler,
                    id: 4,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Pcf,
                    id: 5,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Delay,
                    id: 6,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Dist,
                    id: 7,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
                RackEntry {
                    kind: RackKind::Comp,
                    id: 8,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                },
            ],
        });
        song
    }

    #[test]
    fn fork_chunks_round_trip_with_their_kits() {
        let mut song = forked();
        song.rgen = Some(Rgen {
            lines: b"baze1.scale=IONIAN\nbaze1.key=C\nbaze1.generated=1\n".to_vec(),
        });
        let bytes = song.write().unwrap();
        // the fork's chunks are the last RB40 items, after TRKL
        let tags: Vec<[u8; 4]> = items(&bytes).into_iter().map(|(t, _)| t).collect();
        assert_eq!(tags[tags.len() - 3], *b"RKIT");
        assert_eq!(tags[tags.len() - 2], *b"RACK");
        assert_eq!(tags[tags.len() - 1], *b"RGEN");
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.rkit, song.rkit);
        assert_eq!(back.rack, song.rack);
        assert_eq!(back.rgen, song.rgen);
        assert_eq!(back.write().unwrap(), bytes);
        assert_eq!(
            back.rkit,
            Some(Rkit {
                tr808: KitRef::Mod {
                    name: "Acid Test".into()
                },
                tr909: KitRef::Standard,
            })
        );
        let entries = &back.rack.unwrap().entries;
        assert_eq!(entries.len(), 8);
        assert_eq!(
            entries[1].kit,
            Some(KitRef::Mod {
                name: "Acid Test".into()
            })
        );
        assert_eq!(
            entries[2].kit,
            Some(KitRef::User {
                dir: "kits/909-live".into()
            })
        );
        assert_eq!(entries[3].kit, None);
    }

    #[test]
    fn an_old_song_loads_without_fork_chunks_and_writes_back_unchanged() {
        let data = silent();
        let song = Song::parse(&data).unwrap();
        assert_eq!(song.rkit, None);
        assert_eq!(song.rack, None);
        assert_eq!(song.rgen, None);
        assert_eq!(song.smpl, None);
        assert_eq!(song.write().unwrap(), data);
    }

    /// SMPL v1 (memory/sampler-909-plano.md §4): a sampler with two lanes of
    /// samples, for the round-trip tests.
    fn smpl_sample() -> Smpl {
        let mut patterns = [0u8; SMPL_PATTERNS_LEN];
        patterns[0] = 1; // pattern 0 shuffles
        patterns[1] = 16;
        patterns[3] = 2; // BD (column 1) on step 0, accent: 2 + 12 * 0 + 1
        patterns[50] = 1; // SD (column 2) on step 4: 2 + 12 * 4 + 2
        let mut params = [0u8; SMPL_PARAMS_LEN];
        params[3] = 100; // BD_LEVEL
        params[4] = 64; // BD_TUNE
        let mut lanes: [Option<SmplLane>; SMPL_LANES] = Default::default();
        lanes[0] = Some(SmplLane {
            name: "kick.wav".into(),
            format: "wav".into(),
            bytes: vec![1, 2, 3, 4],
        });
        lanes[10] = Some(SmplLane {
            name: "ride.flac".into(),
            format: "flac".into(),
            bytes: vec![9, 8, 7],
        });
        Smpl {
            patterns,
            params,
            lanes,
        }
    }

    #[test]
    fn smpl_round_trips_patterns_params_and_samples() {
        let data = silent();
        let mut song = Song::parse(&data).unwrap();
        song.smpl = Some(smpl_sample());
        let bytes = song.write().unwrap();
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.smpl, song.smpl);
        assert_eq!(back.write().unwrap(), bytes);
        // the sampler's chunk sits after the original bytes, like the other
        // fork chunks: the song's own body is untouched
        assert!(bytes[8..].starts_with(&data[8..]));
    }

    #[test]
    fn smpl_keeps_an_unparsable_version_and_a_short_body_as_unknown() {
        let mut song = Song::empty();
        song.smpl = Some(smpl_sample());
        let mut bytes = song.write().unwrap();
        // corrupt the version (the first body byte after the SMPL tag + size)
        let at = bytes
            .windows(4)
            .position(|w| w == b"SMPL")
            .expect("an SMPL chunk")
            + 8;
        bytes[at] = 99;
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.smpl, None);
        assert_eq!(back.write().unwrap(), bytes);
        // a body too short for patterns and params does the same
        let mut it: Vec<Vec<u8>> = items(&silent()).into_iter().map(|(_, b)| b).collect();
        it.push(chunk(b"SMPL", &[1, 0, 0, 0]));
        let odd = assemble(&it);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.smpl, None);
        assert_eq!(song.unknown.len(), 1);
        assert_eq!(song.unknown[0].tag, *b"SMPL");
        assert_eq!(song.write().unwrap(), odd);
    }

    #[test]
    fn a_duplicate_smpl_chunk_is_an_error() {
        let mut it: Vec<Vec<u8>> = items(&silent()).into_iter().map(|(_, b)| b).collect();
        let smpl = smpl_sample();
        it.push(chunk(b"SMPL", &smpl.build().unwrap()));
        it.push(chunk(b"SMPL", &smpl.build().unwrap()));
        assert!(Song::parse(&assemble(&it)).is_err());
    }

    #[test]
    fn bcsh_round_trips_and_an_unknown_mode_is_kept_as_unknown() {
        let mut song = Song::empty();
        song.bcsh = Some(Bcsh {
            enabled: true,
            mode: 2,
            rate: 0.9,
            bits: 4.5,
            mix: 0.75,
            level_db: -6.0,
        });
        let bytes = song.write().unwrap();
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.bcsh, song.bcsh);
        assert_eq!(back.write().unwrap(), bytes);
        // a bad mode: the loader keeps the chunk as unknown, and the save writes
        // it back unchanged
        let mut bad = bytes.clone();
        let at = bad
            .windows(4)
            .position(|w| w == b"BCSH")
            .expect("a BCSH chunk")
            + 8
            + 3;
        bad[at] = 9;
        let back = Song::parse(&bad).unwrap();
        assert_eq!(back.bcsh, None);
        assert_eq!(back.write().unwrap(), bad);
    }

    #[test]
    fn rgen_keeps_an_unparsable_version_byte_for_byte() {
        let mut song = Song::empty();
        song.rgen = Some(Rgen {
            lines: b"baze1.scale=IONIAN\n".to_vec(),
        });
        let mut bytes = song.write().unwrap();
        // corrupt the version (the first body byte after the RGEN tag + size): the
        // loader keeps the chunk as unknown, and the save writes it back unchanged
        let at = bytes
            .windows(4)
            .position(|w| w == b"RGEN")
            .expect("an RGEN chunk")
            + 8;
        bytes[at] = 99;
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.rgen, None);
        assert_eq!(back.write().unwrap(), bytes);
    }

    #[test]
    fn fork_chunks_leave_the_original_bytes_alone() {
        let data = silent();
        let plain = Song::parse(&data).unwrap();
        let mut forked = plain.clone();
        forked.rkit = Some(Rkit {
            tr808: KitRef::Mod {
                name: "Acid Test".into(),
            },
            tr909: KitRef::Standard,
        });
        forked.rack = Some(Rack {
            entries: vec![RackEntry {
                kind: RackKind::Tr808,
                id: 2,
                kit: Some(KitRef::Mod {
                    name: "Acid Test".into(),
                }),
                dedicated: None,
                level: 800,
                pan: 500,
            }],
        });
        let bytes = forked.write().unwrap();
        // the new catalog body starts with the original song's catalog body (the 8-byte
        // CAT header differs: its size grows with the new chunks), then only the new
        // chunks follow
        assert!(bytes[8..].starts_with(&data[8..]));
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.glob, plain.glob);
        assert_eq!(back.mixer, plain.mixer);
        assert_eq!(back.tracks, plain.tracks);
        assert_eq!(back.rkit, forked.rkit);
        assert_eq!(back.rack, forked.rack);
    }

    #[test]
    fn an_unparsable_fork_chunk_is_kept_as_unknown() {
        let data = silent();
        let mut it: Vec<Vec<u8>> = items(&data).into_iter().map(|(_, b)| b).collect();
        // version 99: no fork knows it; the song still loads and keeps the chunk
        let mut body = vec![99, 0];
        body.resize(2 + 2 * KIT_REF_SIZE, 0);
        it.push(chunk(b"RKIT", &body));
        let odd = assemble(&it);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.rkit, None);
        assert_eq!(song.unknown.len(), 1);
        assert_eq!(song.unknown[0].tag, *b"RKIT");
        assert_eq!(song.write().unwrap(), odd);
        // an unknown module kind byte does the same for RACK
        let mut it: Vec<Vec<u8>> = items(&data).into_iter().map(|(_, b)| b).collect();
        it.push(chunk(b"RACK", &[1, 0, 1, 99, 0, 0, 0, 0]));
        let odd = assemble(&it);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.rack, None);
        assert_eq!(song.unknown.len(), 1);
        assert_eq!(song.unknown[0].tag, *b"RACK");
        assert_eq!(song.write().unwrap(), odd);
    }

    #[test]
    fn a_duplicate_fork_chunk_is_an_error() {
        let mut it: Vec<Vec<u8>> = items(&silent()).into_iter().map(|(_, b)| b).collect();
        let rkit = Rkit {
            tr808: KitRef::Standard,
            tr909: KitRef::Standard,
        };
        it.push(chunk(b"RKIT", &rkit.build().unwrap()));
        it.push(chunk(b"RKIT", &rkit.build().unwrap()));
        assert!(Song::parse(&assemble(&it)).is_err());
    }

    /// RACK v2 (Module 5, Passo 5): a module's dedicated rack, its level and its
    /// pan round-trip, and the written chunk reads back byte for byte.
    #[test]
    fn rack_v2_round_trips_with_a_dedicated_rack() {
        let mut song = Song::empty();
        song.rack = Some(Rack {
            entries: vec![RackEntry {
                kind: RackKind::Tb303,
                id: 3,
                kit: None,
                dedicated: Some(DedicatedFx {
                    pcf_enabled: true,
                    pcf_pattern: 7,
                    pcf_mode: 1,
                    pcf_freq: 400,
                    pcf_q: 600,
                    pcf_amt: 800,
                    pcf_dec: 200,
                    delay_enabled: true,
                    delay_steps: 3,
                    delay_triplet: true,
                    delay_pan: 700,
                    delay_feedback: 420,
                    dist_enabled: true,
                    dist_amount: 900,
                    dist_shape: 100,
                    comp_enabled: true,
                    comp_ratio: 300,
                    comp_threshold: 650,
                }),
                level: 900,
                pan: 300,
            }],
        });
        let bytes = song.write().unwrap();
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.rack, song.rack);
        assert_eq!(back.write().unwrap(), bytes);
    }

    /// RACK v1 still reads: no dedicated rack, the mixer's defaults.
    #[test]
    fn rack_v1_reads_without_a_dedicated_rack() {
        // version 1, count 1, kind Tb303, id 1 — no flags, no block, no level/pan
        let body = [1, 0, 1, 0, 1, 0, 0, 0];
        let mut it: Vec<Vec<u8>> = items(&silent()).into_iter().map(|(_, b)| b).collect();
        it.push(chunk(b"RACK", &body));
        let song = Song::parse(&assemble(&it)).unwrap();
        assert_eq!(
            song.rack,
            Some(Rack {
                entries: vec![RackEntry {
                    kind: RackKind::Tb303,
                    id: 1,
                    kit: None,
                    dedicated: None,
                    level: 800,
                    pan: 500,
                }],
            })
        );
    }

    /// RACK v2 with the plugin-patterns flag set is Passo 6's format: the chunk
    /// is kept as unknown, so it survives the save byte for byte.
    #[test]
    fn rack_v2_with_plugin_patterns_is_kept_as_unknown() {
        // version 2, count 1, kind Tb303, id 1, flags bit 1
        let body = [2, 0, 1, 0, 1, 0, 0, 0, 0b10];
        let mut it: Vec<Vec<u8>> = items(&silent()).into_iter().map(|(_, b)| b).collect();
        it.push(chunk(b"RACK", &body));
        let odd = assemble(&it);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.rack, None);
        assert_eq!(song.unknown.len(), 1);
        assert_eq!(song.unknown[0].tag, *b"RACK");
        assert_eq!(song.write().unwrap(), odd);
    }

    /// RFXD (Module 5, Passo 5): the fixed machines' dedicated racks round-trip,
    /// written after RACK.
    #[test]
    fn rfxd_round_trips_after_rack() {
        let mut song = forked();
        song.rfxd = Some(Rfxd {
            entries: vec![
                RfxdEntry {
                    owner: 2,
                    fx: DedicatedFx {
                        dist_enabled: true,
                        dist_amount: 900,
                        ..DedicatedFx::default()
                    },
                },
                RfxdEntry {
                    owner: 4,
                    fx: DedicatedFx {
                        pcf_enabled: true,
                        ..DedicatedFx::default()
                    },
                },
            ],
        });
        let bytes = song.write().unwrap();
        let tags: Vec<[u8; 4]> = items(&bytes).into_iter().map(|(t, _)| t).collect();
        assert_eq!(tags[tags.len() - 3], *b"RKIT");
        assert_eq!(tags[tags.len() - 2], *b"RACK");
        assert_eq!(tags[tags.len() - 1], *b"RFXD");
        let back = Song::parse(&bytes).unwrap();
        assert_eq!(back.rfxd, song.rfxd);
        assert_eq!(back.write().unwrap(), bytes);
    }

    /// An RFXD with an unknown owner is kept as unknown, like any unparsable
    /// fork chunk.
    #[test]
    fn rfxd_with_an_unknown_owner_is_kept_as_unknown() {
        // version 1, count 1, owner 5, then a 28-byte block
        let mut body = vec![1, 0, 1, 5];
        body.resize(4 + DedicatedFx::SIZE, 0);
        let mut it: Vec<Vec<u8>> = items(&silent()).into_iter().map(|(_, b)| b).collect();
        it.push(chunk(b"RFXD", &body));
        let odd = assemble(&it);
        let song = Song::parse(&odd).unwrap();
        assert_eq!(song.rfxd, None);
        assert_eq!(song.unknown.len(), 1);
        assert_eq!(song.unknown[0].tag, *b"RFXD");
        assert_eq!(song.write().unwrap(), odd);
    }
}
