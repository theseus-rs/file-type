use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142183271: FileType = FileType {
    file_format: &FileFormat {
        id: 142_183_271,
        source_type: SourceType::Wikidata,
        name: "FutureSplash movie file",
        extensions: &["spl"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
