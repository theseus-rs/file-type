use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_141465118: FileType = FileType {
    file_format: &FileFormat {
        id: 141_465_118,
        source_type: SourceType::Wikidata,
        name: "MacPublisher Document",
        extensions: &[],
        media_types: &[],
        signatures: &[Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::BOF,
                offset: Some(0),
                regex: Regex {
                    tokens: &[Token::Literal(&[
                        0x4D, 0x73, 0x50, 0x62, 0x4D, 0x73, 0x50, 0x62, 0x4D, 0x73,
                    ])],
                },
            }],
        }],
        related_formats: &[],
    },
};
