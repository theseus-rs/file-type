use crate::format::{ByteSequence, PositionType};

/// A file signature.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Signature {
    pub byte_sequences: &'static [ByteSequence],
}

impl Signature {
    /// Get the key for this signature.
    ///
    /// The key is the first 8 bytes on the first byte sequence that is an absolute position from
    /// the beginning of the file where the sequence is a literal.  If no such byte sequence exists,
    /// the key is 0.
    #[must_use]
    pub fn key(&self) -> u64 {
        for byte_sequence in self.byte_sequences {
            if byte_sequence.position_type == PositionType::BOF && byte_sequence.offset == Some(0) {
                let key = byte_sequence.regex.key();
                if key != 0 {
                    return key;
                }
            }
        }
        match self.byte_sequences.first() {
            Some(byte_sequence) => {
                if !matches!(byte_sequence.position_type, PositionType::BOF) {
                    return 0;
                }
                byte_sequence.regex.key()
            }
            None => 0,
        }
    }

    /// Check if this signature is a match for the given bytes
    #[must_use]
    pub fn is_match(&self, bytes: &[u8]) -> bool {
        // All byte sequences must match in order for the signature to match
        self.byte_sequences
            .iter()
            .all(|byte_sequence| byte_sequence.is_match(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Regex, Token};

    #[test]
    fn test_empty_signature_key() {
        assert_eq!(Signature::default().key(), 0);
    }

    #[test]
    fn test_end_of_file_offset() {
        let signature = Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::EOF,
                offset: Some(1),
                regex: Regex {
                    tokens: &[Token::Literal(b"END")],
                },
            }],
        };

        assert_eq!(signature.key(), 0);
        assert!(signature.is_match(b"dataEND\n"));
        assert!(!signature.is_match(b"dataEND"));
        assert!(!signature.is_match(b"dataEND\r\n"));
        assert!(!signature.is_match(b"ND\n"));
    }

    #[test]
    fn test_variable_position_starts_at_offset() {
        let signature = Signature {
            byte_sequences: &[ByteSequence {
                position_type: PositionType::Variable,
                offset: Some(2),
                regex: Regex {
                    tokens: &[Token::Literal(b"TAG")],
                },
            }],
        };

        assert_eq!(signature.key(), 0);
        assert!(signature.is_match(b"abTAG"));
        assert!(signature.is_match(b"abcdTAG"));
        assert!(!signature.is_match(b"aTAG"));
        assert!(!signature.is_match(b""));
    }
}
