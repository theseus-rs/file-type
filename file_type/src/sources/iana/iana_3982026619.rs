use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_3982026619: FileType = FileType {
    file_format: &FileFormat {
        id: 3_982_026_619,
        source_type: SourceType::Iana,
        name: "vnd.quantumsequrity.qnsqy",
        extensions: &[],
        media_types: &["application/vnd.quantumsequrity.qnsqy"],
        signatures: &[],
        related_formats: &[],
    },
};
