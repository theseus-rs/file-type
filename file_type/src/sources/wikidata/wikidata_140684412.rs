use crate::FileType;
use crate::format::{FileFormat, SourceType};

pub(crate) const WIKIDATA_140684412: FileType = FileType {
    file_format: &FileFormat {
        id: 140_684_412,
        source_type: SourceType::Wikidata,
        name: "ChemStation Gas Chromatography/Mass Spectrum (GC/MS) Data File 2",
        extensions: &["ms"],
        media_types: &[],
        signatures: &[],
        related_formats: &[],
    },
};
