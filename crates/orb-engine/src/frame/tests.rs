use std::sync::{Arc, OnceLock};

use super::export::{CHUNK_FRAMES, ExportRange, chunk_sizes, frame_count};
use super::*;
use crate::test_cell::{Rc, RefCell};

fn tables() -> Arc<Tables> {
    static T: OnceLock<Arc<Tables>> = OnceLock::new();
    T.get_or_init(|| Arc::new(Tables::new())).clone()
}

type Log = Rc<RefCell<Vec<String>>>;

/// A source that writes a constant.
struct Const(f32);
impl SongDevice for Const {}
impl ChannelDevice for Const {
    fn process(&mut self, bus: &mut Block, _ctx: &BlockContext) {
        bus.fill(self.0);
    }
}

/// A source whose samples differ in every block: `(64k + i) / 8192` in block k.
struct Ramp(u32);
impl SongDevice for Ramp {}
impl ChannelDevice for Ramp {
    fn process(&mut self, bus: &mut Block, _ctx: &BlockContext) {
        for (i, x) in bus.iter_mut().enumerate() {
            *x = ((self.0 * 64 + i as u32) % 8192) as f32 / 8192.0;
        }
        self.0 += 1;
    }
}

/// An insert that applies `f` and logs its calls.
struct Op {
    name: &'static str,
    f: fn(f32) -> f32,
    log: Log,
}
impl InsertEffect for Op {
    fn process(&mut self, bus: &mut Block, _ctx: &BlockContext) {
        self.log.borrow_mut().push(self.name.to_string());
        for x in bus.iter_mut() {
            *x = (self.f)(*x);
        }
    }
    fn process_stereo(&mut self, _l: &mut Block, _r: &mut Block, _ctx: &BlockContext) {
        self.log.borrow_mut().push(format!("{}.stereo", self.name));
    }
    fn update(&mut self, _ctx: &BlockContext) {
        self.log.borrow_mut().push(format!("{}.update", self.name));
    }
}
impl SongDevice for Op {
    fn reset(&mut self) {
        self.log.borrow_mut().push(format!("{}.reset", self.name));
    }
}

/// A send effect that records the send bus it gets, then refills it like the delay.
struct Recorder {
    seen: Rc<RefCell<Vec<Block>>>,
    log: Log,
}
impl SongDevice for Recorder {}
impl SendEffect for Recorder {
    fn process(&mut self, send: &mut Block, _l: &mut Block, _r: &mut Block, _ctx: &BlockContext) {
        self.seen.borrow_mut().push(*send);
        self.log.borrow_mut().push("delay".into());
        send.fill(GUARD);
    }
}

fn engine_with(devices: Devices, state: EngineState) -> Engine {
    Engine::with_state(tables(), devices, state)
}

/// A state with every gain, target and send at zero and the master at a steady 1.0, outside the
/// update phase.
fn quiet_state() -> EngineState {
    let mut s = EngineState::default();
    s.mixer.counter = 1;
    for ch in &mut s.mixer.channels {
        *ch = ChannelState {
            target_l: 0.0,
            target_r: 0.0,
            gain_l: 0.0,
            gain_r: 0.0,
            send: 0.0,
            ..ChannelState::default()
        };
    }
    s
}

fn block_once(e: &mut Engine) -> (Block, Block) {
    let mut l = [0.0; BLOCK];
    let mut r = [0.0; BLOCK];
    e.frame.block(&mut l, &mut r).unwrap();
    (l, r)
}

#[test]
fn constants_decode() {
    assert_eq!(GUARD, 1e-6f32);
    assert_eq!(KEEP, 0.93);
    assert_eq!(TAKE, 0.07);
    assert_eq!(RAMP, 1.0 / 32.0);
    assert_eq!(CLAMP_HI, 32767.0);
    assert_eq!(CLAMP_LO, -32768.0);
    assert_eq!(METER_DECAY, 0.92f32);
    assert_eq!(VINTAGE_OFFSET, 1e-6f32 as f64);
}

#[test]
fn int16_conversion() {
    let cases: [(f32, i16); 14] = [
        (0.0, 0),
        (GUARD, 0),
        (-GUARD, 0),
        (0.5, 16384),
        (-0.5, -16384),
        (1.0 / 32768.0, 1),
        (-1.0 / 32768.0, -1),
        (0.99999 / 32768.0, 0),
        (-1.99 / 32768.0, -1),
        (32767.5 / 32768.0, 32767),
        (1.0, 32767),
        (7.0, 32767),
        (-1.0, -32768),
        (-7.0, -32768),
    ];
    for (f, want) in cases {
        assert_eq!(to_i16(f), want, "{f:e}");
    }
    assert_eq!(to_i16(f32::NAN), -32768);
}

#[test]
fn constructor_state() {
    let e = Engine::new(tables(), Devices::placeholders());
    let t = &tables().level;
    let s = &e.frame.state;
    assert_eq!(s.counter, 10);
    assert_eq!(s.master, 1.0);
    assert_eq!(
        s.master_target,
        (2.0 * t[100] as f64 + 1e-6f32 as f64) as f32
    );
    for ch in &s.channels {
        let tgt = (1e-6f32 as f64 + t[100] as f64) as f32;
        assert_eq!((ch.target_l, ch.target_r), (tgt, tgt));
        assert_eq!((ch.gain_l, ch.gain_r), (GUARD, GUARD));
        assert_eq!(ch.send, GUARD);
        assert_eq!(ch.routing, Routing::default());
    }
    assert_eq!(e.output.leftover_pos, 0);
}

/// The tick-0 events of track `t` after the song ctor, as `(ctrl, value)` in controller order.
fn ctor_events(e: &Engine, t: usize) -> Vec<(u8, u8)> {
    let events = e.frame.seq.events(t);
    assert!(events.iter().all(|ev| ev.tick == 0));
    let mut v: Vec<_> = events.iter().map(|ev| (ev.ctrl, ev.value)).collect();
    v.sort();
    v
}

/// The ctor default of every automatable controller, as the song ctor's slot 8 calls put them
/// into the tracks (`docs/song_load.md` section 4.9): the parameter-default functions
/// `sub_10019CC0` / `sub_10019D50` (mixer), `sub_10018C20` (303), `sub_10019AB0` (delay),
/// `sub_10019B30` (distortion), `sub_10019C10` (PCF) and `sub_10019B90` (compressor), read in
/// the disassembly (task-034). The drum machines need samples; their default tables are pinned
/// by `init_track_holds_the_ctor_defaults` in `tr808::tests` and `tr909::tests`.
#[test]
fn constructor_tracks_hold_the_defaults() {
    let e = Engine::new(tables(), Devices::implemented(None));
    let mut mixer = vec![(1, 0), (2, 0)];
    for c in 0..4u8 {
        mixer.extend([
            (6 + 6 * c, 100),
            (7 + 6 * c, 64),
            (8 + 6 * c, 0),
            (9 + 6 * c, 0),
        ]);
    }
    let seq = |v: &[u8]| {
        v.iter()
            .enumerate()
            .map(|(c, &x)| (c as u8, x))
            .collect::<Vec<_>>()
    };
    assert_eq!(ctor_events(&e, 0), mixer);
    for t in [1, 2] {
        assert_eq!(ctor_events(&e, t), seq(&[1, 0, 64, 20, 90, 20, 100, 64, 0]));
    }
    assert_eq!(ctor_events(&e, 5), seq(&[1, 3, 1, 80, 64]));
    assert_eq!(ctor_events(&e, 6), seq(&[1, 70, 0]));
    assert_eq!(ctor_events(&e, 7), seq(&[1, 70, 64, 40, 24, 90, 1]));
    assert_eq!(ctor_events(&e, 8), seq(&[1, 70, 64]));
}

/// In song mode a mixer controller with no tick-0 event in the song returns to its ctor value
/// when the position goes back before its first event: the mixer's slot 8 (0x100160F0) put
/// that value at tick 0 of the track, and the chase finds it.
#[test]
fn song_mode_chase_restores_the_mixer_ctor_values() {
    let mut e = Engine::new(tables(), Devices::placeholders());
    let f = &mut e.frame;
    f.seq.set_song_mode(1, &mut f.devices);
    let events = [song::TrackEvent {
        tick: 768,
        ctrl: 6,
        value: 50,
    }];
    assert!(f.seq.add_events(0, &events));
    f.seq.locate(768, &mut f.devices);
    assert_eq!(f.devices.mixer.live.channels[0].level, 50);
    f.seq.locate(0, &mut f.devices);
    assert_eq!(f.devices.mixer.live.channels[0].level, 100);
}

/// The load sends each track in the song's batches, and a batch the pool refuses ends it
/// (`sub_10021010`; the exe throws `XOutOfMemory` and sends nothing more): the batches before
/// it stay, the later ones and msg 32 are not sent. The split decides: one batch of the whole
/// track would be refused at once.
#[test]
fn load_stops_at_a_refused_batch() {
    // after tick 0 (the ctor's events) on tracks of quantisation 1: every event takes a node
    let ev = |i: u32| song::TrackEvent {
        tick: 24 * (i / 128 + 1),
        ctrl: (i % 128) as u8,
        value: 1,
    };
    let mut s = crate::load::convert(&rbs::Song::empty()).unwrap();
    // playing, so that msg 36's stop does not prune the fill's repeated values
    s.globals.play = 1;
    s.tracks = Default::default();
    s.tracks[0] = vec![song::TrackEvent {
        tick: 24,
        ctrl: 6,
        value: 3,
    }];
    s.tracks[5] = (0..2000).map(ev).collect();
    s.tracks[6] = (0..5).map(ev).collect();
    let fresh = || {
        let mut e = Engine::new(tables(), Devices::placeholders());
        // another list holds all but 1500 nodes (in the DLL: the other songs of the process)
        let free = e.frame.seq.free_nodes();
        let fill: Vec<_> = (0..(free - 1500) as u32).map(ev).collect();
        assert!(e.frame.seq.add_events(8, &fill));
        assert_eq!(e.frame.seq.free_nodes(), 1500);
        e
    };
    let batch = |track, len| song::Batch { track, len };
    let events = |e: &Engine, t| e.frame.seq.events(t).len();
    // the exe's plan: track 0, then 1284 + 716 events of track 5, then track 6
    s.batches = vec![batch(0, 1), batch(5, 1284), batch(5, 716), batch(6, 5)];
    let mut e = fresh();
    let before = [0, 5, 6].map(|t| events(&e, t));
    let want = LoadRefused {
        track: 5,
        first: 1284,
        count: 716,
        free: 1500 - 1 - 1284,
    };
    assert_eq!(e.load(&s), Err(want));
    assert_eq!(e.load_refused(), Some(&want));
    assert_eq!(events(&e, 0), before[0] + 1);
    assert_eq!(events(&e, 5), before[1] + 1284);
    assert_eq!(events(&e, 6), before[2]);
    assert_eq!(e.frame.seq.free_nodes(), 215);
    // no plan: one batch per track, and track 5's 2000 are refused whole
    s.batches.clear();
    let mut e = fresh();
    let err = e.load(&s).unwrap_err();
    assert_eq!(
        (err.track, err.first, err.count, err.free),
        (5, 0, 2000, 1499)
    );
    assert_eq!(events(&e, 5), before[1]);
    // a plan that leaves events over sends them as one more batch per track
    s.tracks[5].truncate(1000);
    s.batches = vec![batch(5, 600)];
    let mut e = fresh();
    assert_eq!(e.load(&s), Ok(()));
    assert_eq!(e.load_refused(), None);
    assert_eq!(events(&e, 5), before[1] + 1000);
    assert_eq!(events(&e, 6), before[2] + 5);
    assert_eq!(e.frame.seq.free_nodes(), 1500 - 1 - 1000 - 5);
}

