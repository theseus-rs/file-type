use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1725959104: FileType = FileType {
    file_format: &FileFormat {
        id: 1_725_959_104,
        source_type: SourceType::Iana,
        name: "vnd.BCG.TrustDeclaration",
        extensions: &[],
        media_types: &["application/vnd.BCG.TrustDeclaration"],
        signatures: &[],
        related_formats: &[],
    },
};
