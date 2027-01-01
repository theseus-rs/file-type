use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_142142248: FileType = FileType {
    file_format: &FileFormat {
        id: 142_142_248,
        source_type: SourceType::Wikidata,
        name: "RealAudio plugin file",
        extensions: &["rpm"],
        media_types: &["audio/x-pn-realaudio-plugin"],
        signatures: &[],
        related_formats: &[],
    },
};
