use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140676832: FileType = FileType {
    file_format: &FileFormat {
        id: 140_676_832,
        source_type: SourceType::Wikidata,
        name: "Visualization Toolkit 4.0 file",
        extensions: &["vtk"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
