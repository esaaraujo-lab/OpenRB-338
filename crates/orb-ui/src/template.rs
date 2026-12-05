//! The template of a new song (task-288, extended by midi-to-303-patterns):
//! the factory pattern bank — 32 ready patterns per row (A1..D8), converted
//! from the MIDIs of Elton's Hard Techno library by tools/midi_to_patterns.py.
//! Every other pattern stays empty, and knobs and settings stay as a new
//! song has them.
//!
//! The patterns are `assets/patterns/factory-bank.json`: one entry per slot,
//! each a pattern in the Edit > Copy Pattern format (task-319's clipboard
//! document) ([`crate::pattern_json`]), with the slot, the source loop and
//! the source file. The file is embedded and parsed when a new song is
//! made. This is a UI template over the engine's empty song
//! (`rbs::Song::empty`, the CLI and the corpus are not changed); a song
//! opened from a file does not get it.

use orb_engine::frame::Engine;
use orb_engine::song::Device;

use crate::pattern_json;

/// The factory bank, one entry per slot.
const BANK: &str = include_str!("../../../assets/patterns/factory-bank.json");

/// The devices of the four rows.
const ROWS: [Device; 4] = [
    Device::Tb303_1,
    Device::Tb303_2,
    Device::Tr808,
    Device::Tr909,
];

/// A bank entry: the row, the pattern slot (0..32) and the pattern bytes
/// (98 for a 303, 194 for a drum machine).
pub struct Entry {
    pub row: usize,
    pub slot: usize,
    pub bytes: Vec<u8>,
}

/// The bank's entries, in slot order.
pub fn entries() -> Vec<Entry> {
    let bank: serde_json::Value =
        serde_json::from_str(BANK).expect("the factory bank parses");
    let list = bank["entries"]
        .as_array()
        .expect("the factory bank holds entries");
    let mut out = Vec::with_capacity(list.len());
    for entry in list {
        let slot = entry["slot"].as_str().expect("an entry holds a slot");
        let (row_name, slot_name) = slot.split_once('/').expect("a slot names a row");
        let row = match row_name {
            "303-1" => 0,
            "303-2" => 1,
            "808" => 2,
            "909" => 3,
            other => panic!("the factory bank names a row {other}"),
        };
        let bytes = slot_name.as_bytes();
        assert_eq!(bytes.len(), 2, "a slot is a bank letter and a digit");
        let bank_index = (bytes[0] - b'A') as usize;
        let number = (bytes[1] - b'1') as usize;
        assert!(bank_index < 4 && number < 8, "a slot is A1..D8");
        let text = serde_json::to_string(&entry["pattern"]).expect("a pattern writes");
        let p = pattern_json::parse_for(&text, pattern_json::device_of_row(row))
            .expect("the factory bank's patterns parse");
        assert_eq!(
            p.device,
            pattern_json::device_of_row(row),
            "the factory bank's row {row} holds its own device"
        );
        out.push(Entry {
            row,
            slot: bank_index * 8 + number,
            bytes: p.bytes,
        });
    }
    out.sort_by_key(|e| (e.row, e.slot));
    out
}

/// Puts the template into each row of `e`, an engine of a new empty song.
pub fn apply(e: &mut Engine) {
    for entry in entries() {
        e.pattern(ROWS[entry.row], entry.slot, &entry.bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every bank entry parses for its row, names a slot A1..D8, and no
    /// slot is filled twice.
    #[test]
    fn entries_parse_and_slots_are_unique() {
        let entries = entries();
        assert!(!entries.is_empty(), "the factory bank is not empty");
        let mut seen = std::collections::HashSet::new();
        for e in &entries {
            assert_eq!(
                e.bytes.len(),
                if e.row < 2 { 98 } else { 194 },
                "row {} slot {}",
                e.row,
                e.slot
            );
            assert!(seen.insert((e.row, e.slot)), "a slot is filled twice");
        }
    }

    /// A1 of each row is exactly the pattern the bank entry holds: the
    /// bytes the template applies parse back from the entry's text.
    /// (The bank is generated data, so there is no SHA-256 pin here as
    /// task-288 had for its hand-written files; the committed JSON is the
    /// pin, and git shows any change to it.)
    #[test]
    fn a1_is_the_bank_first_pattern() {
        let bank: serde_json::Value =
            serde_json::from_str(BANK).expect("the factory bank parses");
        let list = bank["entries"].as_array().unwrap();
        let all = entries();
        for (r, prefix) in ["303-1/A1", "303-2/A1", "808/A1", "909/A1"]
            .iter()
            .enumerate()
        {
            let Some(entry) = list.iter().find(|e| e["slot"].as_str().unwrap() == *prefix)
            else {
                continue;
            };
            let text = serde_json::to_string(&entry["pattern"]).unwrap();
            assert_eq!(
                pattern_json::parse_for(&text, pattern_json::device_of_row(r))
                    .unwrap()
                    .bytes,
                all.iter()
                    .find(|e| e.row == r && e.slot == 0)
                    .unwrap()
                    .bytes,
                "row {r}"
            );
        }
    }
}
