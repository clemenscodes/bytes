mod capacity;
mod error;

use crate::domain::bytes::Bytes;
use crate::domain::bytes::byte::Byte;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::slice;
use std::vec;

pub use capacity::Capacity;
pub use error::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Blob {
    bytes: Vec<Byte>,
}

impl Layer for Blob {
    type Layer = DomainLayer;
}

impl ValueObject for Blob {}

impl Blob {
    pub fn zeroes(length: usize) -> Self {
        Self::from(vec![Byte::default(); length])
    }

    pub fn length(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty_blob(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn is_zero(&self) -> bool {
        self.bytes.iter().all(Byte::is_zero)
    }

    pub fn bytes(&self) -> &[Byte] {
        &self.bytes
    }

    pub fn maybe_byte(&self, index: usize) -> Option<Byte> {
        self.bytes.get(index).copied()
    }

    pub fn truncate_blob(&mut self, length: usize) {
        self.bytes.truncate(length);
    }

    pub fn try_read_blob(&self, offset: usize) -> Result<Self, BlobError> {
        let reality = self.length();
        let expectation = offset;
        let Some(tail) = self.bytes.get(offset..) else {
            return Err(BlobError::Length {
                reality,
                expectation,
            });
        };
        let bytes = tail.to_vec();
        Ok(Self { bytes })
    }

    pub fn try_read_chunk(&self, offset: usize, length: usize) -> Result<Self, BlobError> {
        let bytes = self.try_slice_bytes(offset, length)?.to_vec();
        Ok(Self { bytes })
    }

    pub fn try_read_bytes<const LENGTH: usize>(
        &self,
        offset: usize,
    ) -> Result<Bytes<LENGTH>, BlobError> {
        let chunk = self.try_slice_bytes(offset, LENGTH)?;
        let mut bytes = [Byte::default(); LENGTH];
        bytes.copy_from_slice(chunk);
        Ok(Bytes::from(bytes))
    }

    pub fn try_write_blob(
        &mut self,
        offset: usize,
        blob: impl Into<Self>,
    ) -> Result<(), BlobError> {
        let blob = blob.into();
        let expectation = blob.length();
        let Some(tail) = self.bytes.get_mut(offset..) else {
            let reality = 0;
            return Err(BlobError::Length {
                reality,
                expectation,
            });
        };
        let reality = tail.len();
        let Some(chunk) = tail.get_mut(..expectation) else {
            return Err(BlobError::Length {
                reality,
                expectation,
            });
        };
        chunk.copy_from_slice(blob.bytes());
        Ok(())
    }

    pub fn try_decode_text(&self) -> Result<String, BlobError> {
        for byte in &self.bytes {
            if !byte.is_letter() {
                let byte = *byte;
                return Err(BlobError::Letter { byte });
            }
        }
        let text = self
            .bytes
            .iter()
            .take_while(|byte| !byte.is_zero())
            .map(|byte| char::from(u8::from(*byte)))
            .collect();
        Ok(text)
    }

    fn try_slice_bytes(&self, offset: usize, length: usize) -> Result<&[Byte], BlobError> {
        let expectation = length;
        let Some(tail) = self.bytes.get(offset..) else {
            let reality = 0;
            return Err(BlobError::Length {
                reality,
                expectation,
            });
        };
        let reality = tail.len();
        tail.get(..length).ok_or(BlobError::Length {
            reality,
            expectation,
        })
    }
}

impl Extend<Byte> for Blob {
    fn extend<Bytes: IntoIterator<Item = Byte>>(&mut self, bytes: Bytes) {
        self.bytes.extend(bytes);
    }
}

impl FromIterator<Byte> for Blob {
    fn from_iter<Bytes: IntoIterator<Item = Byte>>(bytes: Bytes) -> Self {
        let bytes = bytes.into_iter().collect();
        Self { bytes }
    }
}

impl IntoIterator for Blob {
    type Item = Byte;
    type IntoIter = vec::IntoIter<Byte>;

    fn into_iter(self) -> Self::IntoIter {
        self.bytes.into_iter()
    }
}

impl<'bytes> IntoIterator for &'bytes Blob {
    type Item = &'bytes Byte;
    type IntoIter = slice::Iter<'bytes, Byte>;

    fn into_iter(self) -> Self::IntoIter {
        self.bytes.iter()
    }
}

impl From<Capacity> for Blob {
    fn from(capacity: Capacity) -> Self {
        let length = capacity.length();
        let bytes = Vec::with_capacity(length);
        Self { bytes }
    }
}

impl From<Vec<Byte>> for Blob {
    fn from(bytes: Vec<Byte>) -> Self {
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<[u8; LENGTH]> for Blob {
    fn from(bytes: [u8; LENGTH]) -> Self {
        let bytes = bytes.into_iter().map(Byte::from).collect();
        Self { bytes }
    }
}

impl From<Vec<u8>> for Blob {
    fn from(bytes: Vec<u8>) -> Self {
        let bytes = bytes.into_iter().map(Byte::from).collect();
        Self { bytes }
    }
}

impl From<&[u8]> for Blob {
    fn from(bytes: &[u8]) -> Self {
        let bytes = bytes.iter().copied().map(Byte::from).collect();
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<Bytes<LENGTH>> for Blob {
    fn from(bytes: Bytes<LENGTH>) -> Self {
        let bytes = bytes.bytes().to_vec();
        Self { bytes }
    }
}

impl From<&Blob> for Vec<u8> {
    fn from(blob: &Blob) -> Self {
        blob.bytes.iter().copied().map(u8::from).collect()
    }
}

impl From<Blob> for Vec<u8> {
    fn from(blob: Blob) -> Self {
        blob.bytes.into_iter().map(u8::from).collect()
    }
}

impl fmt::Display for Blob {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text: String = self.bytes.iter().map(Byte::to_string).collect();
        write!(formatter, "{text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::{Token, assert_tokens};

    #[test]
    fn a_blob_is_as_many_bytes_as_it_was_given() {
        let blob = Blob::from(vec![0x0A, 0x79, 0x00]);

        assert_eq!(blob.length(), 3);
        assert!(!blob.is_empty_blob());
    }

    #[test]
    fn a_blob_of_no_bytes_at_all_is_empty_and_is_no_bytes_long() {
        let blob = Blob::default();

        assert_eq!(blob.length(), 0);
        assert!(blob.is_empty_blob());
    }

    #[test]
    fn a_blob_of_nothing_but_zero_bytes_is_zero() {
        let blob = Blob::zeroes(12);

        assert!(blob.is_zero());
        assert_eq!(blob.length(), 12);
    }

    #[test]
    fn a_blob_of_no_bytes_at_all_is_zero_because_none_of_them_is_otherwise() {
        let blob = Blob::default();

        assert!(blob.is_zero());
    }

    #[test]
    fn one_byte_that_is_not_zero_is_enough_for_a_blob_not_to_be() {
        let mut blob = Blob::zeroes(12);
        blob.try_write_blob(10, [0x00, 0x01]).unwrap();

        assert!(!blob.is_zero());
    }

    #[test]
    fn a_blob_of_a_capacity_is_empty() {
        let capacity = Capacity::from(64);

        let blob = Blob::from(capacity);

        assert_eq!(blob.length(), 0);
        assert!(blob.is_empty_blob());
    }

    #[test]
    fn a_blob_lends_out_its_own_bytes() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(blob.bytes(), [Byte::from(0x0A), Byte::from(0x79)]);
    }

    #[test]
    fn a_blob_gives_the_byte_at_an_index() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(blob.maybe_byte(0), Some(Byte::from(0x0A)));
        assert_eq!(blob.maybe_byte(1), Some(Byte::from(0x79)));
    }

    #[test]
    fn a_blob_has_no_byte_after_its_end() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(blob.maybe_byte(2), None);
    }

    #[test]
    fn a_blob_cut_down_has_the_bytes_before_the_cut() {
        let mut blob = Blob::from(vec![0x0A, 0x79, 0xFF]);

        blob.truncate_blob(2);

        assert_eq!(blob, Blob::from(vec![0x0A, 0x79]));
    }

    #[test]
    fn a_blob_cut_down_to_more_than_it_has_loses_no_byte() {
        let mut blob = Blob::from(vec![0x0A, 0x79]);

        blob.truncate_blob(8);

        assert_eq!(blob, Blob::from(vec![0x0A, 0x79]));
    }

    #[test]
    fn a_blob_taken_from_an_offset_is_the_bytes_from_there_to_the_end() {
        let blob = Blob::from(vec![0x0A, 0x79, 0xFF]);

        assert_eq!(blob.try_read_blob(1).unwrap(), Blob::from(vec![0x79, 0xFF]));
    }

    #[test]
    fn a_blob_taken_from_its_own_end_is_a_blob_of_no_bytes() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(blob.try_read_blob(2).unwrap(), Blob::default());
    }

    #[test]
    fn a_blob_taken_from_past_its_end_is_an_error() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(
            blob.try_read_blob(3).unwrap_err(),
            BlobError::Length {
                reality: 2,
                expectation: 3
            }
        );
    }

    #[test]
    fn a_chunk_is_the_bytes_at_an_offset_and_of_a_length() {
        let blob = Blob::from(vec![0x0A, 0x79, 0xFF, 0x00]);

        assert_eq!(
            blob.try_read_chunk(1, 2).unwrap(),
            Blob::from(vec![0x79, 0xFF])
        );
    }

    #[test]
    fn a_chunk_that_reaches_past_the_end_is_an_error() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(
            blob.try_read_chunk(1, 2).unwrap_err(),
            BlobError::Length {
                reality: 1,
                expectation: 2
            }
        );
    }

    #[test]
    fn a_chunk_of_no_bytes_is_a_chunk() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(blob.try_read_chunk(1, 0).unwrap(), Blob::default());
    }

