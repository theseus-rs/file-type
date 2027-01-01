use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1009595216: FileType = FileType {
    file_format: &FileFormat {
        id: 1_009_595_216,
        source_type: SourceType::Iana,
        name: "vnd.fiduswriter.template+zip",
        extensions: &[],
        media_types: &["application/vnd.fiduswriter.template+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
