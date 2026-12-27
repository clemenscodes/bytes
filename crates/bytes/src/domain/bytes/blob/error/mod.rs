use crate::domain::bytes::byte::Byte;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum BlobError {
    Length { reality: usize, expectation: usize },
    Letter { byte: Byte },
}

impl fmt::Display for BlobError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                reality,
                expectation,
            } => {
                write!(
                    formatter,
                    "[BLOB] {reality} bytes are not the {expectation} there should be."
                )
            }
            Self::Letter { byte } => {
                write!(
                    formatter,
                    "[BLOB] the byte {byte} is no letter, a letter is one byte of ASCII."
                )
            }
        }
    }
}

impl error::Error for BlobError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_that_fall_short_of_a_blob_are_shown_with_what_was_there_and_what_was_wanted() {
        let error = BlobError::Length {
            reality: 3,
            expectation: 4,
        };

        assert_eq!(
            error.to_string(),
            "[BLOB] 3 bytes are not the 4 there should be."
        );
    }

    #[test]
    fn a_byte_of_a_blob_that_is_no_letter_is_shown_as_the_byte_it_is() {
        let error = BlobError::Letter {
            byte: Byte::from(0xFF),
        };

        assert_eq!(
            error.to_string(),
            "[BLOB] the byte FF is no letter, a letter is one byte of ASCII."
        );
    }
}