/// A file of more than 100000 events, read by the loader into batches of 1284 file events:
/// the load stops at the first batch longer than the free count, on a batch boundary.
#[test]
fn a_file_above_the_pool_is_refused() {
    // values alternate per position, so that no stop prune frees nodes
    let events = |n: u32, ctrls: [u8; 2]| -> Vec<rbs::Event> {
        (0..n)
            .map(|i| rbs::Event {
                pos: i / 2,
                ctrl: ctrls[(i % 2) as usize],
                value: (i / 2 % 2) as u8 + 1,
            })
            .collect()
    };
    let mut f = rbs::Song::empty();
    // delay feedback and pan, distortion amount and shape
    f.tracks[5].events = events(60_000, [3, 4]);
    f.tracks[6].events = events(41_000, [1, 2]);
    let s = crate::load::convert(&f).unwrap();
    assert_eq!(s.tracks[5].len() + s.tracks[6].len(), 101_000);
    let mut e = Engine::new(tables(), Devices::placeholders());
    let ctor = e.frame.seq.events(6).len();
    let err = e.load(&s).unwrap_err();
    // track 5's 47 batches and track 6's 31 full ones pass; its last, of 1196, is refused
    assert_eq!(
        (err.track, err.first, err.count),
        (6, 31 * 1284, 41_000 % 1284)
    );
    assert!(err.free < err.count);
    assert_eq!(e.frame.seq.events(6).len(), ctor + 31 * 1284);
    assert_eq!(e.frame.seq.free_nodes(), err.free as usize);
    // half of it loads
    f.tracks[6].events.clear();
    let s = crate::load::convert(&f).unwrap();
    let mut e = Engine::new(tables(), Devices::placeholders());
    assert_eq!(e.load(&s), Ok(()));
}

#[test]
fn pan_law_and_sends() {
    let mut e = engine_with(Devices::placeholders(), EngineState::default());
    let t = tables().level;
    let g = 1e-6f32 as f64;
    let p = &mut e.frame.devices.mixer.live;
    p.master = 127;
    p.channels[0] = ChannelParams {
        enabled: 1,
        level: 127,
        pan: 0,
        send: 127,
        dist: 0,
    };
    p.channels[1] = ChannelParams {
        enabled: 1,
        level: 127,
        pan: 127,
        send: 64,
        dist: 0,
    };
    p.channels[2] = ChannelParams {
        enabled: 0,
        level: 127,
        pan: 64,
        send: 127,
        dist: 0,
    };
    p.channels[3] = ChannelParams {
        enabled: 1,
        level: 100,
        pan: 96,
        send: 0,
        dist: 0,
    };
    e.frame.mixer_update();
    let c = &e.frame.state.channels;
    // hard left: d = -64, q = 128, R = T[0] = 0
    assert_eq!(c[0].target_l, (g + 1.0) as f32);
    assert_eq!(c[0].target_r, GUARD);
    assert_eq!(c[0].send, (1.0 + g) as f32);
    // hard right: d = 63, q = 124, L = T[127 - 124]
    assert_eq!(c[1].target_l, (g + t[3] as f64) as f32);
    assert_eq!(c[1].target_r, (g + 1.0) as f32);
    assert_eq!(c[1].send, (t[64] as f64 + g) as f32);
    // off: the level is 0
    assert_eq!(
        (c[2].target_l, c[2].target_r, c[2].send),
        (GUARD, GUARD, GUARD)
    );
    // d = 32, q = 32: L = T[100 - 32]
    assert_eq!(c[3].target_l, (g + t[68] as f64) as f32);
    assert_eq!(c[3].target_r, (g + t[100] as f64) as f32);
    assert_eq!(e.frame.state.master_target, (2.0 + g) as f32);

    // Vintage: (PAN.L + PAN.R) * T[send] * 0.5 + 1e-6
    e.frame.vintage = true;
    e.frame.mixer_update();
    let c = &e.frame.state.channels;
    assert_eq!(c[0].send, (1.0 * 0.5 + g) as f32);
    assert_eq!(
        c[1].send,
        ((t[3] as f64 + 1.0) * t[64] as f64 * 0.5 + g) as f32
    );
    assert_eq!(c[3].send, GUARD);
}

#[test]
fn smoothing_and_ramp() {
    let mut d = Devices::placeholders();
    d.channels[0] = Box::new(Const(1.0));
    let mut s = quiet_state();
    s.mixer.channels[0].target_l = 1.0;
    s.mixer.channels[0].target_r = 0.5;
    let mut e = engine_with(d, s);
    let (l, r) = block_once(&mut e);
    let ch = &e.frame.state.channels[0];
    // new = 0*0.93 + target*0.07, stored as f32
    assert_eq!(ch.gain_l, 0.07f64 as f32);
    assert_eq!(ch.gain_r, (0.5 * 0.07f64) as f32);
    // the master: 1*0.93 + 1*0.07, unrounded
    let m = 0.93f64 + 0.07;
    // pair p uses the gain after p steps of 0.07/32 (the ramp starts at the old gain)
    let (dl, dr) = (0.07 / 32.0, 0.5 * 0.07 / 32.0);
    let (mut gl, mut gr) = (0.0f64, 0.0f64);
    for p in 0..32 {
        let want_l = ((gl + 1e-6f32 as f64) as f32 as f64 * m) as f32;
        let want_r = ((gr + 1e-6f32 as f64) as f32 as f64 * m) as f32;
        assert_eq!((l[2 * p], l[2 * p + 1]), (want_l, want_l), "pair {p}");
        assert_eq!((r[2 * p], r[2 * p + 1]), (want_r, want_r), "pair {p}");
        gl += dl;
        gr += dr;
    }
    assert_eq!(l[0], GUARD);
    // the last pair: 31 steps, 0.0678125 (+ 1e-6), not yet the stored 0.07
    assert!((l[63] as f64 - 0.0678135).abs() < 1e-7);
    // the next block ramps from the stored f32, towards 0.07 + 0.07*0.93
    let (l2, _) = block_once(&mut e);
    assert_eq!(
        l2[0],
        ((0.07f32 as f64 + 1e-6f32 as f64) as f32 as f64 * m) as f32
    );
}

#[test]
fn smoothing_settles_on_an_f32_fixed_point() {
    let mut d = Devices::placeholders();
    d.channels[0] = Box::new(Const(0.25));
    let mut s = quiet_state();
    s.mixer.channels[0].target_l = 0.8;
    let mut e = engine_with(d, s);
    for _ in 0..2000 {
        block_once(&mut e);
    }
    // (the updates have replaced the target by the default level's)
    let ch = e.frame.state.channels[0];
    let g = ch.gain_l;
    assert_eq!(((g as f64) * 0.93 + ch.target_l as f64 * 0.07) as f32, g);
    assert!((g - ch.target_l).abs() < 1e-6);
}

#[test]
fn send_accumulation() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log: Log = Rc::default();
    let mut d = Devices::placeholders();
    d.channels[0] = Box::new(Const(0.5));
    d.channels[2] = Box::new(Const(-0.75));
    d.delay = Box::new(Recorder {
        seen: seen.clone(),
        log: log.clone(),
    });
    let mut s = quiet_state();
    s.mixer.channels[0].send = 0.25;
    s.mixer.channels[2].send = 0.5;
    let mut e = engine_with(d, s);
    block_once(&mut e);
    block_once(&mut e);
    let seen = seen.borrow();
    // from the guard: ((1e-6 + 0.5*0.25) + 0*1e-6) + (-0.75*0.5), each sum stored as f32
    let a = (0.125 + 1e-6f32 as f64) as f32;
    let want = (-0.375 + a as f64) as f32;
    assert_eq!(seen[0], [want; BLOCK]);
    // the send effect refilled the bus, so the second block starts from the guard again
    assert_eq!(seen[1], seen[0]);
}

#[test]
fn routing_order() {
    let log: Log = Rc::default();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut d = Devices::placeholders();
    d.channels[1] = Box::new(Const(0.0));
    d.dist = Box::new(Op {
        name: "dist",
        f: |x| x + 1.0,
        log: log.clone(),
    });
    d.pcf = Box::new(Op {
        name: "pcf",
        f: |x| x * 2.0,
        log: log.clone(),
    });
    d.comp = Box::new(Op {
        name: "comp",
        f: |x| x + 3.0,
        log: log.clone(),
    });
    d.delay = Box::new(Recorder {
        seen: seen.clone(),
        log: log.clone(),
    });
    let mut e = engine_with(d, quiet_state());
    e.frame.devices.mixer.live.channels[1].dist = 1;
    e.frame.devices.mixer.live.pcf_id = 2; // channel 1
    e.frame.devices.mixer.live.comp_id = 3; // channel 1
    e.frame.mixer_update();
    assert_eq!(*log.borrow(), ["dist.update", "pcf.update", "comp.update"]);
    let r = e.frame.state.channels.map(|c| c.routing);
    assert_eq!(
        r[1],
        Routing {
            dist: true,
            pcf: true,
            comp: true
        }
    );
    assert_eq!(r[0], Routing::default());
    assert!(!e.frame.state.master_comp);
    // the update set the send gains; give channel 1 a unit send and nothing else
    for ch in &mut e.frame.state.channels {
        ch.send = 0.0;
    }
    e.frame.state.channels[1].send = 1.0;
    log.borrow_mut().clear();
    block_once(&mut e);
    assert_eq!(*log.borrow(), ["dist", "pcf", "comp", "delay"]);
    // Dist, then PCF, then Comp: ((0 + 1) * 2) + 3
    assert_eq!(seen.borrow()[0][0], (5.0 + 1e-6f32 as f64) as f32);

    // the compressor on the master runs after the send effect
    e.frame.devices.mixer.live.comp_id = 1;
    e.frame.devices.mixer.live.channels[1].dist = 0;
    e.frame.mixer_update();
    assert!(e.frame.state.master_comp);
    assert!(!e.frame.state.channels[1].routing.comp);
    log.borrow_mut().clear();
    block_once(&mut e);
    assert_eq!(*log.borrow(), ["pcf", "delay", "comp.stereo"]);
}

#[test]
fn update_phase() {
    let mut e = Engine::new(tables(), Devices::placeholders());
    let before = e.frame.state.channels[0].target_l;
    e.frame.devices.mixer.live.channels[0].level = 127;
    let mut buf = vec![0i16; 2 * 1024];
    // counter 10..15: no update in the first six blocks
    e.render(&mut buf, 6 * BLOCK);
    assert_eq!(e.frame.state.counter, 16);
    assert_eq!(e.frame.state.channels[0].target_l, before);
    // the seventh block runs it first
    e.render(&mut buf, BLOCK);
    assert_eq!(e.frame.state.counter, 17);
    assert_eq!(
        e.frame.state.channels[0].target_l,
        (1e-6f32 as f64 + 1.0) as f32
    );
    // then every 16 blocks
    e.frame.devices.mixer.live.channels[0].level = 0;
    e.render(&mut buf, 15 * BLOCK);
    assert_eq!(
        e.frame.state.channels[0].target_l,
        (1e-6f32 as f64 + 1.0) as f32
    );
    e.render(&mut buf, BLOCK);
    assert_eq!(e.frame.state.channels[0].target_l, GUARD);
    assert_eq!(e.frame.state.counter, 33);
}

