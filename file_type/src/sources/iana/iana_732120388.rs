use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_732120388: FileType = FileType {
    file_format: &FileFormat {
        id: 732_120_388,
        source_type: SourceType::Iana,
        name: "prs.zbook",
        extensions: &[],
        media_types: &["application/prs.zbook"],
        signatures: &[],
        related_formats: &[],
    },
};
