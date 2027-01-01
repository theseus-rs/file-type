use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140644421: FileType = FileType {
    file_format: &FileFormat {
        id: 140_644_421,
        source_type: SourceType::Wikidata,
        name: "ROS Bag Format 2.0",
        extensions: &["bag"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
