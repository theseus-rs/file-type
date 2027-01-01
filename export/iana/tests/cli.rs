#[cfg(test)]
#[path = "../../tests/registry.rs"]
mod registry;

const BINARY: &str = env!("CARGO_BIN_EXE_iana");
const URL_ENV: &str = "IANA_MEDIA_TYPES_URL";
const CSV: &str = "Name,Template\npng,image/png\nplain,text/plain\n";

#[test]
fn test_export() {
    registry::assert_export(CSV);
    registry::assert_rejected("Name,Template\nshort\n");
    registry::assert_rejected("Name\nmissing type\n");
}

#[test]
fn test_private_mirror_parameters() {
    for status in ["200 OK", "404 Not Found"] {
        let output = registry::serve("/files?key=private-query#private-fragment", move |path| {
            assert!(path.ends_with(".csv?key=private-query"));
            registry::response(status, CSV)
        });
        assert_eq!(output.status.success(), status == "200 OK");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("Downloading application"));
        assert!(stdout.contains("/files/application.csv"));
        for log in [stdout, String::from_utf8_lossy(&output.stderr)] {
            assert!(!log.contains("private-query"));
            assert!(!log.contains("private-fragment"));
        }
    }
}

#[test]
fn test_missing_category() {
    for (base, query) in [
        ("/files", ""),
        ("/files/", ""),
        ("/files/?version=2", "?version=2"),
        ("/files#mirror", ""),
        ("/files?version=2&ref=a%2Fb#mirror", "?version=2&ref=a%2Fb"),
    ] {
        let mut categories = ["application", "audio"].into_iter();
        let output = registry::serve(base, move |path| {
            let category = categories.next().unwrap();
            assert_eq!(path, format!("/files/{category}.csv{query}"));
            if category == "application" {
                registry::response("200 OK", CSV)
            } else {
                registry::response("404 Not Found", "404 Not Found")
            }
        });
        registry::assert_http_error(&output, "404");
    }
}
