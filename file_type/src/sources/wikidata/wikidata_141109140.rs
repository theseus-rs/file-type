use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141109140: FileType = FileType {
    file_format: &FileFormat {
        id: 141_109_140,
        source_type: SourceType::Wikidata,
        name: "Vocaloid Sequence",
        extensions: &["vsq", "vsqx"],
        media_types: &["application/octet-stream", "application/vnd.vocaloid.vsq"],
        signatures: &[],
        related_formats: &[],
    },
};
