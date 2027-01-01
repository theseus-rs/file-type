use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_891786902: FileType = FileType {
    file_format: &FileFormat {
        id: 891_786_902,
        source_type: SourceType::Iana,
        name: "private-token-generic-batch-request",
        extensions: &[],
        media_types: &["application/private-token-generic-batch-request"],
        signatures: &[],
        related_formats: &[],
    },
};
