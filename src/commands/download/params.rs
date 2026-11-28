use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DownloadParams {
    pub urls: String,
    pub codec: String,
    pub container: String,
    pub kbps: u32,
    pub quality: String,
    pub jobs: usize,
    pub quiet: bool,
    pub keep: bool,

    pub save: bool,
    pub use_saving: bool,

    pub color: bool,

    pub only_video: bool,
    pub metadata: bool,

    pub subtitles: bool,
    pub embed_subs: bool,
    pub auto_subs: bool,

    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subtitle_langs: Vec<String>,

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
