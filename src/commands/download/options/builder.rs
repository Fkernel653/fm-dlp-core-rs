use crate::{
    codecs::VIDEO_CONTAINERS,
    colors::set_colors,
    commands::download::{
        config::DownloadConfig,
        options::{opts::Opts, reader::ConfigReader},
        params::DownloadParams,
    },
    config::{manager::ConfigManager, params::ConfigParams, path::PathManager},
};
use std::path::PathBuf;
use toml::Value;

pub struct OptionsBuilder {
    pub params: DownloadParams,
    pub reader: ConfigReader,
}

impl OptionsBuilder {
    pub fn new(params: DownloadParams, config: DownloadConfig) -> Self {
        let applied = config.apply_config();
        let reader = ConfigReader::new(applied.clone());

        let color = applied
            .get("color")
            .and_then(Value::as_bool)
            .unwrap_or(params.color);
        set_colors(color);

        Self { params, reader }
    }

    pub fn build(&self) -> Opts {
        let mut opts = Opts::new();
        let r = &self.reader;

        let color = r.bool_opt("color", self.params.color);
        let config_params = ConfigParams::new(true, color);
        let path = PathManager::new(
            config_params.clone(),
            ConfigManager {
                params: config_params,
            },
        )
        .get_path();

        let quiet = r.bool_opt("quiet", self.params.quiet);
        let jobs = r.int_opt("jobs", self.params.jobs);
        let keep = r.bool_opt("keep", self.params.keep);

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

        if let Some(ffmpeg) = r.str_opt("ffmpeg_path")
            && !ffmpeg.is_empty()
        {
            opts.set_opts("ffmpeg_location", ffmpeg);
        }

        if let Some(remote) = r.str_opt("remote")
            && !remote.is_empty()
        {
            let r = if remote == "npm" {
                "ejs:npm";
            } else {
                "ejs:github";
            };
            opts.set_opts("remote", r);
        }

        if !color {
            opts.set_opts("color", "never");
        }

        self.assemble();

        opts
    }

    pub fn assemble(&self) -> Opts {
        let mut opts = self.build();
        self.add_cookies(&mut opts);
        self.add_subtitles(&mut opts);
        opts
    }

    pub fn parse_quality(&self) -> String {
        let q = self.reader.str_or("quality", &self.params.quality);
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
        if let Some(stripped) = q.strip_suffix('p')
            && stripped.parse::<i64>().is_ok()
        {
            return format!("bestvideo[height<={stripped}]");
        }
        q.to_string()
    }

    pub fn add_cookies(&self, opts: &mut Opts) {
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
        opts.set_opts(key, value);
    }

    pub fn add_subtitles(&self, opts: &mut Opts) {
        let r = &self.reader;
        let auto = r.bool_opt("auto_subs", self.params.auto_subs);
        if auto {
            opts.set_opts("writeautomaticsub", true);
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

        opts.set_opts("writesubtitles", true);
        opts.set_opts("subtitleslangs", langs);

        let embed = r.bool_opt("embed_subs", self.params.embed_subs);
        if !embed {
            return;
        }

        let codec = r.str_or("codec", &self.params.codec);
        if !VIDEO_CONTAINERS.iter().any(|c| codec.contains(c)) {
            return;
        }

        opts.set_opts("embedsubtitles", true);

        let pps = opts.get_or_insert_with("postprocessors", Vec::<serde_json::Value>::new);
        pps.push(serde_json::json!({ "key": "FFmpegEmbedSubtitle" }));
    }
}
