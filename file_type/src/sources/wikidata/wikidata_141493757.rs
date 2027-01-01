use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_141493757: FileType = FileType {
    file_format: &FileFormat {
        id: 141_493_757,
        source_type: SourceType::Wikidata,
        name: "1-Step Backup",
        extensions: &["1-Step"],
        media_types: &[],
        signatures: &[Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::BOF,
                offset: Some(0),
                regex: Regex {
                    tokens: &[Token::Literal(&[0xCD, 0xAB, 0xCD, 0xAB])],
                },
            }],
        }],
        related_formats: &[],
    },
};
