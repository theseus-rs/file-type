use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_119522752: FileType = FileType {
    file_format: &FileFormat {
        id: 119_522_752,
        source_type: SourceType::Wikidata,
        name: "High Efficiency Image Coding",
        extensions: &["heic"],
        media_types: &["image/heic"],
        signatures: &[],
        related_formats: &[],
    },
};
