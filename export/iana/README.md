# IANA

This utility reads the [IANA](https://www.iana.org/assignments/media-types/media-types.xml) and
generates source in the `file_type` crate.

## Usage

To generate source code for the IANA mime type data, run the following command:

```sh
cargo run --bin iana
```

To use a local fixture or mirror, set `IANA_MEDIA_TYPES_URL` to the base URL containing the category CSV files.
Set `DRY_RUN=true` to preview the changes without writing files.
