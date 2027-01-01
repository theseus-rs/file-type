use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1392338328: FileType = FileType {
    file_format: &FileFormat {
        id: 1_392_338_328,
        source_type: SourceType::Iana,
        name: "private-token-amortized-batch-request",
        extensions: &[],
        media_types: &["application/private-token-amortized-batch-request"],
        signatures: &[],
        related_formats: &[],
    },
};