    #[test]
    fn bytes_are_read_out_of_a_blob_at_an_offset() {
        let blob = Blob::from(vec![0x0A, 0x79, 0xFF, 0x00]);

        let bytes = blob.try_read_bytes::<2>(1).unwrap();

        assert_eq!(bytes, Bytes::<2>::from([0x79, 0xFF]));
    }

    #[test]
    fn bytes_read_past_the_end_of_a_blob_are_an_error_with_what_was_left() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let bytes = blob.try_read_bytes::<2>(1);

        assert_eq!(
            bytes.unwrap_err(),
            BlobError::Length {
                reality: 1,
                expectation: 2,
            }
        );
    }

    #[test]
    fn bytes_read_from_an_offset_after_a_blob_are_an_error_with_nothing_left() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let bytes = blob.try_read_bytes::<2>(3);

        assert_eq!(
            bytes.unwrap_err(),
            BlobError::Length {
                reality: 0,
                expectation: 2,
            }
        );
    }

    #[test]
    fn a_write_puts_its_bytes_where_the_offset_names() {
        let mut blob = Blob::zeroes(4);

        blob.try_write_blob(1, [0x0A, 0x79]).unwrap();

        assert_eq!(blob, Blob::from(vec![0x00, 0x0A, 0x79, 0x00]));
    }

    #[test]
    fn a_write_that_does_not_fit_is_an_error_and_writes_nothing() {
        let mut blob = Blob::zeroes(2);

        let result = blob.try_write_blob(1, [0x0A, 0x79]);

        assert_eq!(
            result.unwrap_err(),
            BlobError::Length {
                reality: 1,
                expectation: 2,
            }
        );
        assert!(blob.is_zero());
    }

    #[test]
    fn a_write_after_the_end_of_a_blob_is_an_error_with_nothing_left() {
        let mut blob = Blob::zeroes(2);

        let result = blob.try_write_blob(3, [0x0A, 0x79]);

        assert_eq!(
            result.unwrap_err(),
            BlobError::Length {
                reality: 0,
                expectation: 2,
            }
        );
    }

    #[test]
    fn a_write_of_no_bytes_at_all_changes_nothing() {
        let mut blob = Blob::zeroes(2);

        blob.try_write_blob(2, []).unwrap();

        assert_eq!(blob, Blob::zeroes(2));
    }

    #[test]
    fn a_write_of_no_bytes_at_all_after_the_end_is_an_error_all_the_same() {
        let mut blob = Blob::zeroes(2);

        let result = blob.try_write_blob(3, []);

        assert_eq!(
            result.unwrap_err(),
            BlobError::Length {
                reality: 0,
                expectation: 0,
            }
        );
    }

    #[test]
    fn a_blob_of_letters_is_read_as_the_text_it_writes() {
        let blob = Blob::from(vec![0x50, 0x53, 0x46, 0x00]);

        assert_eq!(blob.try_decode_text().unwrap(), "PSF");
    }

    #[test]
    fn a_blob_of_no_bytes_at_all_is_a_text_of_no_letters() {
        let blob = Blob::default();

        assert_eq!(blob.try_decode_text().unwrap(), "");
    }

    #[test]
    fn a_byte_that_is_no_letter_makes_an_error_of_all_of_the_text_of_a_blob() {
        let blob = Blob::from(vec![0x50, 0xFF]);

        assert_eq!(
            blob.try_decode_text().unwrap_err(),
            BlobError::Letter {
                byte: Byte::from(0xFF),
            }
        );
    }

    #[test]
    fn a_blob_gathers_the_bytes_it_is_given_and_hands_them_back_one_by_one() {
        let blob: Blob = [0x0A, 0x79].into_iter().map(Byte::from).collect();

        let bytes: Vec<Byte> = blob.clone().into_iter().collect();

        assert_eq!(bytes, vec![Byte::from(0x0A), Byte::from(0x79)]);
        assert_eq!(blob.length(), 2);
    }

    #[test]
    fn a_blob_comes_from_the_bytes_it_is_handed_as_a_list() {
        let blob = Blob::from(vec![Byte::from(0x0A), Byte::from(0x79)]);

        assert_eq!(blob, Blob::from(vec![0x0A, 0x79]));
    }

    #[test]
    fn a_blob_lends_out_its_bytes_one_by_one() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let mut bytes = Vec::new();
        for byte in &blob {
            bytes.push(*byte);
        }

        assert_eq!(bytes, vec![Byte::from(0x0A), Byte::from(0x79)]);
    }

    #[test]
    fn a_blob_takes_on_further_bytes() {
        let mut blob = Blob::from(vec![0x0A]);

        blob.extend([Byte::from(0x79)]);

        assert_eq!(blob, Blob::from(vec![0x0A, 0x79]));
    }

    #[test]
    fn a_blob_crosses_into_the_bare_bytes_rust_writes_and_back() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let array = Vec::<u8>::from(&blob);

        assert_eq!(array, vec![0x0A, 0x79]);
        assert_eq!(Blob::from(array), blob);
    }

    #[test]
    fn a_blob_gives_up_its_bare_bytes_when_all_of_it_is_handed_on() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(Vec::<u8>::from(blob), vec![0x0A, 0x79]);
    }

    #[test]
    fn a_blob_comes_from_borrowed_bare_bytes() {
        let array = [0x0A, 0x79];

        let blob = Blob::from(array.as_slice());

        assert_eq!(blob, Blob::from(vec![0x0A, 0x79]));
    }

    #[test]
    fn bytes_of_a_settled_count_become_a_blob() {
        let bytes = Bytes::<2>::from([0x0A, 0x79]);

        assert_eq!(Blob::from(bytes), Blob::from(vec![0x0A, 0x79]));
    }

    #[test]
    fn a_blob_is_shown_as_the_hexadecimal_writing_of_every_byte() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(blob.to_string(), "0A79");
    }

    #[test]
    fn a_chunk_that_counts_past_the_highest_offset_is_an_error() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        assert_eq!(
            blob.try_read_chunk(usize::MAX, 1).unwrap_err(),
            BlobError::Length {
                reality: 0,
                expectation: 1
            }
        );
    }

    #[test]
    fn a_blob_moves_as_its_own_bytes() {
        let blob = Blob::from(vec![0x0A]);

        assert_tokens(
            &blob,
            &[Token::Seq { len: Some(1) }, Token::U8(0x0A), Token::SeqEnd],
        );
    }
}
