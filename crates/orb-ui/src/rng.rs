//! A small deterministic generator (xorshift64*): the random choice and the GENERATE menu
//! need no cryptographic randomness, and no new dependency for one number in [0, 1).
//! One generator for the whole crate: the radio's pick and the menu's `random.rs` share it.
//! Seeded from the clock (`std::time` natively, `web_time` on the web, where std's
//! clock panics).

#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

impl Rng {
    pub fn new() -> Self {
        #[cfg(target_arch = "wasm32")]
        let t = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        #[cfg(not(target_arch = "wasm32"))]
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        Self::from_seed(t)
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

    /// The next raw output (the GENERATE menu's `random.rs`).
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number in 0.0..1.0 (the GENERATE menu's `random.rs`).
    pub fn unit(&mut self) -> f64 {
        self.next_f64()
    }

    /// True with probability `p` (the GENERATE menu's `random.rs`).
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    /// A number in 0..n, n > 0 (the GENERATE menu's `random.rs`).
    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize % n
    }
}
