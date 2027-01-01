use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141061677: FileType = FileType {
    file_format: &FileFormat {
        id: 141_061_677,
        source_type: SourceType::Wikidata,
        name: "U3-HDXV",
        extensions: &["hdxv"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
