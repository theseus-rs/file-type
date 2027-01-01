#[cfg(test)]
#[path = "../../tests/registry.rs"]
mod registry;

const BINARY: &str = env!("CARGO_BIN_EXE_linguist");
const URL_ENV: &str = "LINGUIST_LANGUAGES_URL";

#[test]
fn test_export() {
    registry::assert_export(
        "Rust: {language_id: 1, extensions: [.rs], codemirror_mime_type: text/x-rustsrc}\nText: {language_id: 2}\n",
    );
    registry::assert_rejected("Rust: null");
    registry::assert_rejected("{}");
}
