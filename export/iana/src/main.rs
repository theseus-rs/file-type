//! Downloads IANA MIME type data and saves it to the `file_type` crate data directory.

use csv::ReaderBuilder;
use file_type::format::{FileFormat, SourceType};
use reqwest::Url;
use reqwest::blocking::{Client, Response};
use source_generator::generate;
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::time::Duration;
use tracing::{info, warn};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::{EnvFilter, fmt};

const CRATE_NAME: &str = env!("CARGO_PKG_NAME");
const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");
const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const MEDIA_TYPES_URL: &str = "https://www.iana.org/assignments/media-types";
const CATEGORIES: &[&str] = &[
    "application",
    "audio",
    "font",
    "haptics",
    "image",
    "message",
    "model",
    "multipart",
    "text",
    "video",
];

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
        .with_env_var("IANA_LOG")
        .from_env_lossy();

    fmt()
        .with_env_filter(env_filter)
        .fmt_fields(fmt::format::DefaultFields::new())
        .event_format(format)
        .init();
}

fn url_for_log(url: &Url) -> String {
    format!("{}{}", url.origin().ascii_serialization(), url.path())
}

fn execute(dry_run: bool) -> Result<(), Box<dyn Error>> {
    let source_dir = PathBuf::from(CRATE_DIR)
        .join("..")
        .join("..")
        .join("file_type")
        .join("src")
        .join("sources")
        .join("iana");

    let base_url = env::var("IANA_MEDIA_TYPES_URL");
    let client = Client::new();
    let mut file_formats = HashMap::new();
    let base_url = Url::parse(base_url.as_deref().unwrap_or(MEDIA_TYPES_URL))?;
    let directory = base_url.path().trim_end_matches('/');
    for category in CATEGORIES {
        let mut url = base_url.clone();
        url.set_path(&format!("{directory}/{category}.csv"));
        info!("Downloading {category} from {}", url_for_log(&url));
        let data = client
            .get(url)
            .header("User-Agent", format!("{CRATE_NAME}/{CRATE_VERSION}"))
            .timeout(Duration::from_secs(30))
            .send()
            .and_then(Response::error_for_status)
            .and_then(Response::text)
            .map_err(reqwest::Error::without_url)?;

        parse_media_types(&data, &mut file_formats)?;
    }

    let mut file_formats: Vec<FileFormat> = file_formats.values().cloned().collect();
    file_formats.sort_by_key(|file_format| file_format.id);
    generate(&file_formats, &source_dir, dry_run)?;
    Ok(())
}

#[expect(
    clippy::as_conversions,
    reason = "Fold the hash into a 32-bit ID that fits every supported usize"
)]
fn parse_media_types(data: &str, file_formats: &mut HashMap<u32, FileFormat>) -> csv::Result<()> {
    let data = data.as_bytes();
    let mut reader = ReaderBuilder::new().has_headers(true).from_reader(data);
    for result in reader.records() {
        let record = result?;
        let (Some(name), Some(media_type)) = (record.get(0), record.get(1)) else {
            continue;
        };
        let media_type = media_type.to_string();

        let mut hasher = DefaultHasher::new();
        media_type.hash(&mut hasher);
        let hash = hasher.finish();
        let high = (hash >> u32::BITS) as u32;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Take the low half of the hash for XOR folding"
        )]
        let low = hash as u32;
        let id = high ^ low;

        let media_type: &'static str = Box::leak(media_type.into_boxed_str());
        let media_types = vec![media_type];

        let file_format = FileFormat {
            id: id as usize,
            name: Box::leak(name.to_string().into_boxed_str()),
            source_type: SourceType::Iana,
            media_types: Box::leak(media_types.into_boxed_slice()),
            ..Default::default()
        };
        if let Some(file_format) = file_formats.insert(id, file_format) {
            warn!("Duplicate ID: {id}, FileFormat: {file_format:?}");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_for_log_excludes_private_components() {
        let url = Url::parse("https://user:pass@example.org:8443/files/audio.csv?key=value#part")
            .unwrap();
        assert_eq!(
            url_for_log(&url),
            "https://example.org:8443/files/audio.csv"
        );
    }

    #[test]
    fn test_incomplete_and_duplicate_records() {
        let mut formats = HashMap::new();
        parse_media_types("Name\nmissing type\n", &mut formats).unwrap();
        assert!(formats.is_empty());

        let data = "Name,Template\nold,text/plain\nnew,text/plain\n";
        parse_media_types(data, &mut formats).unwrap();
        assert_eq!(formats.len(), 1);
        assert_eq!(formats.values().next().unwrap().name, "new");
    }

    #[test]
    fn test_inconsistent_csv_columns() {
        let mut formats = HashMap::new();
        assert!(parse_media_types("Name,Template\nshort\n", &mut formats).is_err());
        assert!(formats.is_empty());
    }
}
