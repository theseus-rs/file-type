use criterion::{Criterion, criterion_group, criterion_main};
use file_type::FileType;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

const CRATE_DIR: &str = env!("CARGO_MANIFEST_DIR");
const PNG_EXTENSION: &str = "png";
const PNG_MEDIA_TYPE: &str = "image/png";

#[expect(
    clippy::expect_used,
    reason = "Criterion cannot report setup errors through a Result"
)]
fn benchmarks(criterion: &mut Criterion) {
    bench_lifecycle(criterion).expect("failed to initialize file type benchmarks");
}

fn large_bytes() -> Vec<u8> {
    let length = 1_usize << 31_u32;
    let mut bytes = vec![0; length];
    if let Some(prefix) = bytes.get_mut(..6) {
        prefix.copy_from_slice(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]);
    }
    if let Some(suffix) = bytes.get_mut(length - 2..) {
        suffix.copy_from_slice(&[0x59, 0x5A]);
    }
    bytes
}

fn bench_lifecycle(criterion: &mut Criterion) -> Result<(), Box<dyn Error>> {
    let file = PathBuf::from(CRATE_DIR)
        .join("..")
        .join("test_data")
        .join("wikidata")
        .join("wikidata-178051-signature-0.png");
    let bytes = fs::read(&file)?;
    let large_bytes = large_bytes();

    criterion.bench_function("file_type::from_extension", |bencher| {
        bencher.iter(|| FileType::from_extension(PNG_EXTENSION));
    });

    criterion.bench_function("file_type::from_media_type", |bencher| {
        bencher.iter(|| FileType::from_media_type(PNG_MEDIA_TYPE));
    });

    criterion.bench_function("file_type::from_bytes", |bencher| {
        bencher.iter(|| FileType::from_bytes(&bytes));
    });

    #[cfg(feature = "std")]
    criterion.bench_function("file_type::try_from_file", |bencher| {
        bencher.iter(|| FileType::try_from_file(&file));
    });

    criterion.bench_function("file_type::from_bytes (2GiB)", |bencher| {
        bencher.iter(|| FileType::from_bytes(&large_bytes));
    });

    //
    // Comparison testing to the file-format crate
    //

    criterion.bench_function("file-format::from_bytes", |bencher| {
        bencher.iter(|| file_format::FileFormat::from_bytes(&bytes));
    });

    criterion.bench_function("file-format::from_bytes (2GiB)", |bencher| {
        bencher.iter(|| file_format::FileFormat::from_bytes(&large_bytes));
    });

    //
    // Comparison testing to the infer crate
    //

    criterion.bench_function("infer::from_bytes", |bencher| {
        bencher.iter(|| infer::get(&bytes));
    });

    criterion.bench_function("infer::from_bytes (2GiB)", |bencher| {
        bencher.iter(|| infer::get(&large_bytes));
    });

    //
    // Comparison testing to the magic crate
    //
    #[cfg(target_os = "linux")]
    {
        let cookie = magic::Cookie::open(magic::cookie::Flags::default())?;
        let cookie = cookie.load(&magic::cookie::DatabasePaths::default())?;

        criterion.bench_function("magic::from_bytes", |bencher| {
            bencher.iter(|| -> Result<(), Box<dyn Error>> {
                // human-readable description, more than a static name
                cookie.set_flags(magic::cookie::Flags::ERROR)?;
                cookie.buffer(&bytes)?;

                // file type extensions
                cookie.set_flags(magic::cookie::Flags::ERROR | magic::cookie::Flags::EXTENSION)?;
                cookie.buffer(&bytes)?;

                // media type
                cookie.set_flags(magic::cookie::Flags::ERROR | magic::cookie::Flags::MIME_TYPE)?;
                cookie.buffer(&bytes)?;
                Ok(())
            });
        });
    }

    //
    // Comparison testing to the mime_guess crate
    //

    criterion.bench_function("mime_guess::from_extension", |bencher| {
        bencher.iter(|| mime_guess::get_mime_extensions_str(PNG_EXTENSION));
    });

    criterion.bench_function("mime_guess::from_media_type", |bencher| {
        bencher.iter(|| mime_guess::get_mime_extensions_str(PNG_MEDIA_TYPE));
    });

    Ok(())
}

criterion_group!(
    name = benches;
    config = Criterion::default();
    targets = benchmarks
);
criterion_main!(benches);
