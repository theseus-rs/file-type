//! Downloads Linguist MIME type data and saves it to the `file_type` crate data directory.

use file_type::format::{FileFormat, SourceType};
use reqwest::blocking::{Client, Response};
use serde_json::Value;
use source_generator::generate;
use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::time::Duration;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::{EnvFilter, fmt};

const CRATE_NAME: &str = env!("CARGO_PKG_NAME");
const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");
const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const MIME_TYPES_URL: &str = "https://raw.githubusercontent.com/github-linguist/linguist/refs/heads/main/lib/linguist/languages.yml";

struct Language {
    id: usize,
    name: String,
    mime_type: String,
    extensions: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    initialize_tracing();
    let dry_run = env::var("DRY_RUN").is_ok();
    execute(dry_run)
}

fn initialize_tracing() {
    let format = fmt::format()
        .with_level(true)
        .with_target(false)
        .with_thread_names(true)
        .with_timer(fmt::time::uptime())
        .compact();
    let env_filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .with_env_var("LINGUIST_LOG")
        .from_env_lossy();

    fmt()
        .with_env_filter(env_filter)
        .fmt_fields(fmt::format::DefaultFields::new())
        .event_format(format)
        .init();
}

fn execute(dry_run: bool) -> Result<(), Box<dyn Error>> {
    let source_dir = PathBuf::from(CRATE_DIR)
        .join("..")
        .join("..")
        .join("file_type")
        .join("src")
        .join("sources")
        .join("linguist");

    let url = env::var("LINGUIST_LANGUAGES_URL");
    let client = Client::new();
    let language_data = client
        .get(url.as_deref().unwrap_or(MIME_TYPES_URL))
        .header("User-Agent", format!("{CRATE_NAME}/{CRATE_VERSION}"))
        .timeout(Duration::from_secs(30))
        .send()
        .and_then(Response::error_for_status)
        .and_then(Response::text)
        .map_err(reqwest::Error::without_url)?;

    let mime_types = parse_languages(&language_data)?;
    let mut file_formats = process_languages(mime_types);
    file_formats.sort_by_key(|file_format| file_format.id);
    generate(&file_formats, &source_dir, dry_run)?;
    Ok(())
}

fn parse_languages(yaml: &str) -> Result<Vec<Language>, Box<dyn Error>> {
    let mut languages = Vec::new();
    let json: Value = serde_saphyr::from_str(yaml)?;
    let language_map = json.as_object().ok_or("Invalid JSON")?;

    for (name, language) in language_map {
        let language = language.as_object().ok_or("Invalid language map")?;
        let id = language
            .get("language_id")
            .and_then(Value::as_u64)
            .and_then(|id| usize::try_from(id).ok())
            .ok_or("Invalid language id")?;
        let mime_type = match language.get("codemirror_mime_type") {
            Some(mime_type) => mime_type.as_str().ok_or("Invalid mime type")?.to_string(),
            None => String::new(),
        };
        let mut extensions = match language.get("extensions") {
            Some(Value::Array(extensions)) => extensions
                .iter()
                .map(|extension| {
                    let extension = extension.as_str().ok_or("Invalid extension")?;
                    Ok(extension.trim_start_matches('.').to_string())
                })
                .collect::<Result<Vec<_>, &str>>()?,
            _ => Vec::new(),
        };
        extensions.sort();

        languages.push(Language {
            id,
            name: name.clone(),
            mime_type,
            extensions,
        });
    }

    Ok(languages)
}

fn process_languages(languages: Vec<Language>) -> Vec<FileFormat> {
    let mut file_formats = Vec::new();

    for language in languages {
        let extensions = &language.extensions;
        let extensions = extensions
            .iter()
            .map(|extension| {
                let extension: &'static str = Box::leak(extension.clone().into_boxed_str());
                extension
            })
            .collect::<Vec<&str>>();
        let mime_type = &language.mime_type;
        let mut media_types = Vec::new();
        if !mime_type.is_empty() {
            media_types.push(mime_type.clone());
        }
        let media_types = media_types
            .iter()
            .map(|media_type| {
                let media_type: &'static str = Box::leak(media_type.clone().into_boxed_str());
                media_type
            })
            .collect::<Vec<&str>>();

        let file_format = FileFormat {
            id: language.id,
            source_type: SourceType::Linguist,
            name: Box::leak(language.name.into_boxed_str()),
            extensions: Box::leak(extensions.into_boxed_slice()),
            media_types: Box::leak(media_types.into_boxed_slice()),
            ..Default::default()
        };
        file_formats.push(file_format);
    }

    file_formats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_extensions_and_defaults() {
        let languages = parse_languages(
            "Example: {language_id: 1, extensions: [.z, .a]}\nText: {language_id: 2}",
        )
        .unwrap();
        let example = languages.first().unwrap();
        assert_eq!(example.extensions, ["a", "z"]);
        assert_eq!(example.mime_type, "");
        assert_eq!(languages.last().unwrap().extensions, Vec::<String>::new());
    }

    #[test]
    fn test_invalid_language_metadata() {
        assert!(parse_languages("Rust: [").is_err());
        for (yaml, expected) in [
            ("[]", "Invalid JSON"),
            ("Rust: null", "Invalid language map"),
            ("Rust: {}", "Invalid language id"),
            (
                "Rust: {language_id: 1, codemirror_mime_type: 42}",
                "Invalid mime type",
            ),
            (
                "Rust: {language_id: 1, extensions: [42]}",
                "Invalid extension",
            ),
        ] {
            let error = parse_languages(yaml)
                .err()
                .expect("invalid language metadata");
            assert_eq!(error.to_string(), expected);
        }
    }
}
