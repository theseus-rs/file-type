use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141388607: FileType = FileType {
    file_format: &FileFormat {
        id: 141_388_607,
        source_type: SourceType::Wikidata,
        name: "NormalMapper File",
        extensions: &["nmf"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
