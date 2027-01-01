use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_796891177: FileType = FileType {
    file_format: &FileFormat {
        id: 796_891_177,
        source_type: SourceType::Linguist,
        name: "SIP",
        extensions: &["sip"],
        media_types: &["text/x-c++src"],
        signatures: &[],
        related_formats: &[],
    },
};
