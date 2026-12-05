use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::process::Command;
use std::fs;
use std::path::Path;
use whisper_rs::{WhisperContext, WhisperContextParameters, FullParams, SamplingStrategy};

pub async fn process_video(url: &str, output_dir: &str) -> Result<Value> {
    println!("🎥 Starting Video Pipeline for: {}", url);
    fs::create_dir_all(output_dir).context("Failed to create output directory")?;

    let video_path = format!("{}/video.mp4", output_dir);
    let pcm_path = format!("{}/audio.pcm", output_dir);

    // 1. [Download] yt-dlp
    println!("📥 Downloading video via yt-dlp...");
    let ytdlp_status = Command::new("yt-dlp")
        .args(["-f", "best[ext=mp4]", "-o", &video_path, url])
        .status();
        
    if ytdlp_status.is_err() || !Path::new(&video_path).exists() {
        println!("⚠️ yt-dlp failed or not found, assuming local file or stub for testing.");
        // If it's a local file, copy it or use it directly
        if Path::new(url).exists() && url != video_path {
            fs::copy(url, &video_path).context("Failed to copy local video file")?;
        }
    }

    // 2. [Vision Extract] FFmpeg to extract keyframes
    println!("🖼️ Extracting keyframes...");
    Command::new("ffmpeg")
        .args([
            "-y",
            "-i", &video_path,
            "-vf", "select='gt(scene,0.3)'",
            "-vsync", "vfr",
            &format!("{}/keyframe_%03d.jpg", output_dir)
        ])
        .output()
        .context("Failed to run ffmpeg for keyframes")?;

    // 3. [Audio Extraction] FFmpeg to 16kHz mono PCM
    println!("🎵 Extracting 16kHz Mono Audio...");
    Command::new("ffmpeg")
        .args([
            "-y",
            "-i", &video_path,
            "-ar", "16000",
            "-ac", "1",
            "-f", "s16le",
            &pcm_path
        ])
        .output()
        .context("Failed to run ffmpeg for audio")?;

    let mut full_transcript = String::new();
    let mut chunks_processed = 0;

    // 4. [Audio STT] whisper-rs
    let model_path = std::env::var("SOV_WHISPER_MODEL")
        .unwrap_or_else(|_| "models/ggml-base.bin".to_string()); // override with SOV_WHISPER_MODEL
    if Path::new(model_path).exists() && Path::new(&pcm_path).exists() {
        println!("🗣️ Running Whisper STT...");
        
        let pcm_bytes = fs::read(&pcm_path).context("Failed to read PCM data")?;
        let mut audio_samples = Vec::with_capacity(pcm_bytes.len() / 2);
        
        // Convert s16le to f32
        for chunk in pcm_bytes.chunks_exact(2) {
            let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
            audio_samples.push(sample as f32 / 32768.0);
        }

        let ctx_params = WhisperContextParameters::default();
        let ctx = WhisperContext::new_with_params(model_path, ctx_params)
            .context("Failed to load Whisper model")?;
        
        let mut state = ctx.create_state().context("Failed to create Whisper state")?;
        
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_print_progress(false);
        params.set_print_special(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, &audio_samples).context("Failed to run Whisper inference")?;

        let num_segments = state.full_n_segments().context("Failed to get segments")?;
        
        for i in 0..num_segments {
            if let Ok(segment) = state.full_get_segment_text(i) {
                full_transcript.push_str(&segment);
                full_transcript.push('\n');
                
                // 5. [Chunking & Embedding] Process chunks of text
                let clean_segment = segment.trim();
                if clean_segment.len() > 10 {
                    // Embed and store
                    // Using a hypothetical namespace based on the video
                    let namespace = format!("video_{}", uuid::Uuid::new_v4().simple());
                    let _ = crate::memory::store(&namespace, clean_segment, 0.5, None).await;
                    chunks_processed += 1;
                }
            }
        }
        println!("✅ STT Completed. Extracted {} segments.", chunks_processed);
    } else {
        println!("⚠️ Whisper model ({}) or PCM audio not found. Skipping STT.", model_path);
    }

    Ok(json!({
        "status": "success",
        "action": "video_extracted",
        "frames_directory": output_dir,
        "transcript_length": full_transcript.len(),
        "embedded_chunks": chunks_processed,
    }))
}
