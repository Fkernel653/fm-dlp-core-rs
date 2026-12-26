use super::{extras::Extras, media::Media, opts::Opts, reader::ConfigReader};
use crate::{
    commands::config::{
        config_dir::ConfigDir, error::ConfigError, manager::ConfigManager, path::PathManager,
    },
    commands::download::{config::DownloadConfig, params::DownloadParams},
};

/// Builds a yt-dlp options map from `DownloadParams`.
///
/// Reads settings from the resolved config (so defaults, config-file overrides,
/// and CLI values are already merged before `build` is called).
pub struct OptionsBuilder<'a> {
    pub params: &'a DownloadParams,
    pub reader: ConfigReader,
}

impl<'a> OptionsBuilder<'a> {
    /// Creates a builder.
    ///
    /// Returns `Result` because `apply_config` can fail (I/O, TOML parse,
    /// serialization of `DownloadParams`).
    pub fn new(
        params: &'a DownloadParams,
        config: &'a DownloadConfig,
    ) -> Result<Self, ConfigError> {
        let applied = config.apply_config()?;
        let reader = ConfigReader::new(applied);
        Ok(Self { params, reader })
    }

    /// Builds a complete yt-dlp options map for the download.
    pub fn build(&self) -> Result<Opts, ConfigError> {
        let mut opts = Opts::new();
        let (p, r) = (self.params, &self.reader);

        let color = r.bool_opt("color", p.color);
        let quiet = r.bool_opt("quiet", p.quiet);
        let jobs = r.int_opt("jobs", p.jobs);
        let keep = r.bool_opt("keep", p.keep);

        // `full_path()` is `Option<PathBuf>` — propagate `NoConfigDir`.
        let config_file = ConfigDir::new()
            .full_path()
            .ok_or(ConfigError::NoConfigDir)?
            .join("config.toml");

        let config_manager = ConfigManager::new(config_file)?;
        let path = PathManager::new(config_manager).get_path();

        let outtmpl = path
            .join("%(title)s.%(ext)s")
            .to_string_lossy()
            .into_owned();

        opts.set_opts("quiet", quiet);
        opts.set_opts("no_warnings", quiet);
        opts.set_opts("outtmpl", outtmpl);
        opts.set_opts("concurrent_downloads", jobs);
        opts.set_opts("concurrent_fragment_downloads", jobs);
        opts.set_opts("extractor_retries", 3i64);
        opts.set_opts("postprocessors", Vec::<serde_json::Value>::new());
        opts.set_opts("keepvideo", keep);

        if let Some(ffmpeg) = r.str_opt("ffmpeg_path") {
            if !ffmpeg.is_empty() {
                opts.set_opts("ffmpeg_location", ffmpeg);
            }
        }

        if let Some(remote) = r.str_opt("remote") {
            if !remote.is_empty() {
                let rem = if remote == "npm" {
                    "ejs:npm"
                } else {
                    "ejs:github"
                };
                opts.set_opts("remote", rem);
            }
        }

        if !color {
            opts.set_opts("color", "never");
        }

        self.assemble_extras(&mut opts);
        self.assemble_media(&mut opts);
        self.merge_user_args(&mut opts);

        Ok(opts)
    }

    /// Adds cookies and subtitles to `opts`.
    pub fn assemble_extras(&self, opts: &mut Opts) {
        let mut extras = Extras::new(opts, &self.reader, &self.params);
        extras.add_cookies();
        extras.add_subtitles();
    }

    /// Adds format and postprocessor options based on media mode.
    pub fn assemble_media(&self, opts: &mut Opts) {
        let mut media = Media::new(opts, &self.reader, &self.params);

        let only_video = self.reader.bool_opt("only_video", self.params.only_video);
        if only_video {
            media.build_video_opts();
        } else {
            media.build_audio_opts();
        }
    }

    /// Merges user-provided `ytdlp_args` into `opts`.
    ///
    /// `postprocessors` are appended to the existing list; all other keys
    /// overwrite existing values.
    pub fn merge_user_args(&self, opts: &mut Opts) {
        let Some(args) = &self.params.ytdlp_args else {
            return;
        };
        let pps_k = "postprocessors";
        for (k, v) in args {
            if k == pps_k {
                let pps = opts.get_or_insert_with(pps_k, || serde_json::Value::Array(Vec::new()));
                match (pps, v) {
                    (serde_json::Value::Array(items), serde_json::Value::Array(more)) => {
                        items.extend(more.iter().cloned());
                    }
                    (serde_json::Value::Array(items), other) => {
                        items.push(other.clone());
                    }
                    (slot, other) => {
                        // Existing value wasn't an array — replace with a fresh one.
                        *slot = serde_json::Value::Array(vec![other.clone()]);
                    }
                }
            } else {
                opts.set_opts(k, v.clone());
            }
        }
    }
}
