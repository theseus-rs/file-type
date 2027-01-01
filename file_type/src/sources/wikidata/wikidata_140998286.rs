use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140998286: FileType = FileType {
    file_format: &FileFormat {
        id: 140_998_286,
        source_type: SourceType::Wikidata,
        name: "Skrooge file",
        extensions: &["skg"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
