//! Radio mode of the standalone app (ROADMAP §5.11; the web page's Options > Radio
//! Mode, task-338, is the model): keeps opening and playing random songs of the
//! rb-songs / rb-mods collection, one at each loop end. The collection index is the
//! one the web page fetches (`index.json` next to it on the site); the songs and mods
//! come from the index's raw URLs, checked against it and cached on disk next to the
//! settings file. Only the standalone app has it: the plugin has no collection, and
//! the web page has its own (task-338).
//!
//! A pick never repeats the song playing, and a song opened by hand (or a new song)
//! stops the radio. The current song's title and mod are in the status line.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use orb_cli::mods::Kit;

use crate::collection::{self, Index};

/// The collection index, as the web page fetches it (scripts/build-web.sh --index
/// copies it to the site as index.json; docs/web.md section 8).
pub const INDEX_URL: &str = "https://esaaraujo-lab.github.io/Reborn-338/web/index.json";

/// How long a pick may take (the downloads) before radio mode gives up on it and
/// waits for the next loop end (the web's RADIO_PICK_MS, task-338).
const PICK_TIMEOUT: Duration = Duration::from_secs(60);

/// A download's timeout, whole request (the pick's, so a slow song cannot stall the
/// next pick past it).
const FETCH_TIMEOUT: Duration = Duration::from_secs(60);

/// The downloads' folder, next to the settings file (`OpenRB-338/radio-cache` in
/// the configuration folder, or next to `$ORB_UI_CONFIG`).
pub fn cache_dir() -> Option<PathBuf> {
    crate::settings::default_file().and_then(|f| f.parent().map(|d| d.join("radio-cache")))
}

/// The cache file of a collection file: its SHA-256 (base64url, the web's download
/// cache key) with the file's extension (`.rbs`, `.rbm`); the repository path with
/// `/` as `_` when the index has no hash (a file the index cannot check is never
/// downloaded, so this is only a name for a file already there).
fn cache_path(dir: &Path, file: &collection::File) -> PathBuf {
    let ext = Path::new(&file.path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let name = match (file.key(), ext.is_empty()) {
        (Some(k), false) => format!("{k}.{ext}"),
        _ => file.path.replace('/', "_"),
    };
    dir.join(name)
}

/// The cached bytes of a collection file, checked against the index.
fn read_cached(dir: &Path, file: &collection::File) -> Option<Vec<u8>> {
    let bytes = std::fs::read(cache_path(dir, file)).ok()?;
    file.check(&bytes).ok()?;
    Some(bytes)
}

/// Stores `bytes` (already checked) in the cache, then prunes the oldest files
/// until the cache fits the cap (the web's 256 MB, [`collection::CACHE_CAP`]).
fn store_cached(dir: &Path, file: &collection::File, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(cache_path(dir, file), bytes)?;
    prune(dir, collection::CACHE_CAP);
    Ok(())
}

/// Deletes the least recently modified cache files until the folder fits `cap`.
fn prune(dir: &Path, cap: u64) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(SystemTime, PathBuf, u64)> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            m.is_file().then(|| {
                (
                    m.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    e.path(),
                    m.len(),
                )
            })
        })
        .collect();
    let mut total: u64 = entries.iter().map(|e| e.2).sum();
    entries.sort_by_key(|e| e.0);
    for (_, path, size) in entries {
        if total <= cap {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= size;
        }
    }
}

/// The bytes of `url` (a GET with a timeout); an HTTP status that is not 2xx is an
/// error naming it.
fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(FETCH_TIMEOUT))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let res = agent.get(url).call().map_err(|e| format!("{url}: {e}"))?;
    let status = res.status();
    if !(200..300).contains(&status.as_u16()) {
        return Err(format!("{url}: HTTP {status}"));
    }
    res.into_body()
        .read_to_vec()
        .map_err(|e| format!("{url}: {e}"))
}

