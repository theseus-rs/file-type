use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142226855: FileType = FileType {
    file_format: &FileFormat {
        id: 142_226_855,
        source_type: SourceType::Wikidata,
        name: "MiniCAD 3D Drawing",
        extensions: &["mcd"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
