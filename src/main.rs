mod video;
mod entropy;
mod random;
mod hardware;

use anyhow::Result;
use clap::{Parser, ValueEnum};
use log::{error, info};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use base64::{Engine as _, engine::general_purpose};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Binary,
    Base64,
    Hex,
    Chars,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    video: PathBuf,

    #[arg(short, long, default_value_t = 1024)]
    output_size: usize,

    #[arg(short = 'f', long)]
    output_file: Option<PathBuf>,

    #[arg(short, long)]
    verbose: bool,

    #[arg(long)]
    cpu: bool,

    #[arg(long, default_value = "binary", value_enum)]
    format: OutputFormat,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let env = env_logger::Env::default()
        .filter_or("RUST_LOG", if args.verbose { "debug" } else { "info" });
    env_logger::init_from_env(env);

    info!("Starting random generator...");
    info!("Target size: {}", args.output_size);
    info!("Format: {:?}", args.format);
    info!("Video source: {:?}", args.video);

    let mut reader = video::VideoReader::new(&args.video, 320, 240)?;

    let hardware = pollster::block_on(hardware::HardwareManager::new(!args.cpu));

    let mut pool = entropy::EntropyPool::new();
    
    pool.mix_system_entropy();

    info!("Processing video frames...");
    let frames_processed = reader.process_frames(|frame_data, width, height| {
        let diff = hardware.process(frame_data, width, height);
        pool.add_bytes(&diff);
        Ok(())
    })?;

    info!("Processed {} frames.", frames_processed);
    
    if frames_processed == 0 {
        error!("No frames processed. Is the video valid?");
        return Err(anyhow::anyhow!("No frames processed"));
    }

    let seed = pool.finalize();
    let mut rng = random::RandomGenerator::new(seed);
    
    let random_bytes = rng.generate(args.output_size);

    let output_data: Vec<u8> = match args.format {
        OutputFormat::Binary => random_bytes,
        OutputFormat::Base64 => general_purpose::STANDARD.encode(&random_bytes).into_bytes(),
        OutputFormat::Hex => hex::encode(&random_bytes).into_bytes(),
        OutputFormat::Chars => {
            random_bytes.iter().map(|&b| {
                let idx = b % 94;
                idx + 33
            }).collect()
        }
    };

    if let Some(path) = args.output_file {
        info!("Writing output to {:?}", path);
        let mut file = File::create(path)?;
        file.write_all(&output_data)?;
    } else {
        let mut stdout = std::io::stdout();
        stdout.write_all(&output_data)?;
    }

    if args.verbose {
        info!("Done.");
    }
    
    Ok(())
}
