use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2559463126: FileType = FileType {
    file_format: &FileFormat {
        id: 2_559_463_126,
        source_type: SourceType::Iana,
        name: "prs.elupon-eua",
        extensions: &[],
        media_types: &["audio/prs.elupon-eua"],
        signatures: &[],
        related_formats: &[],
    },
};
