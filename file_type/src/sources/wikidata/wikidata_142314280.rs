use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142314280: FileType = FileType {
    file_format: &FileFormat {
        id: 142_314_280,
        source_type: SourceType::Wikidata,
        name: "SOG",
        extensions: &["sog"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
