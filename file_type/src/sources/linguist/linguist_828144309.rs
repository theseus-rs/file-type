use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_828144309: FileType = FileType {
    file_format: &FileFormat {
        id: 828_144_309,
        source_type: SourceType::Linguist,
        name: "Quartus Simulation IP",
        extensions: &["sip"],
        media_types: &["text/x-tcl"],
        signatures: &[],
        related_formats: &[],
    },
};
