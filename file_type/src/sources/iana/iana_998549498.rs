use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_998549498: FileType = FileType {
    file_format: &FileFormat {
        id: 998_549_498,
        source_type: SourceType::Iana,
        name: "vnd.opennbs.nbs",
        extensions: &[],
        media_types: &["audio/vnd.opennbs.nbs"],
        signatures: &[],
        related_formats: &[],
    },
};
