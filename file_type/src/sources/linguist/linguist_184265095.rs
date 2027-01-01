use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_184265095: FileType = FileType {
    file_format: &FileFormat {
        id: 184_265_095,
        source_type: SourceType::Linguist,
        name: "LLVM TableGen",
        extensions: &["td"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
