use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141458993: FileType = FileType {
    file_format: &FileFormat {
        id: 141_458_993,
        source_type: SourceType::Wikidata,
        name: "High Level Interface file format",
        extensions: &["hli"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