/// A collection file's bytes: from the disk cache when the index checks them, else
/// from the index's URL, checked and stored.
fn download(file: &collection::File, dir: Option<&Path>) -> Result<Vec<u8>, String> {
    if let Some(d) = dir
        && let Some(b) = read_cached(d, file)
    {
        return Ok(b);
    }
    let url = file.url().ok_or_else(|| {
        format!(
            "{}: the collection index has no download URL for it",
            file.name()
        )
    })?;
    let bytes = fetch(&url)?;
    file.check(&bytes).map_err(|e| e.to_string())?;
    if let Some(d) = dir {
        let _ = store_cached(d, file, &bytes);
    }
    Ok(bytes)
}

/// A small deterministic generator (xorshift64*): the random choice needs no
/// cryptographic randomness, and no new dependency for one number in [0, 1).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

impl Rng {
    pub fn new() -> Self {
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        Self::from_seed(t ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    pub fn from_seed(seed: u64) -> Self {
        Self(seed | 1)
    }

    /// A number in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// What a radio song is, once downloaded: the song's bytes and the file of its mod
/// in the cache (none for the built-in kit).
struct ReadySong {
    pick: u64,
    path: String,
    song: Vec<u8>,
    mod_path: Option<PathBuf>,
}

/// A background download's answer.
enum Msg {
    Index(u64, Result<Index, String>),
    Song(Result<ReadySong, (u64, String)>),
}

/// The index's state.
enum IndexState {
    Idle,
    Loading,
    Ready(Index),
    /// The fetch failed (the error was shown when it happened).
    Failed,
}

/// The song radio mode is playing: its path in the repository (the pick never
/// repeats it).
#[derive(Clone, Debug)]
struct Current {
    path: String,
}

/// Radio mode of the standalone app: on/off, the index, the pick in flight and the
/// song playing. The downloads run on threads; the frame takes their answers.
pub struct Radio {
    pub(crate) on: bool,
    index: IndexState,
    index_gen: u64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    pick: u64,
    picked: Option<(u64, Instant)>,
    play_due: bool,
    prev: Option<(u64, i32, i32, i32)>,
    /// The loop ends the engine counted for the song playing (task-340): the signal
    /// that cannot be missed between two sparse frames. None until the first frame
    /// read it; a new document resets it.
    loops: Option<u32>,
    /// The style the picks are filtered by (task-340): `All` takes every style.
    pub(crate) style: collection::Style,
    seen: u64,
    current: Option<Current>,
    rng: Rng,
}

impl Default for Radio {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            on: false,
            index: IndexState::Idle,
            index_gen: 0,
            tx,
            rx,
            pick: 0,
            picked: None,
            play_due: false,
            prev: None,
            loops: None,
            style: collection::Style::default(),
            seen: 0,
            current: None,
            rng: Rng::new(),
        }
    }
}

/// Fetches the index on a thread; the answer carries `epoch` so a stale fetch (radio
/// mode turned off and on again meanwhile) is ignored. False when the thread could
/// not start.
fn fetch_index(tx: Sender<Msg>, epoch: u64) -> bool {
    std::thread::Builder::new()
        .name("radio-index".into())
        .spawn(move || {
            let r = fetch(INDEX_URL).and_then(|b| {
                let t = String::from_utf8(b).map_err(|e| format!("the index is not UTF-8: {e}"))?;
                Index::parse(&t)
            });
            let _ = tx.send(Msg::Index(epoch, r));
        })
        .is_ok()
}

/// Downloads the pick's song and its mod (when it is not the built-in kit) on a
/// thread. `mod_file` is the collection mod the song resolves to (none for the
/// built-in kit, or a mod the computer's Mods folder has instead). The answer
/// carries `pick` so a stale pick (a skip meanwhile) is ignored. False when the
/// thread could not start.
fn fetch_song(
    tx: Sender<Msg>,
    song: collection::Song,
    mod_file: Option<collection::File>,
    pick: u64,
) -> bool {
    std::thread::Builder::new()
        .name("radio-song".into())
        .spawn(move || {
            let answer = download_song(&song, mod_file.as_ref(), pick);
            let _ = tx.send(Msg::Song(answer));
        })
        .is_ok()
}

fn download_song(
    song: &collection::Song,
    mod_file: Option<&collection::File>,
    pick: u64,
) -> Result<ReadySong, (u64, String)> {
    let err = |e: String| (pick, e);
    let dir = cache_dir();
    let song_bytes = download(&song.file, dir.as_deref()).map_err(err)?;
    let mod_path = match mod_file {
        Some(m) => {
            download(m, dir.as_deref()).map_err(err)?;
            dir.map(|d| cache_path(&d, m))
        }
        None => None,
    };
    Ok(ReadySong {
        pick,
        path: song.file.path.clone(),
        song: song_bytes,
        mod_path,
    })
}

impl crate::app::App {
    /// Options > Radio Mode: turning it on opens a random song of the collection and
    /// plays it; turning it off only stops the picking. A modified song keeps radio
    /// mode off (save it first, or discard the changes).
    pub fn toggle_radio(&mut self) {
        if self.radio.on {
            self.radio_stop();
            return;
        }
        if self.asks_to_save() {
            self.status = Some(
                "Radio Mode cannot start: the song is modified. Save it, or discard the \
                 changes, first."
                    .into(),
            );
            return;
        }
        self.radio.on = true;
        self.radio.prev = None;
        self.radio.loops = None;
        self.radio.play_due = false;
        self.radio.picked = None;
        match &self.radio.index {
            IndexState::Ready(_) => self.radio_pick(),
            IndexState::Loading => {
                self.status = Some("Radio Mode: the collection is still loading…".into());
            }
            IndexState::Idle | IndexState::Failed => {
                self.radio.index_gen += 1;
                let epoch = self.radio.index_gen;
                self.radio.index = IndexState::Loading;
                self.status = Some("Radio Mode: loading the collection…".into());
                if !fetch_index(self.radio.tx.clone(), epoch) {
                    self.radio.index = IndexState::Failed;
                    self.radio.on = false;
                    self.fail("Radio Mode cannot start: could not start the download.");
                }
            }
        }
    }

