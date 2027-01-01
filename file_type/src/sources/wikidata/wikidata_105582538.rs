use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_105582538: FileType = FileType {
    file_format: &FileFormat {
        id: 105_582_538,
        source_type: SourceType::Wikidata,
        name: "JavaScript modules",
        extensions: &["mjs"],
        media_types: &["text/html"],
        signatures: &[],
        related_formats: &[],
    },
};
