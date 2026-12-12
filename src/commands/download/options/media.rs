use super::{opts::Opts, reader::ConfigReader};
use crate::{
    codecs::{AUDIO_CODECS, VIDEO_CONTAINERS, container_audio},
    commands::download::params::DownloadParams,
};

/// Builds media format and postprocessor options for yt-dlp.
///
/// Chooses between video-only, audio-only, and video-with-audio modes based
/// on the configured codec and container.
pub struct Media<'a> {
    opts: &'a mut Opts,
    reader: &'a ConfigReader,
    params: &'a DownloadParams,
}

impl<'a> Media<'a> {
    pub fn new(opts: &'a mut Opts, reader: &'a ConfigReader, params: &'a DownloadParams) -> Self {
        Self {
            opts,
            reader,
            params,
        }
    }

    fn codec(&self) -> String {
        match self.params.codec {
            Some(codec) => self.reader.str_or("codec", codec),
            None => return String::new(),
        }
    }

    fn push_pp(&mut self, pp: serde_json::Value) {
        self.opts.postprocessors_mut().push(pp);
    }

    /// Parses the quality preset into a yt-dlp format selector.
    ///
    /// Accepts `best`, `worst`, `1080`, `1080p`, or a raw format string.
    pub fn parse_quality(&self) -> String {
        match self.params.quality {
            Some(quality) => {
                let q = self.reader.str_or("quality", quality);
                let q = q.trim();

                if q.is_empty() || q == "best" {
                    return "bestvideo".to_string();
                }
                if q == "worst" {
                    return "worstvideo".to_string();
                }
                if q.parse::<i64>().is_ok() {
                    return format!("bestvideo[height<={q}]");
                }
                if let Some(stripped) = q.strip_suffix('p') {
                    if stripped.parse::<i64>().is_ok() {
                        return format!("bestvideo[height<={stripped}]");
                    }
                }
                q.to_string()
            }
            None => return String::new(),
        }
    }

    /// Builds options for video-only downloads.
    pub fn build_video_opts(&mut self) {
        self.opts.set_opts("format", self.parse_quality());

        let c = self.codec();
        if VIDEO_CONTAINERS.contains(&c.as_str()) {
            self.push_pp(serde_json::json!({
                "key": "FFmpegVideoConvertor",
                "preferedformat": c,
            }));
        }
    }

    /// Dispatches to audio-only or video-with-audio options based on codec.
    pub fn build_audio_opts(&mut self) {
        let c = self.codec();
        if AUDIO_CODECS.contains(&c.as_str()) {
            self.build_audio_only_opts(&c);
        } else if VIDEO_CONTAINERS.contains(&c.as_str()) {
            self.build_video_with_audio_opts(&c);
        }
    }

    /// Builds options for audio-only extraction.
    fn build_audio_only_opts(&mut self, codec: &str) {
        self.opts.set_opts("format", "bestaudio/best");

        let kbps = self.reader.int_opt("kbps", self.params.kbps as usize);
        self.push_pp(serde_json::json!({
            "key": "FFmpegExtractAudio",
            "preferredcodec": codec,
            "preferredquality": kbps.to_string(),
        }));

        let metadata = self.reader.bool_opt("metadata", self.params.metadata);
        if metadata {
            self.push_pp(serde_json::json!({ "key": "FFmpegMetadata" }));
            self.push_pp(serde_json::json!({ "key": "EmbedThumbnail" }));

            self.opts.set_opts("embedmetadata", true);
            self.opts.set_opts("writethumbnail", true);
        }
    }

    /// Builds options for video downloads that keep an audio track.
    fn build_video_with_audio_opts(&mut self, codec: &str) {
        let audio_ext = container_audio(codec).unwrap_or("m4a");

        self.opts.set_opts(
            "format",
            format!("{}+bestaudio[ext={audio_ext}]/best", self.parse_quality()),
        );

        self.push_pp(serde_json::json!({
            "key": "FFmpegVideoConvertor",
            "preferedformat": codec,
        }));
    }
}
