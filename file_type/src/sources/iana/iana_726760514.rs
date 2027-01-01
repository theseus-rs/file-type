use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const IANA_726760514: FileType = FileType {
    file_format: &FileFormat {
        id: 726_760_514,
        source_type: SourceType::Iana,
        name: "vnd.majikah.mjksmap",
        extensions: &[],
        media_types: &["application/vnd.majikah.mjksmap"],
        signatures: &[],
        related_formats: &[],
    },
};
