use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_330845793: FileType = FileType {
    file_format: &FileFormat {
        id: 330_845_793,
        source_type: SourceType::Linguist,
        name: "MetaPost",
        extensions: &["mp"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
