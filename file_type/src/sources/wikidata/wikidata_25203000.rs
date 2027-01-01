use crate::FileType;
use crate::format::{ByteSequence, FileFormat, PositionType, Regex, Signature, SourceType, Token};

pub(crate) const WIKIDATA_25203000: FileType = FileType {
    file_format: &FileFormat {
        id: 25_203_000,
        source_type: SourceType::Wikidata,
        name: ".sch",
        extensions: &["sch", "scm", "ss"],
        media_types: &["application/x-scheme", "text/x-scheme"],
        signatures: &[Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::BOF,
                offset: Some(0),
                regex: Regex {
                    tokens: &[Token::Literal(&[
                        0x53, 0x63, 0x68, 0x65, 0x6D, 0x61, 0x74, 0x69, 0x63, 0x20, 0x46, 0x49,
                        0x4C, 0x45, 0x0D, 0x0A, 0x1A,
                    ])],
                },
            }],
        }],
        related_formats: &[],
    },
};
