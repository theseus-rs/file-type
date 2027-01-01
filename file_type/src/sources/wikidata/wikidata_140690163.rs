use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140690163: FileType = FileType {
    file_format: &FileFormat {
        id: 140_690_163,
        source_type: SourceType::Wikidata,
        name: "Pixi file",
        extensions: &["pixi"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