fn loud_engine() -> Engine {
    let mut d = Devices::placeholders();
    d.channels[0] = Box::new(Ramp(0));
    d.channels[3] = Box::new(Const(-0.3));
    let mut e = Engine::new(tables(), d);
    for ch in &mut e.frame.state.channels {
        ch.gain_l = ch.target_l;
        ch.gain_r = ch.target_r;
    }
    e
}

#[test]
fn leftover_buffer() {
    let mut whole = loud_engine();
    let mut a = vec![0i16; 2 * 228];
    whole.render(&mut a, 228);
    assert_eq!(whole.output.leftover_pos, 36);
    assert!(a.iter().any(|&x| x != 0));

    let mut split = loud_engine();
    let mut b = Vec::new();
    let mut buf = vec![0i16; 2 * 228];
    for (n, lp) in [(100, 36), (28, 0), (100, 36)] {
        split.render(&mut buf, n);
        assert_eq!(split.output.leftover_pos, lp);
        b.extend_from_slice(&buf[..2 * n]);
    }
    assert_eq!(a, b);
    // the same blocks were rendered: four in each
    assert_eq!(whole.frame.state.counter, split.frame.state.counter);

    // a 0-frame call drops the rest of the leftover block, and the position goes negative
    split.render(&mut [], 0);
    assert_eq!(split.output.leftover_pos, 36 - 64);
    let c0 = split.frame.state.counter;
    split.render(&mut buf, 64);
    assert_eq!(split.output.leftover_pos, 0);
    assert_eq!(split.frame.state.counter, c0 + 1);
    // the copied part of the leftover block is refilled with the guard
    split.render(&mut buf, 10);
    assert_eq!(split.output.leftover[0][..10], [GUARD; 10]);
    // the clamp
    let mut big = vec![0i16; 2 * (MAX_FRAMES + 64)];
    let c0 = split.frame.state.counter;
    split.render(&mut big, MAX_FRAMES + 64);
    assert_eq!(split.frame.state.counter, c0 + 256);
}

/// task-256: a frame whose four channels play ramps through steady gains `gains` (left,
/// right), channel 1 through an insert (`x + 1`).
fn tap_engine(gains: [(f32, f32); 4]) -> Engine {
    let log: Log = Rc::default();
    let mut d = Devices::placeholders();
    for c in 0..4 {
        d.channels[c] = Box::new(Ramp(17 * c as u32));
    }
    d.dist = Box::new(Op {
        name: "dist",
        f: |x| x + 1.0,
        log,
    });
    let mut s = quiet_state();
    for (ch, (gl, gr)) in s.mixer.channels.iter_mut().zip(gains) {
        (ch.target_l, ch.gain_l, ch.target_r, ch.gain_r) = (gl, gl, gr, gr);
        ch.routing = Routing::default();
    }
    s.mixer.channels[1].routing.dist = true;
    engine_with(d, s)
}

#[test]
fn the_taps_are_each_channels_bus_after_its_inserts_and_leave_the_master_alone() {
    // the gains of a channel panned and leveled, of one turned off (the guard alone), and
    // others: the taps are the same whatever they are (pre-fader, as ReWire's)
    let gains = [
        [(0.5, 0.25), (1.0, 0.5), (0.125, 0.0), (0.25, 1.0)],
        [(GUARD, GUARD), (0.3, 0.7), (1.0, 1.0), (0.0, 0.0)],
    ];
    let mut prev = [0u32, 17, 34, 51];
    let mut engines = gains.map(|g| (tap_engine(g), tap_engine(g)));
    // counters 1 to 15: no mixer update, which would set the gains from the mixer device
    for _ in 0..15 {
        let mut all = Vec::new();
        for (plain, tapped) in &mut engines {
            let (mut l0, mut r0) = ([0.0; BLOCK], [0.0; BLOCK]);
            plain.frame.block(&mut l0, &mut r0).unwrap();
            let (mut l1, mut r1) = ([0.0; BLOCK], [0.0; BLOCK]);
            let mut taps: Taps = [[f32::NAN; BLOCK]; TAP_WIDTH];
            tapped
                .frame
                .block_taps(&mut l1, &mut r1, Some(&mut taps))
                .unwrap();
            // the master is bit-identical with and without the taps
            assert_eq!(l0.map(f32::to_bits), l1.map(f32::to_bits));
            assert_eq!(r0.map(f32::to_bits), r1.map(f32::to_bits));
            // the placeholders have no drum outputs: zero (task-300)
            assert!(taps[TAP_808..].iter().flatten().all(|&x| x == 0.0));
            for (c, tap) in taps[..TAP_808].iter().enumerate() {
                for (j, &x) in tap.iter().enumerate() {
                    // the bus after the channel's insert, exactly
                    let b = ((prev[c] * 64 + j as u32) % 8192) as f32 / 8192.0;
                    let b = if c == 1 { b + 1.0 } else { b };
                    assert_eq!(x, b, "channel {c}, frame {j}");
                }
            }
            all.push(taps);
        }
        // the gains do not reach the taps
        assert_eq!(all[0], all[1]);
        for p in &mut prev {
            *p += 1;
        }
    }
}

#[test]
fn render_taps_outputs_the_same_int16_and_frame_interleaved_taps() {
    let mut plain = loud_engine();
    let mut tapped = loud_engine();
    let mut whole = loud_engine();
    let mut wt = vec![0.0f32; TAP_WIDTH * 600];
    let mut wbuf = vec![0i16; 2 * 600];
    whole.render_taps(&mut wbuf, 600, &mut wt);
    let mut pos = 0;
    // calls across the leftover block, each taking at least the leftover frames (a shorter
    // call drops the rest of them, as in the original)
    let mut t = vec![f32::NAN; TAP_WIDTH * 180];
    let (mut a, mut b) = (vec![0i16; 2 * 180], vec![0i16; 2 * 180]);
    for n in [100, 28, 100, 28, 64, 100, 180] {
        plain.render(&mut a, n);
        tapped.render_taps(&mut b, n, &mut t);
        assert_eq!(a[..2 * n], b[..2 * n], "call at {pos}");
        assert_eq!(b[..2 * n], wbuf[2 * pos..2 * (pos + n)], "call at {pos}");
        let want = &wt[TAP_WIDTH * pos..TAP_WIDTH * (pos + n)];
        assert_eq!(
            t[..TAP_WIDTH * n]
                .iter()
                .map(|x| x.to_bits())
                .collect::<Vec<_>>(),
            want.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            "call at {pos}"
        );
        pos += n;
    }
    assert_eq!(pos, 600);
    // the 303-1 ramp and the 909 constant sound, the silent channels' taps are zero
    let wt = &wt;
    let ch = |c: usize| (0..600).map(move |i| wt[TAP_WIDTH * i + c]);
    assert!(ch(0).any(|x| x != 0.0));
    assert!(ch(3).all(|x| x < 0.0));
    assert!(ch(1).chain(ch(2)).all(|x| x == 0.0));
}

/// A dedicated rack on one channel only: its bus changes, the other channels' buses are
/// byte-identical, and a rack at the default settings is no rack at all.
#[test]
fn a_dedicated_rack_changes_only_its_own_channel() {
    use crate::studio::dedicated::fixed_specs;
    use crate::studio::{DedicatedFxSettings, OwnPcfSettings, Settings};
    let pcf_on = DedicatedFxSettings {
        pcf: OwnPcfSettings {
            enabled: true,
            freq: 0.2,
            q: 0.5,
            ..Default::default()
        },
        ..DedicatedFxSettings::default()
    };
    assert!(fixed_specs(&[DedicatedFxSettings::default(); 4]).is_empty());
    let one = [
        pcf_on,
        DedicatedFxSettings::default(),
        DedicatedFxSettings::default(),
        DedicatedFxSettings::default(),
    ];
    assert_eq!(fixed_specs(&one).len(), 1);
    let mut plain = loud_engine();
    let mut racked = loud_engine();
    let mut settings = Box::new(Settings::default());
    settings.dedicated = fixed_specs(&one);
    let _old = racked.frame.set_studio_settings(settings);
    let mut a = vec![0i16; 2 * 600];
    let mut b = a.clone();
    let mut ta = vec![0.0f32; TAP_WIDTH * 600];
    let mut tb = ta.clone();
    plain.render_taps(&mut a, 600, &mut ta);
    racked.render_taps(&mut b, 600, &mut tb);
    // the 303-1 bus went through its PCF; the other three buses did not move
    assert_ne!(&ta[..], &tb[..]);
    for c in 1..4 {
        assert!(
            (0..600).all(|i| ta[TAP_WIDTH * i + c].to_bits() == tb[TAP_WIDTH * i + c].to_bits()),
            "channel {c} moved"
        );
    }
    assert_ne!(a, b, "the mix carries the racked channel");
}

/// With one set of settings for both modes (`set_fork_shared_modes`), what the panel
/// set in pattern mode plays on in song mode, and what song mode had stays on in pattern
/// mode; without it (the original), song mode plays the song's start values and pattern
/// mode gets its own back. (The ORB-338X fork's test, ported.)
#[test]
fn shared_modes_keep_the_settings_across_the_switch() {
    use song::Device as D;
    for shared in [false, true] {
        let mut e = Engine::new(tables(), Devices::implemented(None));
        e.frame.shared_modes = shared;
        let level = |e: &Engine| e.frame.devices.mixer.live.channels[2].level;
        let dist = |e: &Engine| e.frame.devices.mixer.live.channels[3].dist;
        let tune = |e: &mut Engine| e.frame.devices.device_mut(D::Tb303_1).live()[3];
        let (level0, tune0) = (level(&e), tune(&mut e));
        // pattern mode: the 808's level down, the 909's distortion on, a 303 knob turned
        e.mixer_channel(2, 1, 40);
        e.mixer_channel(3, 4, 1);
        e.device_param(D::Tb303_1, 3, 99);
        e.set_song_mode(1);
        if shared {
            assert_eq!(
                (level(&e), dist(&e), tune(&mut e)),
                (40, 1, 99),
                "song mode keeps them"
            );
        } else {
            assert_eq!(
                (level(&e), tune(&mut e)),
                (level0, tune0),
                "the song's start values"
            );
        }
        // song mode: the 808's level changed again
        e.mixer_channel(2, 1, 70);
        e.set_song_mode(0);
        if shared {
            assert_eq!(
                (level(&e), dist(&e), tune(&mut e)),
                (70, 1, 99),
                "pattern mode keeps them"
            );
            // and song mode again starts from them
            e.set_song_mode(1);
            e.locate(0);
            assert_eq!((level(&e), dist(&e), tune(&mut e)), (70, 1, 99));
        } else {
            assert_eq!(
                (level(&e), dist(&e), tune(&mut e)),
                (40, 1, 99),
                "pattern mode's own"
            );
        }
    }
}

