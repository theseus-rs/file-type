use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141388049: FileType = FileType {
    file_format: &FileFormat {
        id: 141_388_049,
        source_type: SourceType::Wikidata,
        name: "Ghoul Animation file",
        extensions: &["gla"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
