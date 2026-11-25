use crate::{
    colors::set_colors,
    commands::download::{
        config::DownloadConfig,
        options::{extras::Extras, opts::Opts, reader::ConfigReader},
        params::DownloadParams,
    },
    config::{manager::ConfigManager, params::ConfigParams, path::PathManager},
};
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
        let (r, p) = (&self.reader, &self.params);

        let color = r.bool_opt("color", p.color);
        let path = PathManager::new(ConfigManager {
            params: ConfigParams::new(true, color),
        })
        .get_path();

        let (quiet, jobs, keep) = (
            r.bool_opt("quiet", p.quiet),
            r.int_opt("jobs", p.jobs),
            r.bool_opt("keep", p.keep),
        );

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
            let rem = if remote == "npm" {
                "ejs:npm";
            } else {
                "ejs:github";
            };
            opts.set_opts("remote", rem);
        }

        if !color {
            opts.set_opts("color", "never");
        }

        self.assemble(&mut opts);

        opts
    }

    pub fn assemble(&self, opts: &mut Opts) {
        let mut extras = Extras::new(opts, &self.reader, &self.params);
        extras.add_cookies();
        extras.add_subtitles();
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
}