/// The modes' switch does not write the panel's pattern and on switch into an
/// arranged song's first bar, nor the bar's into pattern mode. (The ORB-338X fork's
/// test, adapted: the Reborn has no arranger, so the arrangement is a pattern change
/// after tick 0, inserted by hand, and the bars are the track's events themselves.)
#[test]
fn the_modes_leave_an_arranged_song_its_bars() {
    use song::Device as D;
    let mut e = Engine::new(tables(), Devices::implemented(None));
    e.frame.shared_modes = true;
    // an arranged 303-1: pattern 5 from bar 1 on (a ctrl-1 event after tick 0)
    e.frame.seq.track_mut(1).insert(768, 1, 5);
    assert!(e.frame.seq.arranged(1));
    let live = |e: &mut Engine| e.frame.devices.device_mut(D::Tb303_1).live()[..2].to_vec();
    let tick0 = |e: &Engine| {
        e.frame
            .seq
            .events(1)
            .iter()
            .find(|x| x.tick == 0 && x.ctrl == 1)
            .map(|x| x.value)
    };
    e.device_param(D::Tb303_1, 1, 9);
    e.device_param(D::Tb303_1, 4, 99);
    let revision = e.frame.seq.revision;
    e.set_song_mode(1);
    // the panel's pattern did not become the song's start; the bar's did not move
    assert_eq!(tick0(&e), Some(0));
    assert_eq!(live(&mut e), [1, 0], "the song's start, not the panel's");
    // the other knob did become the start — and only it: the guard writes a tick-0
    // event only where the panel's value differs from the one already there
    assert_eq!(e.frame.devices.device_mut(D::Tb303_1).live()[4], 99);
    assert_eq!(e.frame.seq.revision, revision + 1);
    e.locate(768);
    assert_eq!(live(&mut e), [1, 5]);
    e.locate(0);
    e.set_song_mode(0);
    assert_eq!(live(&mut e), [1, 9], "pattern mode's own");
    assert_eq!(e.frame.devices.device_mut(D::Tb303_1).live()[4], 99);
    // a song that was never arranged starts with the panel's, as before
    let mut e = Engine::new(tables(), Devices::implemented(None));
    e.frame.shared_modes = true;
    // entering song mode with the panel untouched writes nothing at all
    let revision = e.frame.seq.revision;
    e.set_song_mode(1);
    assert_eq!(e.frame.seq.revision, revision, "nothing to write");
    e.set_song_mode(0);
    e.device_param(D::Tb303_1, 1, 9);
    let revision = e.frame.seq.revision;
    e.set_song_mode(1);
    assert_eq!(tick0(&e), Some(9));
    assert_eq!(e.frame.seq.revision, revision + 1);
}

/// An insert that faults on every call from its `from`-th on (counted from 0), as the PCF with
/// a zero pattern length does on every call.
struct Faulty {
    log: Log,
    calls: u32,
    from: u32,
}
impl SongDevice for Faulty {}
impl InsertEffect for Faulty {
    fn process(&mut self, bus: &mut Block, _ctx: &BlockContext) {
        self.log.borrow_mut().push("faulty".into());
        bus.fill(9.0);
        self.calls += 1;
    }
    fn faulted(&mut self) -> Option<Fault> {
        (self.calls > self.from).then_some(Fault::PcfZeroLength { wave: 127 })
    }
}

#[test]
fn a_fault_ends_the_block_and_the_call() {
    let log: Log = Rc::default();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut e = loud_engine();
    e.frame.devices.pcf = Box::new(Faulty {
        log: log.clone(),
        calls: 0,
        from: 0,
    });
    e.frame.devices.comp = Box::new(Op {
        name: "comp",
        f: |x| x,
        log: log.clone(),
    });
    e.frame.devices.delay = Box::new(Recorder {
        seen: seen.clone(),
        log: log.clone(),
    });
    // the PCF and the compressor on channel 0
    e.frame.devices.mixer.live.pcf_id = 1;
    e.frame.devices.mixer.live.comp_id = 2;
    e.frame.mixer_update();
    log.borrow_mut().clear();
    let c0 = e.frame.state.counter;
    let lp = e.output.leftover_pos;
    // the int16 buffer keeps what the caller had in it, and the leftover position stands
    let mut buf = vec![7i16; 2 * 100];
    e.render(&mut buf, 100);
    assert_eq!(buf, vec![7i16; 2 * 100]);
    assert_eq!(e.output.leftover_pos, lp);
    // one block ran up to the fault: no compressor, no later channel, no send effect
    assert_eq!(*log.borrow(), ["faulty"]);
    assert_eq!(e.frame.state.counter, c0 + 1);
    assert!(seen.borrow().is_empty());
    // every later call faults the same way
    e.render(&mut buf, 100);
    assert_eq!(*log.borrow(), ["faulty", "faulty"]);
    assert_eq!(buf, vec![7i16; 2 * 100]);
    // the record: the first fault, its block, and both calls
    let b0 = e.frame.blocks - 2;
    assert_eq!(
        e.fault(),
        Some(&FaultRecord {
            first: Fault::PcfZeroLength { wave: 127 },
            block: b0,
            calls: 2,
        })
    );
    assert_eq!(
        Fault::PcfZeroLength { wave: 55 }.to_string(),
        "the PCF's wave 55 has pattern length 0 and divides by zero (0x10016811)"
    );
}

/// One int16 buffer serves the idle calls and every chunk, as in rbhost (`chunk_buf`) and the
/// app's export loop (the `new(0x2000)` buffer of 0x427C2F, reused by every call at
/// 0x4281C3): a chunk whose call faults keeps the previous chunk's samples.
#[test]
fn a_faulting_chunk_repeats_the_buffer() {
    let log: Log = Rc::default();
    let mut e = loud_engine();
    // fault from the first block of the second 2048-frame chunk on (32 blocks per chunk)
    e.frame.devices.pcf = Box::new(Faulty {
        log,
        calls: 0,
        from: 32,
    });
    e.frame.devices.mixer.live.pcf_id = 1;
    e.frame.mixer_update();
    let r = ExportRange {
        tempo: 120_000,
        loop_start: 0,
        loop_end: 768,
    };
    let s = export::export(&mut e, r, 0);
    let c = 2 * CHUNK_FRAMES as usize;
    assert!(s[..c].iter().any(|&x| x != 0));
    assert_eq!(s[c..2 * c], s[..c]);
    assert_eq!(e.fault().unwrap().calls as usize, chunk_sizes(r).len() - 1);
}

/// Marks the global delay line: a value that is not the guard and the gate cleared.
fn dirty_delay_line(p: &ProcessState) {
    let mut l = p.delay_line();
    l.buf.fill(0.5);
    l.gate = false;
    p.set_delay_line(l);
}

fn assert_refilled(p: &ProcessState) {
    let l = p.delay_line();
    assert!(l.gate);
    assert!(l.buf.iter().all(|&x| x.to_bits() == GUARD.to_bits()));
}

#[test]
fn msg53_replacing_a_song_refills_the_delay_line() {
    let stopped = Activation::ReplacesCurrent {
        current_playing: false,
    };
    for a in [stopped, Activation::NoneCurrent] {
        let mut e = Engine::new(tables(), Devices::implemented(None));
        let p = e.process_state().clone();
        dirty_delay_line(&p);
        e.activate(a);
        assert_refilled(&p);
    }
}

#[test]
fn msg53_over_a_playing_song_leaves_the_delay_line() {
    // 0x1001BDCC: the current song's play flag set, the routine returns before slot 6
    let mut e = Engine::new(tables(), Devices::implemented(None));
    let p = e.process_state().clone();
    dirty_delay_line(&p);
    let before = p.delay_line();
    e.activate(Activation::ReplacesCurrent {
        current_playing: true,
    });
    let l = p.delay_line();
    assert!(!l.gate);
    assert!(l.buf.iter().eq(before.buf.iter()));
}

#[test]
fn msg33_reset() {
    let log: Log = Rc::default();
    let mut d = Devices::placeholders();
    d.comp = Box::new(Op {
        name: "comp",
        f: |x| x,
        log: log.clone(),
    });
    let mut e = loud_engine();
    e.frame.devices.comp = d.comp;
    let p = e.process_state().clone();
    e.frame.devices.delay = Box::new(crate::delay::Delay::new(p.clone()));
    let mut buf = vec![0i16; 2 * 64];
    e.render(&mut buf, 40);
    e.frame.state.master_peak = [0.5, 0.5];
    e.frame.state.send = [0.25; BLOCK];
    dirty_delay_line(&p);
    let before = e.state();
    e.reset();
    // the delay's slot 5 (0x1000F4F0) runs slot 6: the global line refilled, the gate set
    assert_refilled(&p);
    let s = e.state();
    assert_eq!(s.mixer.master, 0.0);
    assert_eq!(s.mixer.master_target, before.mixer.master_target);
    assert_eq!(s.mixer.master_peak, [0.0; 2]);
    assert_eq!(s.mixer.send, [GUARD; BLOCK]);
    assert_eq!(s.output.leftover, [[0.0; BLOCK]; 2]);
    assert_eq!(s.output.leftover_pos, 40);
    assert_eq!(s.mixer.counter, before.mixer.counter);
    assert_eq!(s.mixer.channels, before.mixer.channels);
    assert_eq!(*log.borrow(), ["comp.reset"]);
}

#[test]
fn export_chunks() {
    // 120 BPM, two bars: 4 s
    let r = ExportRange {
        tempo: 120_000,
        loop_start: 768,
        loop_end: 3 * 768,
    };
    let c = chunk_sizes(r);
    assert!(c[..c.len() - 1].iter().all(|&n| n == 2048));
    assert!(*c.last().unwrap() < 2048);
    assert_eq!(frame_count(r), 176_400);
    // an empty loop still makes one 0-frame call
    let r = ExportRange {
        tempo: 120_000,
        loop_start: 768,
        loop_end: 768,
    };
    assert_eq!(chunk_sizes(r), [0]);
    // 140 BPM, one bar: 60/140*4*44100 = 75600 frames, less one when the accumulation
    // truncates below it
    let r = ExportRange {
        tempo: 140_000,
        loop_start: 0,
        loop_end: 768,
    };
    let n = frame_count(r);
    assert!(n == 75_600 || n == 75_599, "{n}");
}

#[test]
fn export_of_silence_is_zero() {
    let mut e = Engine::new(tables(), Devices::placeholders());
    let r = ExportRange {
        tempo: 120_000,
        loop_start: 0,
        loop_end: 768,
    };
    let s = export::export(&mut e, r, 160);
    assert_eq!(s.len(), 2 * frame_count(r));
    assert!(s.iter().all(|&x| x == 0));
    // the final 0-frame call dropped the last chunk's leftover
    assert!(e.output.leftover_pos <= 0);
    // msg 33 ran after the chunks
    assert_eq!(e.frame.state.master, 0.0);
}

#[test]
fn the_live_message_entry_points() {
    let mut e = Engine::new(tables(), Devices::implemented(None));
    // msg 145 {0,v} and msg 147 {c,0,v}: the master and a channel's enabled byte, live
    e.frame.devices.mixer.set_master(33);
    e.frame.devices.mixer.set_enabled(2, 0);
    e.frame.devices.mixer.set_enabled(9, 0);
    let live = e.frame.devices.mixer.live;
    assert_eq!(live.master, 33);
    assert_eq!(live.channels.map(|c| c.enabled), [1, 1, 0, 1]);
    assert_eq!(e.frame.devices.mixer.pattern, MixerParams::default());
    // slot 11 through Engine::set_param
    e.set_param(song::Device::Mixer, 7, 5);
    assert_eq!(e.frame.devices.mixer.live.channels[0].pan, 5);
    e.set_param(song::Device::Delay, 3, 99);
    assert_eq!(e.frame.devices.delay.live()[3], 99);
    // msg 35 id 21
    e.set_vintage(1);
    assert!(e.frame.vintage && e.frame.seq.globals.vintage == 1);
    e.set_vintage(0);
    assert!(!e.frame.vintage);
    // the msg 35 setters
    e.set_tempo(99_000);
    e.set_shuffle(7);
    e.set_loop_on(1);
    e.set_loop_start(768);
    e.set_loop_end(1536);
    let g = &e.frame.seq.globals;
    assert_eq!(
        (g.tempo, g.shuffle, g.loop_on, g.loop_start, g.loop_end),
        (99_000, 7, 1, 768, 1536)
    );
    // play, then halt: no bar locate
    e.set_song_mode(1);
    e.play();
    assert!(e.playing());
    let mut buf = vec![0i16; 2 * 1024];
    e.render(&mut buf, 1024);
    let t = e.frame.seq.tick_pos();
    assert!(t > 0);
    e.halt();
    assert!(!e.playing());
    assert_eq!(e.frame.seq.tick_pos(), t);
}

