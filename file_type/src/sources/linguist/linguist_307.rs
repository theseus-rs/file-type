use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_307: FileType = FileType {
    file_format: &FileFormat {
        id: 307,
        source_type: SourceType::Linguist,
        name: "R",
        extensions: &["r", "rd", "rhistory", "rsx"],
        media_types: &["text/x-rsrc"],
        signatures: &[],
        related_formats: &[],
    },
};
