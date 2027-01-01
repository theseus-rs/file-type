use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_4166991396: FileType = FileType {
    file_format: &FileFormat {
        id: 4_166_991_396,
        source_type: SourceType::Iana,
        name: "prs.rowih",
        extensions: &[],
        media_types: &["text/prs.rowih"],
        signatures: &[],
        related_formats: &[],
    },
};
