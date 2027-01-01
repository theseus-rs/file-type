use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_1096262832: FileType = FileType {
    file_format: &FileFormat {
        id: 1_096_262_832,
        source_type: SourceType::Iana,
        name: "vnd.dvb.dash-playlist+xml",
        extensions: &[],
        media_types: &["application/vnd.dvb.dash-playlist+xml"],
        signatures: &[],
        related_formats: &[],
    },
};
