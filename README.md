# Random - Video Entropy Generator

A tool that generates cryptographically secure random data by harvesting entropy from video files. Inspired by Cloudflare's lava lamps.

## Requirements
- **Rust**: To build the project.
- **FFmpeg**: Must be installed and available in your terminal.

## Build
```bash
cargo build --release
```

## Usage Examples

### 1. Generate a Complex Password
Generate a 50-character secure string using printable characters:
```bash
./target/release/random --video test_video.mp4 --format chars --output-size 50
```
> Output: `Kzw3eRBz%bfPyqQEUNqz3g#8fj...`

### 2. Generate an API Key (Base64)
Generate 32 bytes of randomness encoded as Base64:
```bash
./target/release/random --video test_video.mp4 --format base64 --output-size 32
```
> Output: `fsN8JAz7KDMZjspUVfGUhNhiR...`

### 3. Generate a Hex String
```bash
./target/release/random --video test_video.mp4 --format hex --output-size 16
```
> Output: `a1b2c3d4e5...`

### 4. Save to File
Save 1 KB (1024 bytes) of raw binary data to a file:
```bash
./target/release/random --video test_video.mp4 --output-size 1024 --output-file random.bin
```

---
**Note:** The quality of randomness depends on the amount of change/movement in your video file.
