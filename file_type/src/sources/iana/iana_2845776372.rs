use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2845776372: FileType = FileType {
    file_format: &FileFormat {
        id: 2_845_776_372,
        source_type: SourceType::Iana,
        name: "vnd.portableweb+zip",
        extensions: &[],
        media_types: &["application/vnd.portableweb+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
