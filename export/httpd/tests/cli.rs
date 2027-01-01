#[cfg(test)]
#[path = "../../tests/registry.rs"]
mod registry;

const BINARY: &str = env!("CARGO_BIN_EXE_httpd");
const URL_ENV: &str = "HTTPD_MIME_TYPES_URL";

#[test]
fn test_export() {
    registry::assert_export("# registry\n\nimage/png png\ntext/plain text\ntext/plain txt\n");
    registry::assert_rejected("text/plain\n");
}
