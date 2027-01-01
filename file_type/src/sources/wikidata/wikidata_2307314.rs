use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_2307314: FileType = FileType {
    file_format: &FileFormat {
        id: 2_307_314,
        source_type: SourceType::Wikidata,
        name: "Direct Access Archive",
        extensions: &["daa"],
        media_types: &["application/x-daa"],
        signatures: &[
            Signature {
                byte_sequences: &[ByteSequence {
                    position_type: PositionType::BOF,
                    offset: Some(0),
                    regex: Regex {
                        tokens: &[Token::Literal(&[0xDA])],
                    },
                }],
            },
            Signature {
                byte_sequences: &[ByteSequence {
                    position_type: PositionType::BOF,
                    offset: Some(0),
                    regex: Regex {
                        tokens: &[Token::Literal(&[0x44, 0x41, 0x41])],
                    },
                }],
            },
        ],
        related_formats: &[],
    },
};
