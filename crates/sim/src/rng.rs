//! Seeded deterministic RNG (SplitMix64 + xorshift64*). No `rand` dependency
//! so the harness stays offline-minimal; byte-identical across runs.

#[derive(Debug, Clone)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        // SplitMix64 seed mixing; avoid the zero-stream trap.
        let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^= z >> 31;
        if z == 0 {
            z = 0x9E3779B97F4A7C15;
        }
        Self { state: z }
    }

    /// Hash several seed parts (SplitMix-style mix per part) into one stream.
    /// Use this instead of XOR-ing seeds: when two parts are equal (the
    /// common case exp.seed == input.seed), XOR cancels to a constant and
    /// the "seed" parameter silently does nothing.
    pub fn from_parts(parts: &[u64]) -> Self {
        let mut h: u64 = 0x9E3779B97F4A7C15;
        for p in parts {
            h ^= p.wrapping_add(0x9E3779B97F4A7C15);
            h = h.wrapping_mul(0xBF58476D1CE4E5B9);
            h ^= h >> 27;
        }
        Self::new(h)
    }

    fn next_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// Uniform float in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        const DIV: f64 = (u64::MAX as f64) + 1.0;
        (self.next_u64() as f64) / DIV
    }

    pub fn next_range(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo {
            return lo;
        }
        lo + (self.next_u64() as usize % (hi - lo))
    }

    /// Fisher–Yates shuffle with this RNG.
    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            let j = self.next_range(0, i + 1);
            xs.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_stream() {
        let mut a = SeededRng::new(42);
        let mut b = SeededRng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = SeededRng::new(1);
        let mut b = SeededRng::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }
}
