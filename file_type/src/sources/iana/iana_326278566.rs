use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_326278566: FileType = FileType {
    file_format: &FileFormat {
        id: 326_278_566,
        source_type: SourceType::Iana,
        name: "private-token-amortized-batch-response",
        extensions: &[],
        media_types: &["application/private-token-amortized-batch-response"],
        signatures: &[],
        related_formats: &[],
    },
};
