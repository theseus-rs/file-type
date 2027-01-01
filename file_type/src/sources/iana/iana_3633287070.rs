use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3633287070: FileType = FileType {
    file_format: &FileFormat {
        id: 3_633_287_070,
        source_type: SourceType::Iana,
        name: "vnd.geovirtuallis.geov+zip",
        extensions: &[],
        media_types: &["application/vnd.geovirtuallis.geov+zip"],
        signatures: &[],
        related_formats: &[],
    },
};