    /// Turns radio mode off, keeping the index (a later turn-on does not fetch it
    /// again) and the song playing.
    fn radio_stop(&mut self) {
        self.radio.on = false;
        self.radio.picked = None;
        self.radio.play_due = false;
        self.radio.prev = None;
        self.radio.loops = None;
        self.status = Some("Radio Mode off".into());
    }

    /// A song opened by hand (or a new song) stops the radio; its own opens do not
    /// go through here.
    pub(crate) fn radio_stop_on_manual_open(&mut self) {
        if self.radio.on {
            self.radio_stop();
        }
    }

    /// The menu bar's skip button ("Next song"): the next random song now, as a
    /// loop-end switch picks it. A modified song is kept, as at a loop end.
    pub fn radio_next(&mut self) {
        if !self.radio.on {
            return;
        }
        if self.asks_to_save() {
            self.status = Some(
                "Radio Mode keeps this song: it is modified. Save it, or turn Radio Mode off \
                 and on, for the next one"
                    .into(),
            );
            return;
        }
        self.radio_pick();
    }

    /// File > Open Random from Collection: one random song of the collection, without
    /// radio mode. False when no song can open (the reason is in the status line).
    pub fn open_random(&mut self) -> bool {
        if !matches!(self.radio.index, IndexState::Ready(_)) {
            self.ensure_index();
            return false;
        }
        self.radio_pick_once()
    }

    /// Starts the index fetch when radio mode (or a random open) needs it; the frame
    /// picks when it lands. True when the index is already ready.
    fn ensure_index(&mut self) -> bool {
        match &self.radio.index {
            IndexState::Ready(_) => true,
            IndexState::Loading => {
                self.status =
                    Some("The collection index is still loading; try again in a moment".into());
                false
            }
            IndexState::Idle | IndexState::Failed => {
                self.radio.index_gen += 1;
                let epoch = self.radio.index_gen;
                self.radio.index = IndexState::Loading;
                self.status = Some("Loading the collection…".into());
                if !fetch_index(self.radio.tx.clone(), epoch) {
                    self.radio.index = IndexState::Failed;
                    self.fail("The collection is not available: could not start the download.");
                }
                false
            }
        }
    }

