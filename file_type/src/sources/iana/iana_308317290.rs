use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_308317290: FileType = FileType {
    file_format: &FileFormat {
        id: 308_317_290,
        source_type: SourceType::Iana,
        name: "vnd.excelano.slipcase+zip",
        extensions: &[],
        media_types: &["application/vnd.excelano.slipcase+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