/// An engine with every device implemented (silent drum samples are enough: no audio is read).
fn edit_engine() -> Engine {
    use crate::samples::{COUNT, Sample, SampleSet};
    let s = Arc::new(SampleSet::from_samples(
        (0..COUNT).map(|_| Sample::from_audio(&[0; 16])).collect(),
    ));
    Engine::new(tables(), Devices::implemented(Some(s)))
}

fn patterns(e: &mut Engine, d: song::Device) -> Vec<u8> {
    let c = d as usize - 1;
    e.frame.devices.channels[c].patterns_mut().unwrap().to_vec()
}

#[test]
fn device_param_messages() {
    use song::Device as D;
    let mut e = edit_engine();
    // 303 msg 40: controllers 0..8 as slot 11, 9 nothing, 10 the unused byte 10
    for c in 0..=8 {
        e.device_param(D::Tb303_1, c, 100 + c);
    }
    e.device_param(D::Tb303_1, 9, 55);
    e.device_param(D::Tb303_1, 10, 66);
    e.device_param(D::Tb303_1, 11, 77);
    let live = e.frame.devices.channels[0].live().to_vec();
    assert_eq!(&live[..9], &[100, 101, 102, 103, 104, 105, 106, 107, 108]);
    assert_eq!(&live[9..], &[0, 66, 0]);
    // 808 msg 57: 0..28, 29 nothing, 30 the unused byte
    e.device_param(D::Tr808, 28, 9);
    e.device_param(D::Tr808, 29, 9);
    e.device_param(D::Tr808, 30, 9);
    e.device_param(D::Tr808, 31, 9);
    let l = e.frame.devices.channels[2].live();
    assert_eq!((l[28], l[29], l[30], l[31]), (9, 0, 9, 0));
    // 909 msg 74: 20..22 permuted as slot 11, 29 flam, 30 nothing, 31 the unused byte
    e.device_param(D::Tr909, 20, 1);
    e.device_param(D::Tr909, 21, 2);
    e.device_param(D::Tr909, 22, 3);
    e.device_param(D::Tr909, 29, 4);
    e.device_param(D::Tr909, 30, 5);
    e.device_param(D::Tr909, 31, 6);
    e.device_param(D::Tr909, 32, 7);
    let l = e.frame.devices.channels[3].live();
    assert_eq!(&l[20..], &[3, 1, 2, 32, 127, 100, 64, 100, 64, 4, 0, 6, 0]);
    // the effects: slot 11's controllers, nothing beyond
    for (d, n) in [
        (D::Delay, 5),
        (D::Distortion, 3),
        (D::Pcf, 7),
        (D::Compressor, 3),
    ] {
        let before = e.frame.devices.device_mut(d).live().to_vec();
        for c in 0..=n {
            e.device_param(d, c, 11 + c);
        }
        let after = e.frame.devices.device_mut(d).live().to_vec();
        for (c, (&b, &a)) in before.iter().zip(&after).enumerate() {
            let want = if c < n as usize { 11 + c as u8 } else { b };
            assert_eq!(a, want, "{d:?} byte {c}");
        }
    }
    // the mixer has no {ctrl, v} message
    let m = e.frame.devices.mixer;
    e.device_param(D::Mixer, 7, 1);
    assert_eq!(e.frame.devices.mixer, m);
}

#[test]
fn mixer_messages() {
    let mut e = edit_engine();
    let pattern = e.frame.devices.mixer.pattern;
    e.mixer_global(0, 90);
    e.mixer_global(1, 3);
    e.mixer_global(2, 4);
    e.mixer_global(3, 9);
    e.mixer_global(4, 9);
    let l = e.frame.devices.mixer.live;
    assert_eq!((l.master, l.comp_id, l.pcf_id), (90, 3, 4));
    for k in 0..=5 {
        e.mixer_channel(2, k, 10 + k);
    }
    e.mixer_channel(4, 1, 1);
    let ch = e.frame.devices.mixer.live.channels;
    assert_eq!(
        (
            ch[2].enabled,
            ch[2].level,
            ch[2].pan,
            ch[2].send,
            ch[2].dist
        ),
        (10, 11, 12, 13, 14)
    );
    assert_eq!(ch[0], MixerParams::default().channels[0]);
    assert_eq!(ch[3], MixerParams::default().channels[3]);
    // live only
    assert_eq!(e.frame.devices.mixer.pattern, pattern);
}

#[test]
fn pattern_messages_303() {
    use song::Device as D;
    let mut e = edit_engine();
    let base = patterns(&mut e, D::Tb303_2);
    let mut want = base.clone();
    // msg 42: field 0 shuffle, 1 length, other fields nothing
    e.pattern_field(D::Tb303_2, 3, 0, 1);
    e.pattern_field(D::Tb303_2, 3, 1, 7);
    e.pattern_field(D::Tb303_2, 3, 2, 9);
    want[98 * 3] = 1;
    want[98 * 3 + 1] = 7;
    // msg 43: both header bytes
    e.pattern_header(D::Tb303_2, 4, [1, 5]);
    want[98 * 4] = 1;
    want[98 * 4 + 1] = 5;
    // msg 45: fields 0..5 of a step; field 6 nothing
    for f in 0..=6 {
        e.step_field(D::Tb303_2, 5, 15, f, 20 + f);
    }
    for f in 0..6 {
        want[98 * 5 + 2 + 6 * 15 + f] = 20 + f as u8;
    }
    // msg 46: a whole step; a wrong length is ignored
    e.step(D::Tb303_2, 6, 0, &[1, 2, 3, 4, 5, 6]);
    e.step(D::Tb303_2, 6, 1, &[1, 2, 3]);
    want[98 * 6 + 2..98 * 6 + 8].copy_from_slice(&[1, 2, 3, 4, 5, 6]);
    // msg 44: a whole pattern
    let pat: Vec<u8> = (0..98).map(|i| i as u8).collect();
    e.pattern(D::Tb303_2, 31, &pat);
    e.pattern(D::Tb303_2, 30, &pat[..97]);
    want[98 * 31..].copy_from_slice(&pat);
    // unbounded steps land in the next pattern, beyond the array nothing
    e.step_field(D::Tb303_2, 7, 16, 0, 99);
    want[98 * 7 + 2 + 96] = 99;
    e.step_field(D::Tb303_2, 31, 16, 0, 99);
    e.pattern_field(D::Tb303_2, 32, 0, 99);
    e.pattern(D::Tb303_2, 32, &pat);
    assert_eq!(patterns(&mut e, D::Tb303_2), want);
    // the other 303 is untouched
    assert_eq!(patterns(&mut e, D::Tb303_1), base);
}

#[test]
fn pattern_messages_drums() {
    use song::Device as D;
    let mut e = edit_engine();
    for d in [D::Tr808, D::Tr909] {
        let mut want = patterns(&mut e, d);
        e.pattern_field(d, 2, 1, 12);
        want[194 * 2 + 1] = 12;
        e.pattern_header(d, 1, [1, 3]);
        want[194] = 1;
        want[195] = 3;
        // msgs 62 / 79: any instrument byte (12 is the next step's accent)
        e.step_field(d, 0, 3, 11, 3);
        e.step_field(d, 0, 3, 12, 2);
        want[2 + 12 * 3 + 11] = 3;
        want[2 + 12 * 4] = 2;
        // msgs 63 / 80
        let st: Vec<u8> = (1..=12).collect();
        e.step(d, 9, 15, &st);
        e.step(d, 9, 14, &st[..6]);
        want[194 * 9 + 2 + 12 * 15..194 * 10].copy_from_slice(&st);
        // msgs 61 / 78
        let pat = vec![1u8; 194];
        e.pattern(d, 0, &pat);
        e.pattern(d, 5, &pat[..98]);
        want[..194].copy_from_slice(&pat);
        assert_eq!(patterns(&mut e, d), want, "{d:?}");
    }
    // the mixer and the effects have no patterns
    let before = e.frame.devices.delay.live().to_vec();
    e.pattern_field(D::Delay, 0, 0, 1);
    e.step_field(D::Mixer, 0, 0, 0, 1);
    assert_eq!(e.frame.devices.delay.live(), &before[..]);
}

/// A pattern edit is heard the next time the step plays: the 303 plays the edited note.
#[test]
fn a_step_edit_is_heard() {
    use song::Device as D;
    let render = |edit: bool| {
        let mut e = edit_engine();
        e.set_song_mode(0);
        // pattern 0, step 0: a note (rest off) at note 0 or 12
        e.step_field(D::Tb303_1, 0, 0, 5, 0);
        if edit {
            e.step_field(D::Tb303_1, 0, 0, 0, 12);
        }
        e.play();
        let mut buf = vec![0i16; 2 * 4096];
        e.render(&mut buf, 4096);
        buf
    };
    let (a, b) = (render(false), render(true));
    assert!(a.iter().any(|&x| x != 0));
    assert_ne!(a, b);
}

/// A source that leaves `w` at its entry `esp - 0x1C` (as the 808 and 909 audio do), or nothing.
struct Word(Option<i32>);
impl SongDevice for Word {}
impl ChannelDevice for Word {
    fn process(&mut self, _bus: &mut Block, _ctx: &BlockContext) {}
    fn stack_word(&self) -> Option<i32> {
        self.0
    }
}

/// An insert that records the stack word it is called with and leaves `w` (or nothing).
struct SlotProbe {
    seen: Rc<RefCell<Vec<Option<i32>>>>,
    w: Option<i32>,
}
impl SongDevice for SlotProbe {}
impl InsertEffect for SlotProbe {
    fn process(&mut self, _bus: &mut Block, ctx: &BlockContext) {
        self.seen.borrow_mut().push(ctx.stack_word);
    }
    fn stack_word(&self, prev: Option<i32>) -> Option<i32> {
        self.w.or(prev)
    }
}

/// A send effect that leaves the output pointer, as the enabled delay does, or nothing.
struct OutSend(bool);
impl SongDevice for OutSend {}
impl SendEffect for OutSend {
    fn process(&mut self, send: &mut Block, _l: &mut Block, _r: &mut Block, _ctx: &BlockContext) {
        send.fill(GUARD);
    }
    fn stack_word(&self, out_end: Option<i32>, prev: Option<i32>) -> Option<i32> {
        if self.0 { out_end } else { prev }
    }
}

const W909: i32 = 0x1002_B8B4;

fn slot_engine(delay: bool) -> (Engine, Rc<RefCell<Vec<Option<i32>>>>) {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut d = Devices::placeholders();
    d.channels[3] = Box::new(Word(Some(W909)));
    d.pcf = Box::new(SlotProbe {
        seen: seen.clone(),
        w: None,
    });
    d.delay = Box::new(OutSend(delay));
    let mut e = engine_with(d, quiet_state());
    e.frame.devices.mixer.live.pcf_id = 1; // channel 0, a 303's
    e.frame.devices.mixer.live.comp_id = 1; // the master
    e.frame.mixer_update();
    (e, seen)
}