    /// Picks the next random song (not the one playing) and downloads it; the frame
    /// adopts it when it lands. Nothing when the index is not ready or no song can
    /// open.
    fn radio_pick(&mut self) {
        if !self.radio.on {
            return;
        }
        self.radio_pick_once();
    }

    /// The pick itself, shared by radio mode and File > Open Random from Collection.
    /// True when a download started.
    fn radio_pick_once(&mut self) -> bool {
        let r = self.radio.rng.next_f64();
        let current = self.radio.current.as_ref().map(|c| c.path.clone());
        // the pick and the mod it resolves to, while the index is borrowed; the
        // download takes owned files, so the borrow ends here
        let picked = {
            let IndexState::Ready(index) = &self.radio.index else {
                return false;
            };
            let mut lookup = |name: &str| self.resolve_mod_file(name).is_ok_and(|m| m.is_some());
            let Some(song) = index
                .random_song(Some(&mut lookup), current.as_deref(), self.radio.style, r)
                .cloned()
            else {
                self.status = Some("No song of the collection can be opened".into());
                return false;
            };
            // the collection mod the song resolves to (none for the built-in kit, or
            // a mod the computer's Mods folder has instead, found at adopt time)
            let mod_file = match song.mod_name.as_deref() {
                Some(name) if name != rbm::standard::NAME => {
                    index.default_mod(&song).map(|m| m.file.clone())
                }
                _ => None,
            };
            (song, mod_file)
        };
        let (song, mod_file) = picked;
        self.radio.pick += 1;
        let pick = self.radio.pick;
        if self.radio.on {
            self.radio.picked = Some((self.doc_serial, Instant::now()));
            self.radio.play_due = true;
        }
        if !fetch_song(self.radio.tx.clone(), song, mod_file, pick) {
            self.radio.picked = None;
            self.radio.play_due = false;
            self.fail("Radio Mode cannot start: could not start the download.");
            return false;
        }
        true
    }

