use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_692078345: FileType = FileType {
    file_format: &FileFormat {
        id: 692_078_345,
        source_type: SourceType::Iana,
        name: "private-token-generic-batch-response",
        extensions: &[],
        media_types: &["application/private-token-generic-batch-response"],
        signatures: &[],
        related_formats: &[],
    },
};
