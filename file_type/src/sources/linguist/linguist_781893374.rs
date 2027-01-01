use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const LINGUIST_781893374: FileType = FileType {
    file_format: &FileFormat {
        id: 781_893_374,
        source_type: SourceType::Linguist,
        name: "AviSynth",
        extensions: &["avs", "avsi"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
