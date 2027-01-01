use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3181313510: FileType = FileType {
    file_format: &FileFormat {
        id: 3_181_313_510,
        source_type: SourceType::Iana,
        name: "vnd.colabox.fppd+json",
        extensions: &[],
        media_types: &["application/vnd.colabox.fppd+json"],
        signatures: &[],
        related_formats: &[],
    },
};
