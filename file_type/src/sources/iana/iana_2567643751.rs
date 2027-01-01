use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2567643751: FileType = FileType {
    file_format: &FileFormat {
        id: 2_567_643_751,
        source_type: SourceType::Iana,
        name: "vnd.nomos+json",
        extensions: &[],
        media_types: &["application/vnd.nomos+json"],
        signatures: &[],
        related_formats: &[],
    },
};
