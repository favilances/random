use anyhow::{Context, Result};
use log::{info, warn};
use rayon::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub trait FrameProcessor {
    fn process_frame(&self, frame: &[u8], width: u32, height: u32) -> Vec<u8>;
}

pub struct CpuProcessor {
    prev_frame: std::sync::Mutex<Option<Vec<u8>>>,
}

impl CpuProcessor {
    pub fn new() -> Self {
        Self {
            prev_frame: std::sync::Mutex::new(None),
        }
    }
}

impl FrameProcessor for CpuProcessor {
    fn process_frame(&self, frame: &[u8], _width: u32, _height: u32) -> Vec<u8> {
        let mut prev_guard = self.prev_frame.lock().unwrap();
        
        let diff = if let Some(prev) = prev_guard.as_ref() {
            frame.iter().zip(prev.iter()).map(|(a, b)| a.wrapping_sub(*b)).collect()
        } else {
            frame.to_vec()
        };

        *prev_guard = Some(frame.to_vec());
        diff
    }
}

pub struct HardwareManager {
    processor: Box<dyn FrameProcessor + Send + Sync>,
}

impl HardwareManager {
    pub async fn new(prefer_gpu: bool) -> Self {
        let processor: Box<dyn FrameProcessor + Send + Sync> = if prefer_gpu {
            match Self::init_gpu().await {
                 Ok(p) => {
                     info!("GPU acceleration enabled");
                     p
                 },
                 Err(e) => {
                     warn!("GPU initialization failed: {}. Falling back to CPU.", e);
                     Box::new(CpuProcessor::new())
                 }
            }
        } else {
             info!("Running in CPU mode");
             Box::new(CpuProcessor::new())
        };

        Self { processor }
    }

    async fn init_gpu() -> Result<Box<dyn FrameProcessor + Send + Sync>> {
         Err(anyhow::anyhow!("GPU implementation pending"))
    }

    pub fn process(&self, frame: &[u8], width: u32, height: u32) -> Vec<u8> {
        self.processor.process_frame(frame, width, height)
    }
}
