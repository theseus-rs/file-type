#[cfg(test)]
#[path = "../../tests/registry.rs"]
mod registry;

const BINARY: &str = env!("CARGO_BIN_EXE_wikidata");
const URL_ENV: &str = "WIKIDATA_SPARQL_URL";

#[test]
fn test_export() {
    registry::assert_export(
        r#"{"results":{"bindings":[
        {"idExtension":{"value":"http://www.wikidata.org/entity/Q42"},"extension":{"value":"example"},
         "mediaType":{"value":"application/example"},"fileSignature":{"value":"89 50 4E 47"}},
        {"idExtension":{"value":"http://www.wikidata.org/entity/Q42"},"fileSignature":{"value":"89 50 4E 47"}},
        {"idExtension":{"value":"http://www.wikidata.org/entity/Q17"},"extension":{"value":"another"}},
        {"idExtension":{"value":"http://www.wikidata.org/entity/Q99"},"fileSignature":{"value":"invalid"}}
    ]}}"#,
    );
    registry::assert_rejected("{}");
    registry::assert_rejected("invalid JSON");
}
