use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_768241581: FileType = FileType {
    file_format: &FileFormat {
        id: 768_241_581,
        source_type: SourceType::Iana,
        name: "rpki-aspa",
        extensions: &[],
        media_types: &["application/rpki-aspa"],
        signatures: &[],
        related_formats: &[],
    },
};
