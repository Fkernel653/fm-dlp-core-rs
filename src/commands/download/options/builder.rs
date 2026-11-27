use crate::{
    colors::set_colors,
    commands::download::{
        config::DownloadConfig,
        options::{extras::Extras, media::Media, opts::Opts, reader::ConfigReader},
        params::DownloadParams,
    },
    config::{manager::ConfigManager, params::ConfigParams, path::PathManager},
};

pub struct OptionsBuilder {
    pub params: DownloadParams,
    pub reader: ConfigReader,
}

impl OptionsBuilder {
    pub fn new(params: DownloadParams, config: DownloadConfig) -> Self {
        let applied = config.apply_config();
        let reader = ConfigReader::new(applied.clone());

        let color = reader.bool_opt("color", params.color);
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

        self.assemble_extras(&mut opts);
        self.assemble_media(&mut opts);

        opts
    }

    pub fn assemble_extras(&self, opts: &mut Opts) {
        let mut extras = Extras::new(opts, &self.reader, &self.params);
        extras.add_cookies();
        extras.add_subtitles();
    }

    pub fn assemble_media(&self, opts: &mut Opts) {
        let mut media = Media::new(opts, &self.reader, &self.params);

        let only_video = self.reader.bool_opt("reader", self.params.only_video);
        if only_video {
            media.build_video_opts();
        } else {
            media.build_audio_opts();
        }
    }
}
