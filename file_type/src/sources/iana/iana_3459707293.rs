use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3459707293: FileType = FileType {
    file_format: &FileFormat {
        id: 3_459_707_293,
        source_type: SourceType::Iana,
        name: "vnd.prml+yaml",
        extensions: &[],
        media_types: &["application/vnd.prml+yaml"],
        signatures: &[],
        related_formats: &[],
    },
};
