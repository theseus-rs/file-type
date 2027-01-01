use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_320159501: FileType = FileType {
    file_format: &FileFormat {
        id: 320_159_501,
        source_type: SourceType::Iana,
        name: "prs.archive-markdown-format",
        extensions: &[],
        media_types: &["application/prs.archive-markdown-format"],
        signatures: &[],
        related_formats: &[],
    },
};
