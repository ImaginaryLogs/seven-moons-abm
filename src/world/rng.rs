/// A small seeded generator (splitmix64). Same seed, same sequence, on every machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// An independent stream for one agent. A dwarf's draws then do not depend on how
    /// many other dwarves exist or in what order they are processed.
    pub fn for_stream(seed: u64, stream: u64) -> Self {
        let salt = Rng::new(stream).next_u64();
        Rng::new(seed ^ salt)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1): the top 24 bits, which an f32 holds exactly.
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1_u32 << 24) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_sequence() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_and_streams_give_different_sequences() {
        assert_ne!(Rng::new(1).next_u64(), Rng::new(2).next_u64());
        assert_ne!(
            Rng::for_stream(5, 0).next_u64(),
            Rng::for_stream(5, 1).next_u64()
        );
        assert_ne!(
            Rng::for_stream(5, 0).next_u64(),
            Rng::for_stream(6, 0).next_u64()
        );
    }

    #[test]
    fn floats_stay_in_the_half_open_unit_interval_and_are_roughly_uniform() {
        let mut r = Rng::new(123);
        let n = 20_000;
        let mut sum = 0.0_f64;
        let mut buckets = [0_usize; 10];
        for _ in 0..n {
            let x = r.next_f32();
            assert!((0.0..1.0).contains(&x), "{x}");
            sum += x as f64;
            buckets[(x * 10.0) as usize] += 1;
        }
        assert!((sum / n as f64 - 0.5).abs() < 0.01, "mean {}", sum / n as f64);
        for (i, count) in buckets.iter().enumerate() {
            assert!((1700..2300).contains(count), "bucket {i}: {count}");
        }
    }

    #[test]
    fn splitmix_matches_its_published_first_output_for_seed_zero() {
        // Reference value of the splitmix64 generator seeded with 0.
        assert_eq!(Rng::new(0).next_u64(), 0xE220_A839_7B1D_CDAF);
    }
}
