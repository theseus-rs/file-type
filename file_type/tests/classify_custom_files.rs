#![cfg(all(feature = "std", feature = "wikidata"))]

use file_type::FileType;
use file_type::format::SourceType;
use std::error::Error;

type TestResult = Result<(), Box<dyn Error>>;

fn data_dir() -> std::path::PathBuf {
    let crate_dir = env!("CARGO_MANIFEST_DIR");
    std::path::PathBuf::from(crate_dir)
        .join("..")
        .join("test_data")
        .join("custom")
}

fn test_file(
    file_name: &str,
    expected_id: usize,
    expected_source_type: &SourceType,
    expected_media_type: Option<&str>,
) -> TestResult {
    let data_dir = data_dir();
    let path = data_dir.join(file_name);
    let file_type = FileType::try_from_file(path)?;
    if file_type.id() != expected_id {
        return Err(format!(
            "{file_name} has ID {}, expected {expected_id}",
            file_type.id()
        )
        .into());
    }
    if file_type.source_type() != expected_source_type {
        return Err(format!(
            "{file_name} has source {:?}, expected {expected_source_type:?}",
            file_type.source_type()
        )
        .into());
    }
    let media_types = file_type.media_types();
    if let Some(expected) = expected_media_type {
        if !media_types.contains(&expected) {
            return Err(format!("{file_name} is missing {expected} in {media_types:?}").into());
        }
    } else if !media_types.is_empty() {
        return Err(format!("{file_name} has unexpected media types {media_types:?}").into());
    }
    Ok(())
}

#[test]
fn test_arrow_file() -> TestResult {
    test_file(
        "users.arrow",
        133_285_299,
        &SourceType::Wikidata,
        Some("application/vnd.apache.arrow.file"),
    )
}

#[test]
fn test_avro_file() -> TestResult {
    test_file("users.avro", 105_855_052, &SourceType::Wikidata, None)
}

#[test]
fn test_csv_file() -> TestResult {
    test_file(
        "users.csv",
        935_809,
        &SourceType::Wikidata,
        Some("text/csv"),
    )
}

#[test]
fn test_duckdb_file() -> TestResult {
    test_file("users.duckdb", 133_271_766, &SourceType::Wikidata, None)
}

#[test]
fn test_json_file() -> TestResult {
    test_file(
        "users.json",
        2_063,
        &SourceType::Wikidata,
        Some("application/json"),
    )
}

#[test]
fn test_jsonl_file() -> TestResult {
    test_file(
        "users.jsonl",
        111_841_144,
        &SourceType::Wikidata,
        Some("application/jsonl"),
    )
}

#[test]
fn test_ods_file() -> TestResult {
    test_file(
        "users.ods",
        27_203_692,
        &SourceType::Wikidata,
        Some("application/vnd.oasis.opendocument.spreadsheet"),
    )
}

#[test]
fn test_orc_file() -> TestResult {
    test_file("users.orc", 60_767_426, &SourceType::Wikidata, None)
}

#[test]
fn test_parquet_file() -> TestResult {
    test_file(
        "users.parquet",
        28_915_683,
        &SourceType::Wikidata,
        Some("application/vnd.apache.parquet"),
    )
}

#[test]
fn test_sqlite3_file() -> TestResult {
    test_file(
        "users.sqlite3",
        28_600_453,
        &SourceType::Wikidata,
        Some("application/vnd.sqlite3"),
    )
}

#[test]
fn test_tsv_file() -> TestResult {
    // Wikidata is currently mis-classifying this file as wikidata/1194435 instead of wikidata/3513566
    test_file(
        "users.tsv",
        1_194_435,
        &SourceType::Wikidata,
        Some("video/mp2t"),
    )
}

#[test]
fn test_xlsx_file() -> TestResult {
    test_file(
        "users.xlsx",
        3_570_403,
        &SourceType::Wikidata,
        Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    )
}

#[test]
fn test_xml_file() -> TestResult {
    test_file(
        "users.xml",
        59_851_322,
        &SourceType::Wikidata,
        Some("text/xml"),
    )
}

#[test]
fn test_yaml_file() -> TestResult {
    test_file(
        "users.yaml",
        281_876,
        &SourceType::Wikidata,
        Some("application/yaml"),
    )
}

//
// Compression formats
//

#[test]
fn test_compression_br() -> TestResult {
    test_file(
        "users.csv.br",
        133_452_018,
        &SourceType::Wikidata,
        Some("application/x-br"),
    )
}

#[test]
fn test_compression_bz2() -> TestResult {
    // Wikidata is currently mis-classifying this file as wikidata/25822040 instead of wikidata/27866052
    test_file(
        "users.csv.bz2",
        25_822_040,
        &SourceType::Wikidata,
        Some("application/vnd.openstreetmap.data+xml"),
    )
}

#[test]
fn test_compression_gz() -> TestResult {
    test_file(
        "users.csv.gz",
        10_287_816,
        &SourceType::Wikidata,
        Some("application/gzip"),
    )
}

#[test]
fn test_compression_lz4() -> TestResult {
    test_file(
        "users.csv.lz4",
        28_770_292,
        &SourceType::Wikidata,
        Some("application/x-lz4"),
    )
}

#[test]
fn test_compression_xz() -> TestResult {
    test_file(
        "users.csv.xz",
        162_839,
        &SourceType::Wikidata,
        Some("application/x-xz"),
    )
}

#[test]
fn test_compression_zst() -> TestResult {
    test_file(
        "users.csv.zst",
        105_853_477,
        &SourceType::Wikidata,
        Some("application/octet-stream"),
    )
}
