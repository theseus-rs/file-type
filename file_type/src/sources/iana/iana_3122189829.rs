use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3122189829: FileType = FileType {
    file_format: &FileFormat {
        id: 3_122_189_829,
        source_type: SourceType::Iana,
        name: "vnd.mcap",
        extensions: &[],
        media_types: &["application/vnd.mcap"],
        signatures: &[],
        related_formats: &[],
    },
};
