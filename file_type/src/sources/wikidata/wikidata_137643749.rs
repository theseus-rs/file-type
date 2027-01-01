use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_137643749: FileType = FileType {
    file_format: &FileFormat {
        id: 137_643_749,
        source_type: SourceType::Wikidata,
        name: "AppleScript script bundle",
        extensions: &["scptd"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
