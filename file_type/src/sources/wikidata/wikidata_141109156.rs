use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141109156: FileType = FileType {
    file_format: &FileFormat {
        id: 141_109_156,
        source_type: SourceType::Wikidata,
        name: "Phoneme configuration",
        extensions: &["oto.ini"],
        media_types: &["application/ini", "text/plain"],
        signatures: &[],
        related_formats: &[],
    },
};
