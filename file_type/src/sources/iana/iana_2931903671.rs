use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2931903671: FileType = FileType {
    file_format: &FileFormat {
        id: 2_931_903_671,
        source_type: SourceType::Iana,
        name: "vnd.codynamicslab.latch",
        extensions: &[],
        media_types: &["application/vnd.codynamicslab.latch"],
        signatures: &[],
        related_formats: &[],
    },
};
