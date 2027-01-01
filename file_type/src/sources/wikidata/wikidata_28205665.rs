use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_28205665: FileType = FileType {
    file_format: &FileFormat {
        id: 28_205_665,
        source_type: SourceType::Wikidata,
        name: "AIPD",
        extensions: &["aipd"],
        media_types: &["application/octet-stream"],
        signatures: &[Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::BOF,
                offset: Some(0),
                regex: Regex {
                    tokens: &[Token::Literal(&[0x41, 0x49, 0x50, 0x44])],
                },
            }],
        }],
        related_formats: &[],
    },
};
