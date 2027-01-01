use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_117104232: FileType = FileType {
    file_format: &FileFormat {
        id: 117_104_232,
        source_type: SourceType::Wikidata,
        name: "Microsoft Picture It!",
        extensions: &["mix"],
        media_types: &["image/vnd.mix"],
        signatures: &[],
        related_formats: &[],
    },
};