#[test]
fn the_stale_slot_through_render_calls() {
    let (mut e, seen) = slot_engine(true);
    // blocks 1..3 of the call see the delay's last output pointer of the block before; the
    // mixer update of the third (counter 16) leaves the compressor id
    e.frame.state.counter = 14;
    let mut buf = vec![0i16; 2 * 4 * BLOCK];
    e.render(&mut buf, 4 * BLOCK);
    let out = |k: i32| Some(OUT_RIGHT + 4 * (64 * k + 63));
    assert_eq!(*seen.borrow(), [Some(LOCK_WORD), out(0), Some(1), out(2)]);
    assert_eq!(e.frame.stack_word, out(3));
    // the partial block renders into the leftover block (a heap address): unknown after it
    seen.borrow_mut().clear();
    e.render(&mut buf, 32);
    assert_eq!(*seen.borrow(), [Some(LOCK_WORD)]);
    assert_eq!(e.frame.stack_word, None);
    // a 0-frame call takes the lock too
    e.render(&mut buf, 0);
    assert_eq!(e.frame.stack_word, Some(LOCK_WORD));
    // with the delay off, the 909 audio's return address is the block's last word
    let (mut e, seen) = slot_engine(false);
    e.render(&mut buf, 3 * BLOCK);
    assert_eq!(*seen.borrow(), [Some(LOCK_WORD), Some(W909), Some(W909)]);
}

#[test]
fn the_clock_and_an_earlier_insert_write_the_slot() {
    let (mut e, seen) = slot_engine(false);
    e.frame.seq.set_tempo(130_000);
    e.play();
    // a block whose clock reaches a new tick (the step loop) leaves the tempo
    let mut ticked = Vec::new();
    for _ in 0..12 {
        let t = e.frame.seq.tick_pos();
        e.frame.stack_word = Some(LOCK_WORD);
        block_once(&mut e);
        ticked.push(e.frame.seq.tick_pos() != t);
    }
    let want: Vec<_> = ticked
        .iter()
        .map(|&t| Some(if t { 130_000 } else { LOCK_WORD }))
        .collect();
    assert!(ticked.contains(&true) && ticked.contains(&false));
    assert_eq!(*seen.borrow(), want);
    // the compressor on channel 0 (enabled) writes its release factor before the PCF on
    // channel 1
    let seen = Rc::new(RefCell::new(Vec::new()));
    e.frame.devices.comp = Box::new(SlotProbe {
        seen: Rc::new(RefCell::new(Vec::new())),
        w: Some(0x3F7F_9724),
    });
    e.frame.devices.pcf = Box::new(SlotProbe {
        seen: seen.clone(),
        w: None,
    });
    e.frame.devices.mixer.live.comp_id = 2;
    e.frame.devices.mixer.live.pcf_id = 2;
    e.frame.mixer_update();
    block_once(&mut e);
    assert_eq!(*seen.borrow(), [Some(0x3F7F_9724)]);
}

/// The panel's controller messages reach the record hook for the controllers the DLL's
/// handlers hook (task-057), and record off merges them into the tracks.
#[test]
fn panel_messages_record() {
    use song::Device as D;
    let mut e = edit_engine();
    let recorded = |e: &Engine, d: D| -> Vec<(i32, u8, u8)> {
        e.frame
            .seq
            .recorded(d.id() as usize)
            .iter()
            .map(|x| (x.tick, x.ctrl, x.value))
            .collect()
    };
    e.set_song_mode(1);
    e.locate(1000);
    // record off: nothing
    e.device_param(D::Tb303_1, 3, 77);
    assert!(recorded(&e, D::Tb303_1).is_empty());
    e.set_record(1);
    assert!(e.recording());
    for c in [3, 8, 9, 10, 11] {
        e.device_param(D::Tb303_1, c, 70 + c);
    }
    for c in [28, 29, 30] {
        e.device_param(D::Tr808, c, 1);
        e.device_param(D::Tr909, c, 2);
    }
    e.device_param(D::Delay, 5, 9);
    e.device_param(D::Distortion, 3, 9);
    e.device_param(D::Mixer, 7, 9);
    e.mixer_global(0, 50);
    e.mixer_global(1, 1);
    e.mixer_channel(1, 2, 60);
    e.mixer_channel(1, 0, 0);
    // stopped at 1000: down to 984 (the 303's pattern would go to the bar, 768)
    assert_eq!(recorded(&e, D::Tb303_1), [(984, 8, 78), (984, 3, 73)]);
    assert_eq!(recorded(&e, D::Tr808), [(984, 28, 1)]);
    assert_eq!(recorded(&e, D::Tr909), [(984, 29, 2), (984, 28, 2)]);
    assert_eq!(recorded(&e, D::Delay), [(984, 5, 9)]);
    assert_eq!(recorded(&e, D::Distortion), [(984, 3, 9)]);
    assert_eq!(recorded(&e, D::Mixer), [(984, 13, 60), (984, 1, 1)]);
    // record off: merged into the tracks, and chased (the 303's controller 3 is 73 live)
    e.set_record(0);
    assert!(D::ALL.iter().all(|&d| recorded(&e, d).is_empty()));
    assert!(
        e.frame
            .seq
            .events(D::Tb303_1.id() as usize)
            .iter()
            .any(|x| (x.tick, x.ctrl, x.value) == (984, 3, 73))
    );
    assert_eq!(e.frame.devices.channels[0].live()[3], 73);
}

#[test]
fn songs_built_on_one_process_state_share_it() {
    let a = Devices::implemented(None);
    let b = Devices::implemented_with(None, a.process.clone());
    assert!(a.process.same(&b.process));
    assert!(!a.process.same(&Devices::implemented(None).process));
    b.process.refill_delay_line();
    assert!(a.process.delay_line().gate);
}

#[test]
fn the_saved_blocks_are_the_live_ones_in_pattern_mode_and_the_copies_in_song_mode() {
    let mut d = Devices::implemented(None);
    // pattern mode: the queries reply with the live block
    d.channels[0].set_param(3, 40);
    d.delay.set_param(3, 11);
    d.mixer.set_param(6, 33);
    assert_eq!(d.channels[0].saved_block(false), d.channels[0].live());
    assert_eq!(d.delay.saved_block(false), d.delay.live());
    assert_eq!(d.mixer.saved(false), d.mixer.live);
    // song mode (slot 9 copies the live blocks), then the tracks and the panel move the live
    // values: the queries reply with the copies
    d.channels[0].set_song_mode(true);
    d.delay.set_song_mode(true);
    d.mixer.set_song_mode(true);
    d.channels[0].set_param(3, 50);
    d.delay.set_param(3, 99);
    d.mixer.set_param(6, 90);
    d.mixer.live.master = 7;
    d.mixer.live.channels[1].enabled = 0;
    assert_eq!(d.channels[0].live()[3], 50);
    assert_eq!(d.channels[0].saved_block(true)[3], 40);
    assert_eq!(d.delay.saved_block(true)[3], 11);
    let m = d.mixer.saved(true);
    assert_eq!(m.channels[0].level, 33);
    // the master and the enables (no controller) are the live ones (0x10015635)
    assert_eq!((m.master, m.channels[1].enabled), (7, 0));
    // a placeholder has no block
    assert!(d.channels[2].saved_block(true).is_empty());
}

#[test]
fn the_gate_helpers() {
    let off = Gate::default();
    let closed = Gate {
        on: true,
        open: false,
        pattern: 3,
    };
    let open = |pattern| Gate {
        on: true,
        open: true,
        pattern,
    };
    assert!(!off.closed() && closed.closed() && !open(3).closed());
    // the latch takes the controller's pattern unless the gate is open
    assert_eq!((off.latch(7), closed.latch(7), open(9).latch(7)), (7, 7, 9));
    assert!(open(1).starts(&off) && open(1).starts(&closed) && open(2).starts(&open(1)));
    assert!(!open(1).starts(&open(1)) && !closed.starts(&off));
    assert!(closed.stops(&off) && closed.stops(&open(1)) && !closed.stops(&closed));
    assert!(!off.stops(&open(1)));
    // the step at the position triggers at once unless the next one starts within `lead`
    // ticks; a shuffled pattern uses the shuffled tick; a pattern of no length triggers
    let at = |now, shuffled, lead| GateClock {
        now,
        shuffled,
        tempo: 120_000,
        playing: true,
        lead,
    };
    let p = [0u8, 16];
    assert_eq!(gate_arm(&p, 0, &at(96 + 40, 0, 2.5)), Ok(()));
    assert_eq!(gate_arm(&p, 0, &at(96 + 46, 0, 2.5)), Err(142));
    assert_eq!(gate_arm(&p, 0, &at(96 + 45, 0, 2.5)), Ok(()));
    assert_eq!(gate_arm(&p, 0, &at(96, 0, 2.5)), Ok(()));
    assert_eq!(gate_arm(&p, 0, &at(768 + 47, 0, 1.0)), Err(47));
    assert_eq!(gate_arm(&[1, 16], 0, &at(47, 30, 2.5)), Ok(()));
    assert_eq!(gate_arm(&[0, 0], 0, &at(47, 47, 2.5)), Ok(()));
}

#[test]
fn the_snap_window_is_5_ms_and_at_most_a_quarter_step() {
    use crate::song::Device as D;
    // 5 ms is 1.92 ticks at 120 BPM (a block advances 0.56) and 16 ticks at 999 BPM (a block
    // 4.64), capped at 12. A gate opening `before` ticks before step 2 (tick 96) plays step 1
    // at once (sound in the next block) or waits for step 2 (the next block is silent).
    for (tempo, before, waits) in [
        (120_000, 1.5, true),
        (120_000, 2.5, false),
        (999_000, 11.5, true),
        (999_000, 13.5, false),
    ] {
        let mut e = Engine::new(tables(), Devices::implemented(None));
        let mut pat = [0u8; 98];
        pat[1] = 16;
        e.pattern(D::Tb303_1, 0, &pat);
        e.set_tempo(tempo);
        let closed = Gate {
            on: true,
            open: false,
            pattern: 0,
        };
        e.set_gate(D::Tb303_1, closed);
        e.play();
        // the mixer's gains settle, the section closed
        let mut buf = vec![0i16; 2 * 4096];
        e.render(&mut buf, 4096);
        let at = 96.0 - before;
        e.locate(at as u32);
        e.frame.seq.pos = at;
        e.set_gate(
            D::Tb303_1,
            Gate {
                open: true,
                ..closed
            },
        );
        let mut block = vec![0i16; 2 * 64];
        e.render(&mut block, 64);
        assert_eq!(
            block.iter().all(|&s| s == 0),
            waits,
            "{tempo} {before}: waits {waits}"
        );
    }
}

