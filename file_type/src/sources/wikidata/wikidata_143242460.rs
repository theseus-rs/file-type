use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_143242460: FileType = FileType {
    file_format: &FileFormat {
        id: 143_242_460,
        source_type: SourceType::Wikidata,
        name: "Slipcase",
        extensions: &["slpc"],
        media_types: &["application/vnd.excelano.slipcase+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
