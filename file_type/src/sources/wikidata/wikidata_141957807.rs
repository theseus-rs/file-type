use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_141957807: FileType = FileType {
    file_format: &FileFormat {
        id: 141_957_807,
        source_type: SourceType::Wikidata,
        name: "Amadeus Pro Document",
        extensions: &["amad"],
        media_types: &[],
        signatures: &[Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::BOF,
                offset: Some(0),
                regex: Regex {
                    tokens: &[Token::Literal(&[0x61, 0x6D, 0x61, 0x64])],
                },
            }],
        }],
        related_formats: &[],
    },
};
