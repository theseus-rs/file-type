use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_371571973: FileType = FileType {
    file_format: &FileFormat {
        id: 371_571_973,
        source_type: SourceType::Iana,
        name: "vnd.codynamicslab.latchdoc",
        extensions: &[],
        media_types: &["application/vnd.codynamicslab.latchdoc"],
        signatures: &[],
        related_formats: &[],
    },
};
