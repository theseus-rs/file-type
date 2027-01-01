# Apache HTTPD 

This utility reads the [Apache MIME type data](https://github.com/apache/httpd/blob/trunk/docs/conf/mime.types) and
generates source in the `file_type` crate.

## Usage

To generate source code for the Apache HTTPD mime type data, run the following command:

```sh
cargo run --bin httpd
```

To use a local fixture or mirror, set `HTTPD_MIME_TYPES_URL` to the URL of a `mime.types` file.
Set `DRY_RUN=true` to preview the changes without writing files.
