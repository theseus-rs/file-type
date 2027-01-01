use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_175968944: FileType = FileType {
    file_format: &FileFormat {
        id: 175_968_944,
        source_type: SourceType::Iana,
        name: "vnd.agentmug.agent+json",
        extensions: &[],
        media_types: &["application/vnd.agentmug.agent+json"],
        signatures: &[],
        related_formats: &[],
    },
};
