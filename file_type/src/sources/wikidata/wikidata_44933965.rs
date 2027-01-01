use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_44933965: FileType = FileType {
    file_format: &FileFormat {
        id: 44_933_965,
        source_type: SourceType::Wikidata,
        name: "dBASE II file format",
        extensions: &["dbf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
