use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3386200517: FileType = FileType {
    file_format: &FileFormat {
        id: 3_386_200_517,
        source_type: SourceType::Iana,
        name: "vnd.wiredwebservices.wws",
        extensions: &[],
        media_types: &["application/vnd.wiredwebservices.wws"],
        signatures: &[],
        related_formats: &[],
    },
};