#[test]
fn a_closed_gate_silences_its_section_and_does_not_step() {
    use crate::song::Device as D;
    let mut e = Engine::new(tables(), Devices::implemented(None));
    // 303 #1: every step a note, no rest; the mixer's gains settle while it plays
    let mut pat = [0u8; 98];
    pat[1] = 16;
    e.pattern(D::Tb303_1, 0, &pat);
    e.play();
    let mut buf = vec![0i16; 2 * 4096];
    e.render(&mut buf, 4096);
    assert!(buf.iter().any(|&s| s != 0), "it plays");
    let closed = Gate {
        on: true,
        open: false,
        pattern: 0,
    };
    e.set_gate(D::Tb303_1, closed);
    let step = e.frame.devices.channels[0].live()[9];
    e.render(&mut buf, 4096);
    // the one-block fade, then silence
    assert!(buf[2 * 64..].iter().all(|&s| s == 0), "the bus is zeroed");
    assert_eq!(e.frame.devices.channels[0].live()[9], step, "no step");
    // open on pattern 0 at once: the step at the position, then it steps on
    e.set_gate(
        D::Tb303_1,
        Gate {
            open: true,
            ..closed
        },
    );
    e.render(&mut buf, 4096);
    assert!(buf.iter().any(|&s| s != 0), "it plays again");
    assert_eq!(
        e.frame.devices.channels[0].live()[9] as i32,
        e.frame.seq.tick_pos() / 48 % 16
    );
    // off: the original's path
    e.set_gate(D::Tb303_1, Gate::default());
    assert_eq!(e.frame.devices.channels[0].gate(), Gate::default());
}

/// A channel device that logs the block's tick.
struct Ticks(Rc<RefCell<Vec<i32>>>);
impl SongDevice for Ticks {}
impl ChannelDevice for Ticks {
    fn process(&mut self, _bus: &mut Block, ctx: &BlockContext) {
        self.0.borrow_mut().push(ctx.tick);
    }
}

#[test]
fn the_note_clock_gives_the_stopped_songs_blocks_their_tick() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let mut d = Devices::placeholders();
    d.channels[0] = Box::new(Ticks(seen.clone()));
    let mut e = Engine::new(tables(), d);
    e.set_tempo(120_000);
    let inc = 120_000.0 * crate::seq::TEMPO_STEP;
    let run = |e: &mut Engine, n: usize| {
        seen.borrow_mut().clear();
        for _ in 0..n {
            block_once(e);
        }
        seen.borrow().clone()
    };
    // off (every song's start): the stopped song's tick
    assert_eq!(e.frame.note_clock, None);
    assert_eq!(run(&mut e, 4), [0; 4]);
    // free-running from the song's position, the song clock's advance per block
    e.set_note_clock(NoteClock::Run);
    let mut c = 0.0f64;
    let mut want = Vec::new();
    for _ in 0..200 {
        c += inc;
        want.push(crate::seq::trunc(c));
    }
    assert_eq!(run(&mut e, 200), want);
    assert_eq!(e.frame.note_clock, Some(c));
    assert_eq!(e.frame.seq.tick_pos(), 0, "the song stays where it is");
    // Run keeps a running clock
    e.set_note_clock(NoteClock::Run);
    assert_eq!(e.frame.note_clock, Some(c));
    // At sets it before the block, which then adds its advance (as Position does)
    e.set_note_clock(NoteClock::At(1000.25));
    assert_eq!(run(&mut e, 1), [crate::seq::trunc(1000.25 + inc)]);
    // the playing song's own tick wins, and the clock does not run
    e.play();
    let before = e.frame.note_clock;
    let t = run(&mut e, 3);
    assert_eq!(t[2], e.frame.seq.tick_pos());
    assert_eq!(e.frame.note_clock, before);
    // off: the song's tick again
    e.stop();
    e.set_note_clock(NoteClock::Off);
    let p = e.frame.seq.tick_pos();
    assert_eq!(run(&mut e, 3), [p; 3]);
}

/// task-300: the output routing and the drum machines' own outputs.
mod routing {
    use super::*;
    use crate::drums::VoiceMut;
    use crate::process::ProcessState;
    use crate::samples::{COUNT, Sample, SampleSet};
    use crate::tr808::Tr808;
    use crate::tr909::Tr909;

    fn samples() -> Arc<SampleSet> {
        Arc::new(SampleSet::from_samples(
            (0..COUNT).map(|_| Sample::from_audio(&[0; 8])).collect(),
        ))
    }

    /// A sample of 3000 frames that differs for every `k`.
    fn wave(k: usize) -> Arc<Sample> {
        let a: Vec<i16> = (0..3000)
            .map(|i| (((i * (37 + 13 * k) + 101 * k) % 4001) as i32 - 2000) as i16 * 9)
            .collect();
        Arc::new(Sample::from_audio(&a))
    }

