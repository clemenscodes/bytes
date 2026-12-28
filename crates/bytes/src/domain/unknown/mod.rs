use crate::domain::bytes::Bytes;
use crate::domain::bytes::BytesError;
use crate::domain::bytes::blob::Blob;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Unknown<const LENGTH: usize> {
    bytes: Bytes<LENGTH>,
}

impl<const LENGTH: usize> Layer for Unknown<LENGTH> {
    type Layer = DomainLayer;
}

impl<const LENGTH: usize> ValueObject for Unknown<LENGTH> {}

impl<const LENGTH: usize> Unknown<LENGTH> {
    pub const LENGTH: usize = LENGTH;

    pub fn bytes(&self) -> Bytes<LENGTH> {
        self.bytes
    }

    pub fn is_zero(&self) -> bool {
        self.bytes.is_zero()
    }
}

impl<const LENGTH: usize> From<[u8; LENGTH]> for Unknown<LENGTH> {
    fn from(bytes: [u8; LENGTH]) -> Self {
        let bytes = Bytes::from(bytes);
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<Bytes<LENGTH>> for Unknown<LENGTH> {
    fn from(bytes: Bytes<LENGTH>) -> Self {
        Self { bytes }
    }
}

impl<const LENGTH: usize> TryFrom<&Blob> for Unknown<LENGTH> {
    type Error = BytesError;

    fn try_from(blob: &Blob) -> Result<Self, Self::Error> {
        let bytes = Bytes::try_from(blob)?;
        Ok(Self { bytes })
    }
}

impl<const LENGTH: usize> fmt::Display for Unknown<LENGTH> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.bytes, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::{Token, assert_tokens};

    #[test]
    fn unknown_bytes_are_shown_as_the_hexadecimal_text_of_every_byte() {
        let unknown = Unknown::<4>::from([0x00, 0x01, 0x0A, 0xFF]);

        assert_eq!(unknown.bytes().to_string(), "00010AFF");
        assert_eq!(unknown.to_string(), "00010AFF");
    }

    #[test]
    fn unknown_bytes_move_as_the_hexadecimal_text_of_every_byte() {
        let unknown = Unknown::<4>::from([0x00, 0x01, 0x0A, 0xFF]);

        assert_tokens(&unknown, &[Token::Str("00010AFF")]);
    }

    #[test]
    fn unknown_bytes_are_as_many_as_the_length_states() {
        assert_eq!(Unknown::<4>::LENGTH, 4);
        assert_eq!(Unknown::<0>::LENGTH, 0);
    }

    #[test]
    fn unknown_bytes_of_nothing_but_zero_bytes_are_zero() {
        let unknown = Unknown::<4>::default();

        assert!(unknown.is_zero());
    }

    #[test]
    fn one_byte_that_is_not_zero_is_enough_for_unknown_bytes_not_to_be() {
        let unknown = Unknown::<4>::from([0x00, 0x00, 0x00, 0x01]);

        assert!(!unknown.is_zero());
    }

    #[test]
    fn unknown_bytes_yield_exactly_the_bytes_they_were_read_from() {
        let bytes = Bytes::<4>::from([0x00, 0x01, 0x0A, 0xFF]);

        let unknown = Unknown::from(bytes);

        assert_eq!(unknown.bytes(), bytes);
    }

    #[test]
    fn unknown_bytes_are_read_out_of_a_blob_of_exactly_their_length() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let unknown = Unknown::<2>::try_from(&blob).unwrap();

        assert_eq!(unknown, Unknown::<2>::from([0x0A, 0x79]));
    }

    #[test]
    fn a_blob_that_is_not_the_length_of_the_unknown_bytes_is_an_error() {
        let blob = Blob::from(vec![0x0A]);

        let unknown = Unknown::<2>::try_from(&blob);

        assert_eq!(
            unknown.unwrap_err(),
            BytesError::Length {
                reality: 1,
                expectation: 2,
            }
        );
    }
}
