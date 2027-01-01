use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141410173: FileType = FileType {
    file_format: &FileFormat {
        id: 141_410_173,
        source_type: SourceType::Wikidata,
        name: "Web Application Manifest",
        extensions: &["webmanifest"],
        media_types: &["application/manifest+json"],
        signatures: &[],
        related_formats: &[],
    },
};