    /// Every voice of `voices` triggered, voice k with [`wave`] `base + k`.
    fn trigger(voices: [VoiceMut<'_>; 12], base: usize) {
        for (k, v) in voices.into_iter().enumerate() {
            v.trigger_test(wave(base + k), 0.4 + 0.05 * k as f32);
        }
    }

    /// The 808 and the 909 with every voice playing, in channels 2 and 3, and two ramps; the
    /// voices `skip808` / `skip909` (by render-order index) silenced.
    fn drum_engine(skip808: &[usize], skip909: &[usize]) -> Engine {
        let mut d = Devices::placeholders();
        d.channels[0] = Box::new(Ramp(0));
        d.channels[1] = Box::new(Ramp(5));
        let mut a = Tr808::new(samples(), ProcessState::new());
        trigger(a.voices(), 0);
        for &k in skip808 {
            a.voices().into_iter().nth(k).unwrap().silence();
        }
        let mut b = Tr909::new(samples(), ProcessState::new());
        trigger(b.voices(), 20);
        for &k in skip909 {
            b.voices().into_iter().nth(k).unwrap().silence();
        }
        d.channels[2] = Box::new(a);
        d.channels[3] = Box::new(b);
        let mut s = quiet_state();
        for (c, ch) in s.mixer.channels.iter_mut().enumerate() {
            let g = 0.2 + 0.1 * c as f32;
            (ch.target_l, ch.gain_l, ch.target_r, ch.gain_r) = (g, g * 0.9, g * 0.5, g * 0.6);
            ch.send = 0.3;
        }
        engine_with(d, s)
    }

    struct Run {
        l: Vec<u32>,
        r: Vec<u32>,
        taps: Vec<Taps>,
        send: Vec<u32>,
        peaks: Vec<[f32; 4]>,
        gains: Vec<[(f32, f32); 4]>,
    }

    /// 15 blocks (counters 1 to 15: no mixer update), with the taps or without.
    fn run(e: &mut Engine, tapped: bool) -> Run {
        let mut out = Run {
            l: vec![],
            r: vec![],
            taps: vec![],
            send: vec![],
            peaks: vec![],
            gains: vec![],
        };
        for _ in 0..15 {
            let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
            let mut t: Taps = [[f32::NAN; BLOCK]; TAP_WIDTH];
            e.frame
                .block_taps(&mut l, &mut r, tapped.then_some(&mut t))
                .unwrap();
            out.l.extend(l.map(f32::to_bits));
            out.r.extend(r.map(f32::to_bits));
            out.taps.push(t);
            out.send.extend(e.frame.state.send.map(f32::to_bits));
            let ch = &e.frame.state.channels;
            out.peaks.push(std::array::from_fn(|c| ch[c].peak));
            out.gains
                .push(std::array::from_fn(|c| (ch[c].gain_l, ch[c].gain_r)));
        }
        out
    }

    fn bits(b: &Block) -> [u32; BLOCK] {
        b.map(f32::to_bits)
    }

    /// The default routing: the master, the send and the channel taps are the same with the
    /// drum outputs computed (copies) and without.
    #[test]
    fn the_default_routing_leaves_the_master_and_the_channel_taps_alone() {
        let plain = run(&mut drum_engine(&[], &[]), false);
        let tapped = run(&mut drum_engine(&[], &[]), true);
        assert_eq!(plain.l, tapped.l);
        assert_eq!(plain.r, tapped.r);
        assert_eq!(plain.send, tapped.send);
        assert_eq!(plain.peaks, tapped.peaks);
        assert!(tapped.l.iter().any(|&x| f32::from_bits(x).abs() > 1e-3));
        // a drum output off the bus changes the master without the taps too
        let mut e = drum_engine(&[], &[]);
        e.frame.routing.to_808[0] = false;
        assert_ne!(run(&mut e, false).l, plain.l);
    }

    #[test]
    fn each_drum_output_carries_its_voices_whether_on_the_bus_or_not() {
        let all = run(&mut drum_engine(&[], &[]), true);
        for (c, map, n) in [
            (2, &crate::tr808::VOICE_OUTPUT, crate::tr808::OUTPUTS.len()),
            (3, &crate::tr909::VOICE_OUTPUT, crate::tr909::OUTPUTS.len()),
        ] {
            let skips = |v: &[usize]| -> (Vec<usize>, Vec<usize>) {
                if c == 2 {
                    (v.to_vec(), vec![])
                } else {
                    (vec![], v.to_vec())
                }
            };
            for o in 0..n {
                let own: Vec<usize> = (0..12).filter(|&k| map[k] == o).collect();
                let rest: Vec<usize> = (0..12).filter(|&k| map[k] != o).collect();
                // the output's voices alone: every other voice of the machine silenced
                let (s8, s9) = skips(&rest);
                let alone = run(&mut drum_engine(&s8, &s9), true);
                // the output off the bus, and the reference: its voices silenced
                let mut off = drum_engine(&[], &[]);
                if c == 2 {
                    off.frame.routing.to_808[o] = false;
                } else {
                    off.frame.routing.to_909[o] = false;
                }
                let off = run(&mut off, true);
                let (s8, s9) = skips(&own);
                let without = run(&mut drum_engine(&s8, &s9), true);
                let tap = drum_taps(c).start + o;
                for b in 0..15 {
                    // the output is its voices' sum, on the bus (a copy) or off it
                    let want = bits(&alone.taps[b][c]);
                    assert_eq!(bits(&all.taps[b][tap]), want, "{c} {o} {b}");
                    assert_eq!(bits(&off.taps[b][tap]), want, "{c} {o} {b}");
                    // off the bus, the machine's bus (its tap), its meter, the other outputs,
                    // the send and the master are as if the voices did not play
                    for k in (0..TAP_WIDTH).filter(|&k| k != tap) {
                        assert_eq!(
                            bits(&off.taps[b][k]),
                            bits(&without.taps[b][k]),
                            "{c} {o} {b} {k}"
                        );
                    }
                    assert_eq!(off.peaks[b], without.peaks[b]);
                }
                assert_eq!(off.l, without.l, "{c} {o}");
                assert_eq!(off.r, without.r, "{c} {o}");
                assert_eq!(off.send, without.send, "{c} {o}");
                assert_ne!(off.l, all.l, "{c} {o}");
                assert!(alone.taps.iter().any(|t| t[c].iter().any(|&x| x != 0.0)));
            }
        }
    }

    #[test]
    fn a_channel_out_of_the_mix_keeps_its_meter_and_send_and_freezes_its_gains() {
        let all = run(&mut drum_engine(&[], &[]), true);
        for c in 0..4 {
            let mut off = drum_engine(&[], &[]);
            off.frame.routing.to_mix[c] = false;
            let ch = &off.frame.state.channels[c];
            let gains0 = (ch.gain_l, ch.gain_r);
            let off = run(&mut off, true);
            // the reference: the channel's gains at zero, so its pan and mix adds +0
            let mut zero = drum_engine(&[], &[]);
            let ch = &mut zero.frame.state.channels[c];
            (ch.target_l, ch.gain_l, ch.target_r, ch.gain_r) = (0.0, 0.0, 0.0, 0.0);
            let zero = run(&mut zero, true);
            assert_eq!(off.l, zero.l, "channel {c}");
            assert_eq!(off.r, zero.r, "channel {c}");
            assert_ne!(off.l, all.l, "channel {c}");
            // the send (send x level), the meter and every tap are kept
            assert_eq!(off.send, all.send, "channel {c}");
            assert_eq!(off.peaks, all.peaks, "channel {c}");
            for b in 0..15 {
                for k in 0..TAP_WIDTH {
                    assert_eq!(bits(&off.taps[b][k]), bits(&all.taps[b][k]));
                }
                // ReWire's bypass skips the smoothing: the gains freeze (quirk Q-6)
                assert_eq!(off.gains[b][c], gains0);
            }
        }
    }

    #[test]
    fn the_routing_bits_follow_the_tap_order() {
        let d = OutputRouting::default();
        assert_eq!(d.to_bits(), (1u32 << TAP_WIDTH) - 1);
        assert_eq!(OutputRouting::from_bits(u32::MAX), d);
        for k in 0..TAP_WIDTH {
            let bits = d.to_bits() & !(1 << k);
            let r = OutputRouting::from_bits(bits);
            assert_eq!(r.to_bits(), bits);
            let v: Vec<bool> = r
                .to_mix
                .iter()
                .chain(&r.to_808)
                .chain(&r.to_909)
                .copied()
                .collect();
            assert_eq!(v.iter().position(|&on| !on), Some(k));
        }
        assert_eq!((TAP_808, TAP_909, TAP_WIDTH), (4, 15, 26));
    }

    /// A channel device that records the MIDI it gets and writes a constant: the
    /// slot's probe for Passo 4 (the VSTi's proof with a real plugin is the Dexed
    /// test, `tests/vsti_slot.rs`).
    struct Probe {
        notes: Rc<RefCell<Vec<crate::rack::MidiEvent>>>,
        constant: f32,
    }
    impl SongDevice for Probe {}
    impl ChannelDevice for Probe {
        fn process(&mut self, bus: &mut Block, _ctx: &BlockContext) {
            bus.fill(self.constant);
        }
        fn midi_event(&mut self, event: &crate::rack::MidiEvent) {
            self.notes.borrow_mut().push(*event);
        }
    }

    fn probe_engine(id: u32, constant: f32) -> (Engine, Rc<RefCell<Vec<crate::rack::MidiEvent>>>) {
        let mut e = Engine::new(tables(), Devices::placeholders());
        let notes = Rc::new(RefCell::new(Vec::new()));
        let instance = crate::rack::ModuleInstance {
            spec: crate::rack::ModuleSpec {
                kind: crate::rack::ModuleKind::Tb303,
                id,
                kit: crate::rack::KitSource::Standard,
                plugin: None,
            },
            device: crate::rack::ModuleDevice::Channel(Box::new(Probe {
                notes: notes.clone(),
                constant,
            })),
            samples: None,
        };
        let mut slot = crate::rack::ModuleSlot::new(instance, 4);
        slot.mix = Frame::module_mix(&tables(), false);
        e.frame.modules.push(slot);
        (e, notes)
    }

    /// Passo 4, acceptance 4: the slot passes MIDI and returns audio — the queued
    /// notes reach the device in order, the constant reaches l/r (center pan, so
    /// both sides alike), the queue drains and nothing is dropped.
    #[test]
    fn module_slot_passes_midi_and_returns_audio() {
        let (mut e, notes) = probe_engine(7, 0.5);
        let note = |frame: u32, on: bool| crate::rack::MidiEvent {
            frame,
            channel: 0,
            note: 60,
            velocity: 100,
            on,
        };
        e.module_midi(7, note(0, true));
        e.module_midi(7, note(32, false));
        e.module_midi(99, note(0, true));
        let (l, r) = block_once(&mut e);
        assert_eq!(notes.borrow().len(), 2);
        assert_eq!(notes.borrow()[0], note(0, true));
        assert_eq!(notes.borrow()[1], note(32, false));
        assert!(e.frame.modules[0].midi.is_empty());
        assert_eq!(e.frame.modules[0].dropped, 0);
        assert!(e.frame.modules[0].mix.peak > 0.0);
        // The gain ramps from GUARD toward the target, so the last samples of the
        // first block carry the constant at about 7% of the target.
        assert!(l[63] > 0.001);
        assert!(r[63] > 0.001);
        assert!((l[63] - r[63]).abs() < 0.001);
    }

    /// Passo 4: a silent module renders nothing new — the same block, bit for bit,
    /// with and without it (old songs are byte-identical), through the real install
    /// path (`set_modules` with a plugin-less VSTi, which builds silent).
    #[test]
    fn a_silent_module_renders_nothing_new() {
        let mut bare = Engine::new(tables(), Devices::placeholders());
        let (l0, r0) = block_once(&mut bare);
        let mut with = Engine::new(tables(), Devices::placeholders());
        with.frame.set_modules(
            &[crate::rack::ModuleSpec {
                kind: crate::rack::ModuleKind::Vsti,
                id: 1,
                kit: crate::rack::KitSource::Standard,
                plugin: None,
            }],
            None,
            &|_| None,
        );
        assert_eq!(with.frame.modules.len(), 1);
        let (l1, r1) = block_once(&mut with);
        assert_eq!(l0, l1);
        assert_eq!(r0, r1);
    }

    /// Passo 4: a full queue drops the event and counts it, never blocks — 300
    /// notes into a 256-deep queue leave 256 queued and 44 dropped.
    #[test]
    fn module_midi_queue_full_drops_and_counts() {
        let (mut e, notes) = probe_engine(7, 0.0);
        for frame in 0..300 {
            e.module_midi(
                7,
                crate::rack::MidiEvent {
                    frame,
                    channel: 0,
                    note: 60,
                    velocity: 100,
                    on: true,
                },
            );
        }
        assert_eq!(
            e.frame.modules[0].midi.len(),
            crate::rack::MODULE_MIDI_QUEUE
        );
        assert_eq!(e.frame.modules[0].dropped, 44);
        let _ = block_once(&mut e);
        assert_eq!(notes.borrow().len(), crate::rack::MODULE_MIDI_QUEUE);
        assert!(e.frame.modules[0].midi.is_empty());
    }

    /// One channel sounding alone: the channel's constant at full level, every
    /// other gain at zero, the master at a steady 1.0, outside the update phase.
    fn sounding_engine_on(channel: usize, constant: f32) -> Engine {
        let mut d = Devices::placeholders();
        d.channels[channel] = Box::new(Const(constant));
        let mut s = quiet_state();
        s.mixer.channels[channel].target_l = 1.0;
        s.mixer.channels[channel].target_r = 1.0;
        engine_with(d, s)
    }

    /// A dedicated rack's spec for one owner, with only the distortion on.
    fn dist_spec(
        owner: crate::studio::DedicatedOwner,
        amount: f64,
    ) -> crate::studio::DedicatedFxSpec {
        crate::studio::DedicatedFxSpec {
            owner,
            settings: crate::studio::DedicatedFxSettings {
                dist: crate::studio::dedicated::OwnDistSettings {
                    enabled: true,
                    amount,
                    shape: 0.5,
                },
                ..crate::studio::DedicatedFxSettings::default()
            },
        }
    }

    /// Passo 5: a dedicated rack with every effect off leaves the music untouched —
    /// the rack is in the path but gates off, so the block is bit for bit the same.
    #[test]
    fn a_dedicated_rack_off_is_byte_identical() {
        let mut bare = sounding_engine_on(0, 0.5);
        let (l0, r0) = block_once(&mut bare);
        let mut with = sounding_engine_on(0, 0.5);
        with.frame.set_dedicated(&[crate::studio::DedicatedFxSpec {
            owner: crate::studio::DedicatedOwner::Fixed(0),
            settings: crate::studio::DedicatedFxSettings::default(),
        }]);
        let (l1, r1) = block_once(&mut with);
        assert_eq!(l0, l1);
        assert_eq!(r0, r1);
    }

    /// Passo 5: with the distortion on, the owner's sound changes — and only that
    /// instrument's: a rack on channel 0 leaves channel 1 alone bit for bit.
    #[test]
    fn a_dedicated_distortion_changes_only_its_own_channel() {
        let mut bare = sounding_engine_on(0, 0.5);
        let (l0, _) = block_once(&mut bare);
        let mut with = sounding_engine_on(0, 0.5);
        with.frame
            .set_dedicated(&[dist_spec(crate::studio::DedicatedOwner::Fixed(0), 1.0)]);
        let (l1, _) = block_once(&mut with);
        assert_ne!(l0, l1);
        let mut bare = sounding_engine_on(1, 0.25);
        let (l0, r0) = block_once(&mut bare);
        let mut with = sounding_engine_on(1, 0.25);
        with.frame
            .set_dedicated(&[dist_spec(crate::studio::DedicatedOwner::Fixed(0), 1.0)]);
        let (l1, r1) = block_once(&mut with);
        assert_eq!(l0, l1);
        assert_eq!(r0, r1);
    }

    /// Passo 5: the dedicated rack sits before the Master — with the master gain at
    /// zero the rack's distortion is silent too.
    #[test]
    fn a_dedicated_rack_passes_through_the_master() {
        let mut e = sounding_engine_on(0, 0.5);
        e.frame
            .set_dedicated(&[dist_spec(crate::studio::DedicatedOwner::Fixed(0), 1.0)]);
        e.frame.state.master = 0.0;
        e.frame.state.master_target = 0.0;
        let (l, r) = block_once(&mut e);
        assert_eq!(l, [0.0; BLOCK]);
        assert_eq!(r, [0.0; BLOCK]);
    }

    /// Passo 5: a module's own rack changes the module and nothing else — and a rack
    /// on a fixed channel leaves a module untouched.
    #[test]
    fn a_modules_dedicated_rack_changes_only_the_module() {
        // One warm-up block first: the distortion's input/output gains and the
        // module mix gain all ramp 0.93/0.07 per block from zero, so the first
        // block's output stays under 0.001 even when the rack works; the second
        // block is where the rack's sound is measurable (~0.002).
        let (mut bare, _) = probe_engine(7, 0.5);
        let _ = block_once(&mut bare);
        let (l0, r0) = block_once(&mut bare);
        let (mut with, _) = probe_engine(7, 0.5);
        with.frame
            .set_dedicated(&[dist_spec(crate::studio::DedicatedOwner::Fixed(0), 1.0)]);
        let _ = block_once(&mut with);
        let (l1, r1) = block_once(&mut with);
        assert_eq!(l0, l1);
        assert_eq!(r0, r1);
        let (mut with, _) = probe_engine(7, 0.5);
        with.frame
            .set_dedicated(&[dist_spec(crate::studio::DedicatedOwner::Module(7), 0.5)]);
        let _ = block_once(&mut with);
        let (l1, _) = block_once(&mut with);
        assert_ne!(l0, l1);
        assert!(l1[63] > 0.001);
    }

    /// Passo 5: removing the rack returns the channel to the Master — the next
    /// block is bit for bit the block of an engine that never had a rack.
    #[test]
    fn removing_a_dedicated_rack_returns_the_channel_to_the_master() {
        let mut a = sounding_engine_on(0, 0.5);
        a.frame
            .set_dedicated(&[dist_spec(crate::studio::DedicatedOwner::Fixed(0), 1.0)]);
        let _ = block_once(&mut a);
        a.frame.set_dedicated(&[]);
        let (l1, r1) = block_once(&mut a);
        let mut b = sounding_engine_on(0, 0.5);
        let _ = block_once(&mut b);
        let (l2, r2) = block_once(&mut b);
        assert_eq!(l1, l2);
        assert_eq!(r1, r2);
    }
}
