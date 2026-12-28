use crate::domain::bytes::Bytes;
use crate::domain::bytes::BytesError;
use crate::domain::bytes::blob::Blob;
use crate::domain::integer::Integer;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pointer<const LENGTH: usize = 8> {
    address: Integer<LENGTH>,
}

impl<const LENGTH: usize> Layer for Pointer<LENGTH> {
    type Layer = DomainLayer;
}

impl<const LENGTH: usize> ValueObject for Pointer<LENGTH> {}

impl<const LENGTH: usize> Pointer<LENGTH> {
    pub const LENGTH: usize = LENGTH;

    pub fn address(&self) -> Integer<LENGTH> {
        self.address
    }

    pub fn bytes(&self) -> Bytes<LENGTH> {
        self.address.bytes()
    }

    pub fn is_zero(&self) -> bool {
        self.address.is_zero()
    }
}

impl From<[u8; 4]> for Pointer<4> {
    fn from(bytes: [u8; 4]) -> Self {
        let address = Integer::from(bytes);
        Self { address }
    }
}

impl From<[u8; 8]> for Pointer<8> {
    fn from(bytes: [u8; 8]) -> Self {
        let address = Integer::from(bytes);
        Self { address }
    }
}

impl From<Bytes<4>> for Pointer<4> {
    fn from(bytes: Bytes<4>) -> Self {
        let address = Integer::from(bytes);
        Self { address }
    }
}

impl From<Bytes<8>> for Pointer<8> {
    fn from(bytes: Bytes<8>) -> Self {
        let address = Integer::from(bytes);
        Self { address }
    }
}

impl From<Integer<4>> for Pointer<4> {
    fn from(address: Integer<4>) -> Self {
        Self { address }
    }
}

impl From<Integer<8>> for Pointer<8> {
    fn from(address: Integer<8>) -> Self {
        Self { address }
    }
}

impl From<Pointer<4>> for usize {
    fn from(pointer: Pointer<4>) -> Self {
        Self::from(pointer.address)
    }
}

impl From<Pointer<8>> for usize {
    fn from(pointer: Pointer<8>) -> Self {
        Self::from(pointer.address)
    }
}

impl Default for Pointer<4> {
    fn default() -> Self {
        let address = Integer::default();
        Self { address }
    }
}

impl Default for Pointer<8> {
    fn default() -> Self {
        let address = Integer::default();
        Self { address }
    }
}

impl TryFrom<&Blob> for Pointer<4> {
    type Error = BytesError;

    fn try_from(blob: &Blob) -> Result<Self, Self::Error> {
        let address = Integer::try_from(blob)?;
        Ok(Self { address })
    }
}

impl TryFrom<&Blob> for Pointer<8> {
    type Error = BytesError;

    fn try_from(blob: &Blob) -> Result<Self, Self::Error> {
        let address = Integer::try_from(blob)?;
        Ok(Self { address })
    }
}

impl<const LENGTH: usize> fmt::Display for Pointer<LENGTH> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let address = self.address;
        write!(formatter, "{address}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pointer_of_four_bytes_names_the_address_those_four_bytes_fold_into() {
        let pointer = Pointer::<4>::from([0x00, 0x01, 0x0A, 0x79]);

        assert_eq!(usize::from(pointer), 68217);
        assert_eq!(Pointer::<4>::LENGTH, 4);
    }

    #[test]
    fn a_pointer_of_eight_bytes_names_the_address_those_eight_bytes_fold_into() {
        let pointer = Pointer::<8>::from([0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x0A, 0x79]);

        assert_eq!(usize::from(pointer), 68217);
        assert_eq!(Pointer::<8>::LENGTH, 8);
    }

    #[test]
    fn a_pointer_is_eight_bytes_where_nobody_states_otherwise() {
        let pointer: Pointer = Pointer::from([0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(Pointer::<8>::LENGTH, 8);
        assert_eq!(usize::from(pointer), 2681);
    }

    #[test]
    fn a_pointer_at_the_lowest_address_there_is_points_at_nothing() {
        assert!(Pointer::<4>::default().is_zero());
        assert!(Pointer::<8>::default().is_zero());
    }

    #[test]
    fn a_pointer_anywhere_but_the_lowest_address_is_not_zero() {
        let pointer = Pointer::<4>::from([0x00, 0x00, 0x00, 0x01]);

        assert!(!pointer.is_zero());
    }

    #[test]
    fn a_pointer_of_four_bytes_yields_the_bytes_a_format_states() {
        let bytes = Bytes::<4>::from([0x00, 0x01, 0x0A, 0x79]);

        let pointer = Pointer::from(bytes);

        assert_eq!(pointer.bytes(), bytes);
        assert_eq!(pointer.address(), Integer::from(bytes));
    }

    #[test]
    fn a_pointer_of_eight_bytes_yields_the_bytes_a_format_states() {
        let bytes = Bytes::<8>::from([0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x0A, 0x79]);

        let pointer = Pointer::from(bytes);

        assert_eq!(pointer.bytes(), bytes);
        assert_eq!(pointer.address(), Integer::from(bytes));
    }

    #[test]
    fn a_pointer_of_four_bytes_is_the_address_a_format_states() {
        let address = Integer::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        let pointer = Pointer::from(address);

        assert_eq!(pointer.address(), address);
    }

    #[test]
    fn a_pointer_of_eight_bytes_is_the_address_a_format_states() {
        let address = Integer::<8>::from([0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0x79]);

        let pointer = Pointer::from(address);

        assert_eq!(pointer.address(), address);
    }

    #[test]
    fn a_pointer_of_four_bytes_is_read_out_of_a_blob_of_exactly_its_length() {
        let blob = Blob::from(vec![0x00, 0x00, 0x0A, 0x79]);

        let pointer = Pointer::<4>::try_from(&blob).unwrap();

        assert_eq!(usize::from(pointer), 2681);
    }

    #[test]
    fn a_pointer_of_eight_bytes_is_read_out_of_a_blob_of_exactly_its_length() {
        let blob = Blob::from(vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0x79]);

        let pointer = Pointer::<8>::try_from(&blob).unwrap();

        assert_eq!(usize::from(pointer), 2681);
    }

    #[test]
    fn a_blob_that_is_not_the_length_of_a_pointer_of_four_bytes_is_an_error() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let pointer = Pointer::<4>::try_from(&blob);

        assert_eq!(
            pointer.unwrap_err(),
            BytesError::Length {
                reality: 2,
                expectation: 4
            }
        );
    }

    #[test]
    fn a_blob_that_is_not_the_length_of_a_pointer_of_eight_bytes_is_an_error() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let pointer = Pointer::<8>::try_from(&blob);

        assert_eq!(
            pointer.unwrap_err(),
            BytesError::Length {
                reality: 2,
                expectation: 8
            }
        );
    }

    #[test]
    fn a_pointer_is_shown_as_the_address_it_names() {
        let pointer = Pointer::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(pointer.to_string(), "0x00000A79");
    }
}
