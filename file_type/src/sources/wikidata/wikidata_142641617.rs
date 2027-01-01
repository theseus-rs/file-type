use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_142641617: FileType = FileType {
    file_format: &FileFormat {
        id: 142_641_617,
        source_type: SourceType::Wikidata,
        name: "Score Perfect Song (v5-7)",
        extensions: &["son"],
        media_types: &[],
        signatures: &[Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::BOF,
                offset: Some(0),
                regex: Regex {
                    tokens: &[Token::Literal(&[
                        0xF0, 0xF0, 0xF0, 0x01, 0x00, 0x00, 0x00, 0x2A,
                    ])],
                },
            }],
        }],
        related_formats: &[],
    },
};
