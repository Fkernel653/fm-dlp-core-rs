use std::path::Path;

use crate::colors::{error, info};

/// Parses URLs from a string or file.
pub struct UrlParser {
    pub urls: &'static str,
    pub quiet: bool,
}

impl UrlParser {
    pub fn new(urls: &'static str, quiet: bool) -> Self {
        Self { urls, quiet }
    }

    /// Parses URLs from a string or file path.
    ///
    /// Comma- and whitespace-separated tokens are accepted. If `urls` points
    /// to a file, each non-empty, non-comment line is parsed.
    pub fn parse(&self) -> Vec<String> {
        if self.urls.is_empty() {
            return Vec::new();
        }

        let url_path = Path::new(&self.urls);
        if url_path.is_file() {
            return self.parse_url_file(url_path);
        }

        self.urls
            .replace(',', " ")
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect()
    }

    /// Reads URLs from a file, skipping empty lines and `#` comments.
    fn parse_url_file(&self, file_path: &Path) -> Vec<String> {
        let content = match std::fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{}", error(&format!("Failed to read URL file: {e}")));
                return Vec::new();
            }
        };

        let mut urls = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') {
                urls.extend(
                    trimmed
                        .replace(',', " ")
                        .split_whitespace()
                        .filter(|s| !s.is_empty())
                        .map(String::from),
                );
            }
        }

        if !self.quiet {
            println!(
                "{}",
                info(&format!(
                    "Loaded {} URLs from file: {}",
                    urls.len(),
                    self.urls
                ))
            );
        }

        urls
    }
}
