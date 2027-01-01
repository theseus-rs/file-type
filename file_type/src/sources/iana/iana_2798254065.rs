use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2798254065: FileType = FileType {
    file_format: &FileFormat {
        id: 2_798_254_065,
        source_type: SourceType::Iana,
        name: "vnd.penguin-pn.theuip",
        extensions: &[],
        media_types: &["application/vnd.penguin-pn.theuip"],
        signatures: &[],
        related_formats: &[],
    },
};
