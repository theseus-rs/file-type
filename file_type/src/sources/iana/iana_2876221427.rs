use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2876221427: FileType = FileType {
    file_format: &FileFormat {
        id: 2_876_221_427,
        source_type: SourceType::Iana,
        name: "vnd.majikah.mjksig",
        extensions: &[],
        media_types: &["application/vnd.majikah.mjksig"],
        signatures: &[],
        related_formats: &[],
    },
};
