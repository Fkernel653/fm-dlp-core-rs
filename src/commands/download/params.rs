use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DownloadParams {
    pub urls: String,
    pub codec: String,
    pub kbps: u32,
    pub quality: String,
    pub jobs: usize,
    pub quiet: bool,
    pub metadata: bool,
    pub keep: bool,
    pub save: bool,
    pub use_config: bool,
    pub only_video: bool,
    pub color: bool,

    pub subtitles: bool,
    pub embed_subs: bool,
    pub auto_subs: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle_langs: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ffmpeg_path: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_file: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookies: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ytdlp_args: Option<HashMap<String, serde_json::Value>>,
}
