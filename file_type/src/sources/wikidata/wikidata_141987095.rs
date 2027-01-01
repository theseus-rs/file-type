use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141987095: FileType = FileType {
    file_format: &FileFormat {
        id: 141_987_095,
        source_type: SourceType::Wikidata,
        name: "Image Based Light file format",
        extensions: &["ibl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
