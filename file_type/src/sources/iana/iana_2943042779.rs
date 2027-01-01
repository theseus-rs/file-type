use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2943042779: FileType = FileType {
    file_format: &FileFormat {
        id: 2_943_042_779,
        source_type: SourceType::Iana,
        name: "vnd.klypix+zip",
        extensions: &[],
        media_types: &["application/vnd.klypix+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
