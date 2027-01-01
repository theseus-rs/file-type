use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2626304518: FileType = FileType {
    file_format: &FileFormat {
        id: 2_626_304_518,
        source_type: SourceType::Iana,
        name: "prs.mtsv",
        extensions: &[],
        media_types: &["text/prs.mtsv"],
        signatures: &[],
        related_formats: &[],
    },
};
