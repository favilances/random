use rand::RngCore;
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;

pub struct RandomGenerator {
    rng: ChaCha20Rng,
}

impl RandomGenerator {
    pub fn new(seed: [u8; 32]) -> Self {
        Self {
            rng: ChaCha20Rng::from_seed(seed),
        }
    }

    pub fn generate(&mut self, size: usize) -> Vec<u8> {
        let mut buffer = vec![0u8; size];
        self.rng.fill_bytes(&mut buffer);
        buffer
    }
}
