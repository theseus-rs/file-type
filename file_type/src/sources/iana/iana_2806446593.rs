use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2806446593: FileType = FileType {
    file_format: &FileFormat {
        id: 2_806_446_593,
        source_type: SourceType::Iana,
        name: "vnd.fiduswriter.book+zip",
        extensions: &[],
        media_types: &["application/vnd.fiduswriter.book+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
