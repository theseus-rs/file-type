use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_2830137262: FileType = FileType {
    file_format: &FileFormat {
        id: 2_830_137_262,
        source_type: SourceType::Iana,
        name: "vnd.3gpp.seal-store-forward-events-info+xml",
        extensions: &[],
        media_types: &["application/vnd.3gpp.seal-store-forward-events-info+xml"],
        signatures: &[],
        related_formats: &[],
    },
};
