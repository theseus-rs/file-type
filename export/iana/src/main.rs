//! Downloads IANA MIME type data and saves it to the `file_type` crate data directory.

use csv::ReaderBuilder;
use file_type::format::{FileFormat, SourceType};
use reqwest::blocking::Client;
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

fn execute(dry_run: bool) -> Result<(), Box<dyn Error>> {
    let source_dir = PathBuf::from(CRATE_DIR)
        .join("..")
        .join("..")
        .join("file_type")
        .join("src")
        .join("sources")
        .join("iana");

    let client = Client::new();
    let mut file_formats = HashMap::new();
    for category in CATEGORIES {
        let url = format!("{MEDIA_TYPES_URL}/{category}.csv");
        info!("Downloading {category}: {url}");
        let response = client
            .get(url)
            .header("User-Agent", format!("{CRATE_NAME}/{CRATE_VERSION}"))
            .timeout(Duration::from_secs(30))
            .send()?;

        let data = response.text()?;
        parse_media_types(data, &mut file_formats)?;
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
fn parse_media_types<S: AsRef<str>>(
    data: S,
    file_formats: &mut HashMap<u32, FileFormat>,
) -> csv::Result<()> {
    let data = data.as_ref().as_bytes();
    let mut reader = ReaderBuilder::new().has_headers(true).from_reader(data);
    for result in reader.records() {
        let record = result?;
        if record.len() < 2 {
            continue;
        }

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
    fn test_main() {
        let result = main();
        assert!(result.is_ok());
    }
}
