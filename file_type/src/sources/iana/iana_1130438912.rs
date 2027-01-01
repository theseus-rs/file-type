use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1130438912: FileType = FileType {
    file_format: &FileFormat {
        id: 1_130_438_912,
        source_type: SourceType::Iana,
        name: "vnd.emilia.authorization-evidence-challenge+json",
        extensions: &[],
        media_types: &["application/vnd.emilia.authorization-evidence-challenge+json"],
        signatures: &[],
        related_formats: &[],
    },
};
