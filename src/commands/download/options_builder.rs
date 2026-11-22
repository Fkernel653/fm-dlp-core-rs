use crate::{
    codecs::VIDEO_CONTAINERS,
    colors::set_colors,
    commands::download::{config::DownloadConfig, params::DownloadParams},
    config::{manager::ConfigManager, params::ConfigParams, path::PathManager},
};
use std::{any::Any, collections::HashMap, path::PathBuf};
use toml::{Value, map::Map};

pub type Opts = HashMap<&'static str, Box<dyn Any>>;

pub struct OptionsBuilder {
    pub params: DownloadParams,
    pub applied: Map<String, Value>,
}

impl OptionsBuilder {
    pub fn new(params: DownloadParams, config: DownloadConfig) -> Self {
        let applied = config.apply_config();

        let color = applied
            .get("color")
            .and_then(Value::as_bool)
            .unwrap_or(params.color);
        set_colors(color);

        Self { params, applied }
    }

    fn bool_opt(&self, key: &str, default: bool) -> bool {
        self.applied
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(default)
    }

    fn int_opt(&self, key: &str, default: usize) -> usize {
        self.applied
            .get(key)
            .and_then(Value::as_integer)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(default)
    }

    fn str_opt(&self, key: &str) -> Option<String> {
        self.applied
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    fn str_or(&self, key: &str, default: &str) -> String {
        self.str_opt(key).unwrap_or_else(|| default.to_owned())
    }

    pub fn build(&self) -> Opts {
        let color = self.bool_opt("color", self.params.color);
        let params = ConfigParams::new(true, color);
        let path = PathManager::new(params.clone(), ConfigManager { params }).get_path();

        let quiet = self.bool_opt("quiet", self.params.quiet);
        let jobs = self.int_opt("jobs", self.params.jobs);
        let keep = self.bool_opt("keep", self.params.keep);

        let outtmpl = path
            .join("%(title)s.%(ext)s")
            .to_string_lossy()
            .into_owned();

        let mut opts: Opts = HashMap::new();
        opts.insert("quiet", Box::new(quiet));
        opts.insert("no_warnings", Box::new(quiet));
        opts.insert("outtmpl", Box::new(outtmpl));
        opts.insert("concurrent_downloads", Box::new(jobs));
        opts.insert("concurrent_fragment_downloads", Box::new(jobs));
        opts.insert("extractor_retries", Box::new(3i64));
        opts.insert("postprocessors", Box::new(Vec::<serde_json::Value>::new()));
        opts.insert("keepvideo", Box::new(keep));

        opts
    }

    pub fn assemble(&self) -> Opts {
        let mut opts = self.build();
        self.add_cookies(&mut opts);
        self.add_subtitles(&mut opts);
        opts
    }

    pub fn parse_quality(&self) -> String {
        let q = self.str_or("quality", &self.params.quality);
        let q = q.trim();

        if q.is_empty() {
            return "bestvideo".to_string();
        }
        if q == "best" {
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
        let Some(c) = self.str_opt("cookies") else {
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
        opts.insert(key, Box::new(value));
    }

    pub fn add_subtitles(&self, opts: &mut Opts) {
        let auto = self.bool_opt("auto_subs", self.params.auto_subs);
        if auto {
            opts.insert("writeautomaticsub", Box::new(true));
            return;
        }

        let sub = self.bool_opt("subtitles", self.params.subtitles);
        if !sub {
            return;
        }

        let langs: Vec<String> = self
            .str_opt("subtitle_langs")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();

        opts.insert("writesubtitles", Box::new(true));
        opts.insert("subtitleslangs", Box::new(langs));

        let embed = self.bool_opt("embed_subs", self.params.embed_subs);
        if !embed {
            return;
        }

        let codec = self.str_or("codec", &self.params.codec);
        if !VIDEO_CONTAINERS.iter().any(|c| codec.contains(c)) {
            return;
        }

        opts.insert("embedsubtitles", Box::new(true));

        let pps = opts
            .entry("postprocessors")
            .or_insert_with(|| Box::new(Vec::<serde_json::Value>::new()))
            .downcast_mut::<Vec<serde_json::Value>>()
            .expect("postprocessors must be Vec<serde_json::Value>");

        pps.push(serde_json::json!({ "key": "FFmpegEmbedSubtitle" }));
    }
}