    /// Each frame: the radio's downloads land, the song radio mode opened plays, and
    /// at the loop end of the song playing the next random one opens, unless the song
    /// is modified (then it says so and keeps it). The web's `web_radio_frame`
    /// (task-338), without the page's address and prompt.
    pub(crate) fn radio_frame(&mut self) {
        if self.is_plugin() {
            return;
        }
        while let Ok(msg) = self.radio.rx.try_recv() {
            match msg {
                Msg::Index(epoch, r) => {
                    if epoch != self.radio.index_gen {
                        continue;
                    }
                    match r {
                        Ok(index) => {
                            self.radio.index = IndexState::Ready(index);
                            if self.radio.on {
                                self.radio_pick();
                            }
                        }
                        Err(e) => {
                            self.radio.index = IndexState::Failed;
                            if self.radio.on {
                                self.radio.on = false;
                                self.fail(format!(
                                    "Radio Mode cannot start, the collection is not \
                                     available: {e}"
                                ));
                            } else {
                                self.status = Some(format!("The collection is not available: {e}"));
                            }
                        }
                    }
                }
                Msg::Song(Ok(ready)) => {
                    if ready.pick != self.radio.pick {
                        continue;
                    }
                    self.adopt_radio(ready);
                }
                Msg::Song(Err((pick, e))) => {
                    if pick != self.radio.pick {
                        continue;
                    }
                    self.radio.picked = None;
                    self.radio.play_due = false;
                    self.status = Some(format!("Radio Mode: {e}"));
                }
            }
        }
        if !self.radio.on {
            self.radio.prev = None;
            self.radio.loops = None;
            return;
        }
        if self.radio.seen != self.doc_serial {
            self.radio.seen = self.doc_serial;
            self.radio.picked = None;
            self.radio.loops = None;
            // any song opened while radio mode is on plays at once; not File > New
            // (a new song stops the radio before it opens)
            if self.doc.path.is_some() {
                self.radio.play_due = true;
            }
        } else if self
            .radio
            .picked
            .is_some_and(|(_, t)| t.elapsed() > PICK_TIMEOUT)
        {
            // the pick did not open anything (a failed download, a prompt left open)
            self.radio.picked = None;
            self.radio.play_due = false;
        }
        if self.radio.play_due && self.radio.picked.is_none() {
            // the new song's values are in the panel: a play sent earlier would be undone by
            // the song's own commands
            let ready = self.link.as_mut().is_some_and(|l| {
                let after = l.adopts_after();
                let p = l.player();
                let s = *p.snapshot();
                p.unapplied() == 0 && !s.pending && s.frames > after
            });
            if ready {
                self.radio.play_due = false;
                if !self
                    .link
                    .as_mut()
                    .is_some_and(|l| l.player().snapshot().playing)
                {
                    self.panel.press("transport.play", 0.0);
                }
            }
        }
        let t = &self.panel.transport;
        let (playing, looping, song_mode, position, loop_start, loop_end) = (
            t.playing,
            t.looping,
            t.song_mode,
            t.position,
            t.loop_start,
            t.loop_end,
        );
        // the loop end, counted by the engine (task-340): the position test below misses
        // the wrap when the frames are sparse — a phone's screen off, a throttled page —
        // while the audio keeps looping, so the count is the signal that cannot be missed
        let loop_counted = self
            .link
            .as_mut()
            .map(|l| l.player().snapshot().loops)
            .is_some_and(|n| self.radio.loops.replace(n).is_some_and(|prev| n > prev));
        let cur = (self.doc_serial, position, loop_start, loop_end);
        let prev = self.radio.prev.replace(cur);
        let Some(prev) = prev.filter(|p| p.0 == self.doc_serial) else {
            return;
        };
        if !(playing && looping && song_mode)
            || self.radio.picked.is_some()
            || !(loop_counted || collection::loop_wrapped(prev.1, position, loop_start, loop_end))
        {
            return;
        }
        if self.asks_to_save() {
            self.status = Some(
                "Radio Mode keeps this song: it is modified. Save it, or turn Radio Mode off \
                 and on, for the next one"
                    .into(),
            );
        } else {
            self.radio_pick();
        }
    }

    /// Adopts a downloaded radio song: its mod is the downloaded file in the cache
    /// (the built-in kit when the song names it, or the Mods folder's when the song
    /// has no mod in the collection). The status line says what is playing.
    fn adopt_radio(&mut self, ready: ReadySong) {
        let Ok(opened) = crate::session::open_bytes(&ready.song, &ready.path) else {
            self.radio.picked = None;
            self.radio.play_due = false;
            return;
        };
        let title = opened.source.usri.window_title.clone();
        let title = if title.is_empty() {
            Path::new(&ready.path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| ready.path.clone())
        } else {
            title
        };
        let mod_name = opened.engine.mod_name.clone();
        let forced = ready.mod_path.map(|p| (mod_name.clone(), Kit::Mod(p)));
        self.adopt_as(None, opened, forced);
        self.radio.current = Some(Current { path: ready.path });
        self.status = Some(format!("Radio: {title} — {mod_name}"));
    }
}

#[cfg(test)]
mod tests {
    use sha2::Digest;

    use super::*;

    #[test]
    fn the_generator_stays_in_range_and_differs() {
        let mut r = Rng::from_seed(42);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..1000 {
            let v = r.next_f64();
            assert!((0.0..1.0).contains(&v), "{v}");
            seen.insert(v.to_bits());
        }
        assert!(seen.len() > 900);
        // the same seed gives the same numbers
        let mut a = Rng::from_seed(7);
        let mut b = Rng::from_seed(7);
        for _ in 0..10 {
            assert_eq!(a.next_f64().to_bits(), b.next_f64().to_bits());
        }
    }

