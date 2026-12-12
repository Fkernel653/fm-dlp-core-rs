use super::{opts::Opts, reader::ConfigReader};
use crate::{codecs::VIDEO_CONTAINERS, commands::download::params::DownloadParams};
use std::path::PathBuf;

/// Adds auxiliary yt-dlp options (cookies, subtitles) to an [`Opts`] map.
pub struct Extras<'a> {
    opts: &'a mut Opts,
    reader: &'a ConfigReader,
    params: &'a DownloadParams,
}

impl<'a> Extras<'a> {
    pub fn new(opts: &'a mut Opts, reader: &'a ConfigReader, params: &'a DownloadParams) -> Self {
        Self {
            opts,
            reader,
            params,
        }
    }

    /// Adds cookie options if `cookies` is set.
    ///
    /// A path pointing to an existing file yields `cookiefile`; otherwise
    /// the value is treated as a browser name (`cookiesfrombrowser`).
    pub fn add_cookies(&mut self) {
        let Some(c) = self.reader.str_opt("cookies") else {
            return;
        };
        if c.is_empty() {
            return;
        }

        let c_path = PathBuf::from(&c);
        let value = c_path.to_string_lossy().into_owned();

        let key = if c_path.is_file() {
            "cookiefile"
        } else {
            "cookiesfrombrowser"
        };
        self.opts.set_opts(key, value);
    }

    /// Adds subtitle options if enabled.
    ///
    /// Handles auto-generated subtitles, language selection, and embedding
    /// (only for video containers).
    pub fn add_subtitles(&mut self) {
        let r = &self.reader;
        let auto = r.bool_opt("auto_subs", self.params.auto_subs);
        if auto {
            self.opts.set_opts("writeautomaticsub", true);
            return;
        }

        let sub = r.bool_opt("subtitles", self.params.subtitles);
        if !sub {
            return;
        }

        let langs: Vec<String> = r
            .str_opt("subtitle_langs")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();

        self.opts.set_opts("writesubtitles", true);
        self.opts.set_opts("subtitleslangs", langs);

        let embed = r.bool_opt("embed_subs", self.params.embed_subs);
        if !embed {
            return;
        }
        match self.params.codec {
            Some(codec) => {
                let codec = r.str_or("codec", codec);
                if !VIDEO_CONTAINERS.iter().any(|c| codec.contains(c)) {
                    return;
                }

                self.opts.set_opts("embedsubtitles", true);
                self.opts
                    .postprocessors_mut()
                    .push(serde_json::json!({ "key": "FFmpegEmbedSubtitle" }));
            }
            None => return,
        }
    }
}
