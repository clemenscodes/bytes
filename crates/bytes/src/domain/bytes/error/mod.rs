use crate::domain::bytes::byte::Byte;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum BytesError {
    Length { reality: usize, expectation: usize },
    Letter { byte: Byte },
}

impl fmt::Display for BytesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length {
                reality,
                expectation,
            } => {
                write!(
                    formatter,
                    "[BYTES] {reality} bytes are not the {expectation} there should be."
                )
            }
            Self::Letter { byte } => {
                write!(
                    formatter,
                    "[BYTES] the byte {byte} is no letter, a letter is one byte of ASCII."
                )
            }
        }
    }
}

impl error::Error for BytesError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_that_fall_short_are_shown_with_what_was_there_and_what_was_wanted() {
        let error = BytesError::Length {
            reality: 3,
            expectation: 4,
        };

        assert_eq!(
            error.to_string(),
            "[BYTES] 3 bytes are not the 4 there should be."
        );
    }

    #[test]
    fn a_byte_that_is_no_letter_is_shown_as_the_byte_it_is() {
        let error = BytesError::Letter {
            byte: Byte::from(0xFF),
        };

        assert_eq!(
            error.to_string(),
            "[BYTES] the byte FF is no letter, a letter is one byte of ASCII."
        );
    }
}
