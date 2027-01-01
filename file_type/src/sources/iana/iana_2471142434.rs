use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2471142434: FileType = FileType {
    file_format: &FileFormat {
        id: 2_471_142_434,
        source_type: SourceType::Iana,
        name: "vnd.dgl",
        extensions: &[],
        media_types: &["application/vnd.dgl"],
        signatures: &[],
        related_formats: &[],
    },
};
