use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_105855101: FileType = FileType {
    file_format: &FileFormat {
        id: 105_855_101,
        source_type: SourceType::Wikidata,
        name: "Apple Keynote Presentation data",
        extensions: &["apxl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
