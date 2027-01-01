use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141613075: FileType = FileType {
    file_format: &FileFormat {
        id: 141_613_075,
        source_type: SourceType::Wikidata,
        name: "MED file format",
        extensions: &["med"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
