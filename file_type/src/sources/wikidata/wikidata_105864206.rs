use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_105864206: FileType = FileType {
    file_format: &FileFormat {
        id: 105_864_206,
        source_type: SourceType::Wikidata,
        name: "PGP message",
        extensions: &["asc", "pgp", "sig"],
        media_types: &[
            "application/pgp-encrypted",
            "application/pgp-keys",
            "application/pgp-signature",
        ],
        signatures: &[],
        related_formats: &[],
    },
};
