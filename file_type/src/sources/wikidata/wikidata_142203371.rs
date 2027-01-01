use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142203371: FileType = FileType {
    file_format: &FileFormat {
        id: 142_203_371,
        source_type: SourceType::Wikidata,
        name: "SPOTView GIS-GEOSPOT image format",
        extensions: &["bil", "blw", "clr", "flt", "hdr", "rep"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
