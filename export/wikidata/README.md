# Wikidata

This utility reads the [Wikidata file formats](https://www.wikidata.org/wiki/Wikidata:WikiProject_Informatics/Structures/File_formats/List)
and generates source in the `file_type` crate.

## Usage

To generate source code for the wikidata file formats, run the following command:

```sh
cargo run --bin wikidata
```

To use a local fixture or mirror, set `WIKIDATA_SPARQL_URL` to the full query URL that returns Wikidata JSON results.
Set `DRY_RUN=true` to preview the changes without writing files.
