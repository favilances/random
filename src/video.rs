use anyhow::{Context, Result};
use log::{debug, info};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};

pub struct VideoReader {
    width: u32,
    height: u32,
    child: std::process::Child,
}

impl VideoReader {
    pub fn new(path: &Path, target_width: u32, target_height: u32) -> Result<Self> {
        info!("Spawning ffmpeg for {:?}", path);
        
        let child = Command::new("ffmpeg")
            .arg("-i")
            .arg(path)
            .arg("-f")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("rgb24")
            .arg("-s")
            .arg(format!("{}x{}", target_width, target_height))
            .arg("-v")
            .arg("error") 
            .arg("-")
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .context("Failed to spawn ffmpeg command")?;

        Ok(Self {
            width: target_width,
            height: target_height,
            child,
        })
    }

    pub fn process_frames<F>(&mut self, mut callback: F) -> Result<usize>
    where
        F: FnMut(&[u8], u32, u32) -> Result<()>,
    {
        let mut frame_count = 0;
        let frame_size = (self.width * self.height * 3) as usize;
        let mut buffer = vec![0u8; frame_size];
        
        let stdout = self.child.stdout.as_mut().context("Failed to capture stdout")?;

        loop {
            match stdout.read_exact(&mut buffer) {
                Ok(_) => {
                    callback(&buffer, self.width, self.height)?;
                    frame_count += 1;
                    if frame_count % 100 == 0 {
                        debug!("Processed {} frames", frame_count);
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    break;
                }
                Err(e) => return Err(e.into()),
            }
        }
        
        let _ = self.child.wait();
        Ok(frame_count)
    }
}
