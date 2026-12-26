use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Data container for all download configuration parameters.
///
/// Aggregates all settings required for a download operation: URL, format
/// preferences (codec, bitrate, quality), output handling (path, keep, save),
/// and authentication (cookies).
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DownloadParams {
    /// Target URL(s).
    #[serde(skip_serializing)]
    pub urls: &'static str,

    /// Number of concurrent download workers.
    pub jobs: usize,

    /// Audio format (mp3, m4a, flac, wav, opus, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec: Option<&'static str>,

    /// Audio bitrate in kbps.
    pub kbps: u32,

    /// Container format (mp4, mkv, webm, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container: Option<&'static str>,

    /// Video quality preset (e.g., '1080p', '720p', 'best').
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<&'static str>,

    /// Suppress console output if true.
    pub quiet: bool,

    /// Keep intermediate files after download if true.
    pub keep: bool,

    /// Persist configuration for future use if true.
    #[serde(skip_serializing)]
    pub save_config: bool,

    /// Load settings from config file if true.
    #[serde(skip_serializing)]
    pub use_saving: bool,

    /// Enable colored console output if true.
    pub color: bool,

    /// Download video only (skip audio extraction) if true.
    pub only_video: bool,

    /// Expand playlist URLs into individual video URLs if true.
    pub playlist: bool,

    /// Embed tags and thumbnails if true.
    pub metadata: bool,

    /// Download subtitles if true.
    pub subtitles: bool,

    /// Embed subtitles into the video container if true.
    pub embed_subs: bool,

    /// Include auto-generated subtitles if true.
    pub auto_subs: bool,

    /// Subtitle language codes (e.g. ["en", "ru"]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subtitle_langs: Vec<String>,

    /// Output directory path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,

    /// Path to the FFmpeg binary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ffmpeg_path: Option<String>,

    /// Custom path to the TOML config file. If None, the platform-specific default is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_file: Option<String>,

    /// Path to Netscape-format cookies file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookies: Option<String>,

    /// Remote destination path for uploads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,

    /// Additional raw yt-dlp CLI-style arguments.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ytdlp_args: Option<HashMap<String, serde_json::Value>>,
}
