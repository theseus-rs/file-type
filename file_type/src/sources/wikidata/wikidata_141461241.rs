use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_141461241: FileType = FileType {
    file_format: &FileFormat {
        id: 141_461_241,
        source_type: SourceType::Wikidata,
        name: "Tekla-FabTrol Report file format",
        extensions: &["xsr"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