    #[test]
    fn the_cache_names_files_by_hash_and_prunes_the_oldest() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let file = |path: &str| collection::File {
            repo: "rb-songs".into(),
            path: path.into(),
            size: Some(3),
            sha256: Some(sha2::Sha256::digest(b"abc").into()),
            raw_base: None,
        };
        let f = file("songs/a.rbs");
        // a file the index cannot check is never read back
        std::fs::write(cache_path(dir, &f), b"abc").unwrap();
        assert_eq!(read_cached(dir, &f).unwrap(), b"abc");
        std::fs::write(cache_path(dir, &f), b"abd").unwrap();
        assert!(read_cached(dir, &f).is_none());
        // the name carries the hash and the extension
        assert!(
            cache_path(dir, &f)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(".rbs")
        );
        // over the cap the oldest goes first
        let big = vec![0u8; 100];
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            let p = dir.join(name);
            std::fs::write(&p, &big).unwrap();
            let t = SystemTime::now() - Duration::from_secs(30 - i as u64 * 10);
            std::fs::File::options()
                .write(true)
                .open(&p)
                .unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(t))
                .unwrap();
        }
        prune(dir, 250);
        assert!(!dir.join("a").exists());
        assert!(dir.join("b").exists() && dir.join("c").exists());
        // store_cached writes and prunes
        store_cached(dir, &f, b"abc").unwrap();
        assert_eq!(read_cached(dir, &f).unwrap(), b"abc");
    }

    /// The pick respects the style filter (task-340): the three test songs are 120 bpm,
    /// so they are House by the tempo band, and no Techno pick exists among them.
    #[test]
    fn the_pick_respects_the_style_filter() {
        let mut index = Index::default();
        for name in ["a", "b", "c"] {
            index.songs.push(collection::Song {
                file: collection::File {
                    repo: "rb-songs".into(),
                    path: format!("songs/{name}.rbs"),
                    size: Some(1),
                    sha256: Some([0; 32]),
                    raw_base: None,
                },
                error: None,
                title: None,
                mod_name: Some(rbm::standard::NAME.into()),
                mod_variants: vec![],
                play: Some(collection::PlayFacts {
                    song_mode: true,
                    loop_on: true,
                    loop_bars: 60,
                    tempo_bpm: 120.0,
                }),
            });
        }
        assert!(
            index
                .random_song(None, None, collection::Style::House, 0.5)
                .is_some()
        );
        assert!(
            index
                .random_song(None, None, collection::Style::Techno, 0.5)
                .is_none()
        );
    }

    /// The loop end advances the radio even when the frames are sparse (task-340): the
    /// engine wraps while no frame runs, and the counted loops are the signal that the
    /// next song opens and plays. The position test alone cannot fire here: the last
    /// frame before the silence saw the position early in the loop, far from the last
    /// bar.
    #[test]
    fn the_radio_advances_on_sparse_frames() {
        use std::sync::Arc;

        use orb_engine::tables::Tables;
        use orb_player::{Audio, CALL_FRAMES};

        /// Calm with a 2-bar loop (4 s at 120 BPM), song mode, the loop on.
        fn looped(data: &[u8]) -> Vec<u8> {
            let mut song = rbs::Song::parse(data).unwrap();
            song.globals.song_mode = 1;
            song.globals.loop_on = 1;
            song.globals.loop_start = 0;
            song.globals.loop_end = 1536;
            song.globals.tempo = 120_000;
            song.write().unwrap()
        }

        fn calls(audio: &mut Audio, n: usize) {
            let mut out = vec![0i16; 2 * CALL_FRAMES];
            for _ in 0..n {
                audio.render_i16(&mut out);
            }
        }

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let calm = std::fs::read(root.join("tests/songs/shipped/Calm.rbs")).unwrap();
        let a = looped(&calm);
        let b = a.clone();

        let samples = Some(rbm::standard::builtin_samples());
        let (mut link, mut audio) =
            crate::link::Link::new(Arc::new(Tables::new()), samples.clone());
        let mut panel = crate::model::Panel::new();
        let opened = crate::session::open_bytes(&a, "songs/a.rbs").unwrap();
        link.load(&opened.engine, samples, &mut panel).unwrap();
        let mut app = crate::app::App::with_link(panel, link, None);
        app.audio_health = Some(orb_player::output::Health::started());

        // the index holds only B: the next song. Its download fails fast (a refused
        // address): the test answers the pick itself, as the download thread would.
        let mut index = Index::default();
        index.songs.push(collection::Song {
            file: collection::File {
                repo: "rb-songs".into(),
                path: "songs/b.rbs".into(),
                size: Some(b.len() as u64),
                sha256: Some(sha2::Sha256::digest(&b).into()),
                raw_base: Some("http://127.0.0.1:9/".into()),
            },
            error: None,
            title: None,
            mod_name: Some(rbm::standard::NAME.into()),
            mod_variants: vec![],
            play: Some(collection::PlayFacts {
                song_mode: true,
                loop_on: true,
                loop_bars: 60,
                tempo_bpm: 120.0,
            }),
        });
        app.radio.index = IndexState::Ready(index);
        app.radio.on = true;
        app.radio.seen = app.doc_serial;
        app.radio.prev = None;
        app.radio.loops = None;

        // play A: a few calls put the position early in the loop, and the first frame
        // reads loops == 0
        app.panel.press("transport.play", 0.0);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        calls(&mut audio, 5);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        app.radio_frame();
        assert!(app.panel.transport.playing);
        assert_eq!(app.radio.loops, Some(0));
        let early = app.panel.transport.position;
        assert!(early < 768, "early in the loop: {early}");

        // the screen off: 7 s of audio, a whole loop end, with no frame at all
        calls(&mut audio, 300);
        app.link.as_mut().unwrap().sync(&mut app.panel);
        assert_eq!(app.radio.loops, Some(0), "no frame read the wrap yet");
        app.radio_frame();
        assert!(
            app.radio.picked.is_some(),
            "the wrap was counted, a pick issued"
        );
        assert_eq!(app.radio.pick, 1);

        // the download thread's answer (a refused fetch) is spent, so it cannot undo
        // the adoption below; then the test answers the pick as the thread would
        let _ = app.radio.rx.recv_timeout(std::time::Duration::from_secs(2));
        app.radio
            .tx
            .send(Msg::Song(Ok(ReadySong {
                pick: app.radio.pick,
                path: "songs/b.rbs".into(),
                song: b,
                mod_path: None,
            })))
            .unwrap();
        app.radio_frame();
        assert!(
            app.doc
                .path
                .as_deref()
                .is_some_and(|p| p.ends_with("b.rbs")),
            "B opened: {:?}",
            app.doc.path
        );
        for _ in 0..10 {
            calls(&mut audio, 2);
            app.link.as_mut().unwrap().sync(&mut app.panel);
            app.radio_frame();
            if app.panel.transport.playing {
                break;
            }
        }
        assert!(app.panel.transport.playing, "the next song plays");
    }

    #[test]
    fn the_pick_never_repeats_the_song_playing() {
        let mut index = Index::default();
        for (i, name) in ["a", "b", "c"].iter().enumerate() {
            index.songs.push(collection::Song {
                file: collection::File {
                    repo: "rb-songs".into(),
                    path: format!("songs/{name}.rbs"),
                    size: Some(1),
                    sha256: Some([0; 32]),
                    raw_base: None,
                },
                error: None,
                title: None,
                mod_name: Some(rbm::standard::NAME.into()),
                mod_variants: vec![],
                play: Some(collection::PlayFacts {
                    song_mode: true,
                    loop_on: true,
                    loop_bars: 60,
                    tempo_bpm: 120.0,
                }),
            });
            let _ = i;
        }
        let mut rng = Rng::from_seed(1);
        let mut last: Option<String> = None;
        for _ in 0..50 {
            let s = index
                .random_song(
                    None,
                    last.as_deref(),
                    collection::Style::All,
                    rng.next_f64(),
                )
                .unwrap();
            assert_ne!(Some(&s.file.path), last.as_ref());
            last = Some(s.file.path.clone());
        }
    }
}
