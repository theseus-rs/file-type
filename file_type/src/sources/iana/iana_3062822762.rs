use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3062822762: FileType = FileType {
    file_format: &FileFormat {
        id: 3_062_822_762,
        source_type: SourceType::Iana,
        name: "vnd.imgformats.ssimf",
        extensions: &[],
        media_types: &["image/vnd.imgformats.ssimf"],
        signatures: &[],
        related_formats: &[],
    },
};
