# Linguist 

This utility reads the [Linguist MIME type data](https://github.com/github-linguist/linguist/blob/main/lib/linguist/languages.yml) and
generates source in the `file_type` crate.

## Usage

To generate source code for the Linguist mime type data, run the following command:

```sh
cargo run --bin linguist
```

To use a local fixture or mirror, set `LINGUIST_LANGUAGES_URL` to the URL of a `languages.yml` file.
Set `DRY_RUN=true` to preview the changes without writing files.
