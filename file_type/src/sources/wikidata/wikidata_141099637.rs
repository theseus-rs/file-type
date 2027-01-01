use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141099637: FileType = FileType {
    file_format: &FileFormat {
        id: 141_099_637,
        source_type: SourceType::Wikidata,
        name: "ADEX IMG",
        extensions: &["img", "rle"],
        media_types: &[
            "http://www.wikidata.org/.well-known/genid/bf72714df3e61208088e53b62528b589",
        ],
        signatures: &[],
        related_formats: &[],
    },
};
