use blake3::Hasher;
use log::debug;

pub struct EntropyPool {
    hasher: Hasher,
    byte_count: usize,
}

impl EntropyPool {
    pub fn new() -> Self {
        Self {
            hasher: Hasher::new(),
            byte_count: 0,
        }
    }

    pub fn add_bytes(&mut self, data: &[u8]) {
        self.hasher.update(data);
        self.byte_count += data.len();
    }

    pub fn mix_system_entropy(&mut self) {
        let mut buf = [0u8; 32];
        if let Err(e) = getrandom::getrandom(&mut buf) {
             debug!("Failed to get system entropy: {}", e);
        } else {
            self.add_bytes(&buf);
        }
    }

    pub fn finalize(self) -> [u8; 32] {
        debug!("Finalizing entropy pool with {} bytes ingested", self.byte_count);
        *self.hasher.finalize().as_bytes()
    }
}
