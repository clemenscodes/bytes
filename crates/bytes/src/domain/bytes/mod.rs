pub mod blob;
pub mod byte;
mod error;

use crate::domain::bytes::blob::Blob;
use crate::domain::bytes::byte::Byte;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::array;
use std::fmt;
use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, ShlAssign, Shr,
    ShrAssign,
};
use std::slice;

pub use error::BytesError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Bytes<const LENGTH: usize> {
    bytes: [Byte; LENGTH],
}

impl<const LENGTH: usize> Layer for Bytes<LENGTH> {
    type Layer = DomainLayer;
}

impl<const LENGTH: usize> ValueObject for Bytes<LENGTH> {}

impl<const LENGTH: usize> Bytes<LENGTH> {
    pub const LENGTH: usize = LENGTH;

    pub const fn new(bytes: [Byte; LENGTH]) -> Self {
        Self { bytes }
    }

    pub fn bytes(&self) -> &[Byte; LENGTH] {
        &self.bytes
    }

    pub fn is_zero(&self) -> bool {
        self.bytes.iter().all(Byte::is_zero)
    }

    pub fn highest_bit(&self) -> bool {
        self.bytes
            .first()
            .and_then(|byte| byte.maybe_bit(Byte::BITS - 1))
            .unwrap_or_default()
    }

    pub fn reverse_bytes(&self) -> Self {
        let bytes = array::from_fn(|index| self.bytes[LENGTH - 1 - index]);
        Self { bytes }
    }

    pub fn read_chunk<const OFFSET: usize, const BYTES: usize>(&self) -> Bytes<BYTES> {
        const { assert!(OFFSET + BYTES <= LENGTH) };
        let bytes = array::from_fn(|index| self.bytes[OFFSET + index]);
        Bytes { bytes }
    }

    pub fn write_chunk<const OFFSET: usize, const BYTES: usize>(&mut self, bytes: &Bytes<BYTES>) {
        const { assert!(OFFSET + BYTES <= LENGTH) };
        self.bytes[OFFSET..OFFSET + BYTES].copy_from_slice(bytes.bytes());
    }

    pub fn try_decode_text(&self) -> Result<String, BytesError> {
        for byte in &self.bytes {
            if !byte.is_letter() {
                let byte = *byte;
                return Err(BytesError::Letter { byte });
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
}

impl<const LENGTH: usize> BitAnd for Bytes<LENGTH> {
    type Output = Self;

    fn bitand(self, mask: Self) -> Self {
        let bytes = array::from_fn(|index| self.bytes[index] & mask.bytes[index]);
        Self { bytes }
    }
}

impl<const LENGTH: usize> BitOr for Bytes<LENGTH> {
    type Output = Self;

    fn bitor(self, mask: Self) -> Self {
        let bytes = array::from_fn(|index| self.bytes[index] | mask.bytes[index]);
        Self { bytes }
    }
}

impl<const LENGTH: usize> BitXor for Bytes<LENGTH> {
    type Output = Self;

    fn bitxor(self, mask: Self) -> Self {
        let bytes = array::from_fn(|index| self.bytes[index] ^ mask.bytes[index]);
        Self { bytes }
    }
}

impl<const LENGTH: usize> Not for Bytes<LENGTH> {
    type Output = Self;

    fn not(self) -> Self {
        let bytes = array::from_fn(|index| !self.bytes[index]);
        Self { bytes }
    }
}

impl<const LENGTH: usize> BitAndAssign for Bytes<LENGTH> {
    fn bitand_assign(&mut self, mask: Self) {
        *self = *self & mask;
    }
}

impl<const LENGTH: usize> BitOrAssign for Bytes<LENGTH> {
    fn bitor_assign(&mut self, mask: Self) {
        *self = *self | mask;
    }
}

impl<const LENGTH: usize> BitXorAssign for Bytes<LENGTH> {
    fn bitxor_assign(&mut self, mask: Self) {
        *self = *self ^ mask;
    }
}

impl<const LENGTH: usize> Shl<usize> for Bytes<LENGTH> {
    type Output = Self;

    fn shl(self, bits: usize) -> Self {
        let count = bits / Byte::BITS;
        let neighbour_shift = Byte::BITS - bits % Byte::BITS;
        let bits = bits % Byte::BITS;
        let bytes = array::from_fn(|index| {
            let offset = index.checked_add(count);
            let byte = offset
                .and_then(|offset| self.bytes.get(offset))
                .copied()
                .unwrap_or_default();
            let neighbour = offset
                .and_then(|offset| offset.checked_add(1))
                .and_then(|offset| self.bytes.get(offset))
                .copied()
                .unwrap_or_default();
            (byte << bits) | (neighbour >> neighbour_shift)
        });
        Self { bytes }
    }
}

impl<const LENGTH: usize> Shr<usize> for Bytes<LENGTH> {
    type Output = Self;

    fn shr(self, bits: usize) -> Self {
        let count = bits / Byte::BITS;
        let neighbour_shift = Byte::BITS - bits % Byte::BITS;
        let bits = bits % Byte::BITS;
        let bytes = array::from_fn(|index| {
            let offset = index.checked_sub(count);
            let byte = offset
                .and_then(|offset| self.bytes.get(offset))
                .copied()
                .unwrap_or_default();
            let neighbour = offset
                .and_then(|offset| offset.checked_sub(1))
                .and_then(|offset| self.bytes.get(offset))
                .copied()
                .unwrap_or_default();
            (byte >> bits) | (neighbour << neighbour_shift)
        });
        Self { bytes }
    }
}

impl<const LENGTH: usize> ShlAssign<usize> for Bytes<LENGTH> {
    fn shl_assign(&mut self, bits: usize) {
        *self = *self << bits;
    }
}

impl<const LENGTH: usize> ShrAssign<usize> for Bytes<LENGTH> {
    fn shr_assign(&mut self, bits: usize) {
        *self = *self >> bits;
    }
}

impl<const LENGTH: usize> IntoIterator for Bytes<LENGTH> {
    type Item = Byte;
    type IntoIter = array::IntoIter<Byte, LENGTH>;

    fn into_iter(self) -> Self::IntoIter {
        self.bytes.into_iter()
    }
}

impl<'bytes, const LENGTH: usize> IntoIterator for &'bytes Bytes<LENGTH> {
    type Item = &'bytes Byte;
    type IntoIter = slice::Iter<'bytes, Byte>;

    fn into_iter(self) -> Self::IntoIter {
        self.bytes.iter()
    }
}

impl<const LENGTH: usize> Default for Bytes<LENGTH> {
    fn default() -> Self {
        let bytes = [Byte::default(); LENGTH];
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<[Byte; LENGTH]> for Bytes<LENGTH> {
    fn from(bytes: [Byte; LENGTH]) -> Self {
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<[u8; LENGTH]> for Bytes<LENGTH> {
    fn from(bytes: [u8; LENGTH]) -> Self {
        let bytes = bytes.map(Byte::from);
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<Bytes<LENGTH>> for [u8; LENGTH] {
    fn from(bytes: Bytes<LENGTH>) -> Self {
        bytes.bytes.map(u8::from)
    }
}

impl<const LENGTH: usize> TryFrom<&Blob> for Bytes<LENGTH> {
    type Error = BytesError;

    fn try_from(blob: &Blob) -> Result<Self, Self::Error> {
        let reality = blob.length();
        let expectation = LENGTH;
        if reality != expectation {
            return Err(BytesError::Length {
                reality,
                expectation,
            });
        }
        let mut bytes = [Byte::default(); LENGTH];
        bytes.copy_from_slice(blob.bytes());
        Ok(Self { bytes })
    }
}

impl<const LENGTH: usize> fmt::Display for Bytes<LENGTH> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text: String = self.bytes.iter().map(Byte::to_string).collect();
        write!(formatter, "{text}")
    }
}

impl<const LENGTH: usize> Serialize for Bytes<LENGTH> {
    fn serialize<SerializerType>(
        &self,
        serializer: SerializerType,
    ) -> Result<SerializerType::Ok, SerializerType::Error>
    where
        SerializerType: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'letters, const LENGTH: usize> Deserialize<'letters> for Bytes<LENGTH> {
    fn deserialize<DeserializerType>(
        deserializer: DeserializerType,
    ) -> Result<Self, DeserializerType::Error>
    where
        DeserializerType: Deserializer<'letters>,
    {
        let text = String::deserialize(deserializer)?;
        let letters: Vec<char> = text.chars().collect();
        if letters.len() != LENGTH * 2 {
            let expectation = LENGTH * 2;
            return Err(de::Error::invalid_length(
                letters.len(),
                &expectation.to_string().as_str(),
            ));
        }
        let mut bytes = [Byte::default(); LENGTH];
        for (index, byte) in bytes.iter_mut().enumerate() {
            let byte_letters: String = letters[index * 2..index * 2 + 2].iter().collect();
            let Ok(value) = u8::from_str_radix(&byte_letters, 16) else {
                return Err(de::Error::invalid_value(
                    de::Unexpected::Str(&byte_letters),
                    &"two hexadecimal digits",
                ));
            };
            *byte = Byte::from(value);
        }
        Ok(Self { bytes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    #[test]
    fn bytes_are_as_many_bytes_as_the_length_states() {
        let bytes = Bytes::<4>::from([0x0A, 0x79, 0x00, 0xFF]);

        assert_eq!(Bytes::<4>::LENGTH, 4);
        assert_eq!(bytes.bytes().len(), 4);
    }

    #[test]
    fn bytes_of_nothing_but_zero_bytes_are_zero() {
        let bytes = Bytes::<4>::default();

        assert!(bytes.is_zero());
    }

    #[test]
    fn one_byte_that_is_not_zero_is_enough_for_bytes_not_to_be() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x00, 0x01]);

        assert!(!bytes.is_zero());
    }

    #[test]
    fn bytes_turned_around_read_from_the_other_end() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(
            bytes.reverse_bytes(),
            Bytes::<4>::from([0x79, 0x0A, 0x00, 0x00])
        );
    }

    #[test]
    fn a_chunk_of_bytes_is_the_bytes_at_that_offset_of_that_width() {
        let bytes = Bytes::<8>::from([0x1C, 0x35, 0xCF, 0xCB, 0x00, 0x00, 0x00, 0x05]);

        let chunk = bytes.read_chunk::<4, 4>();

        assert_eq!(chunk, Bytes::<4>::from([0x00, 0x00, 0x00, 0x05]));
    }

    #[test]
    fn a_chunk_of_the_full_width_at_the_beginning_is_the_bytes_themselves() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        let chunk = bytes.read_chunk::<0, 4>();

        assert_eq!(chunk, bytes);
    }

    #[test]
    fn a_chunk_of_no_width_at_the_end_is_bytes_of_nothing() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        let chunk = bytes.read_chunk::<4, 0>();

        assert_eq!(chunk, Bytes::<0>::default());
    }

    #[test]
    fn bytes_given_a_chunk_at_an_offset_answer_that_chunk_at_that_offset() {
        let mut bytes = Bytes::<8>::default();

        bytes.write_chunk::<4, 4>(&Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]));

        assert_eq!(
            bytes,
            Bytes::<8>::from([0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0x79])
        );
    }

    #[test]
    fn bytes_given_a_chunk_of_their_full_width_are_that_chunk() {
        let mut bytes = Bytes::<4>::default();

        bytes.write_chunk::<0, 4>(&Bytes::<4>::from([0x1C, 0x35, 0xCF, 0xCB]));

        assert_eq!(bytes, Bytes::<4>::from([0x1C, 0x35, 0xCF, 0xCB]));
    }

    #[test]
    fn bytes_given_a_chunk_of_no_width_are_the_bytes_they_were() {
        let mut bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        bytes.write_chunk::<4, 0>(&Bytes::<0>::default());

        assert_eq!(bytes, Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]));
    }

    #[test]
    fn a_chunk_read_back_out_of_the_bytes_it_was_given_to_is_that_chunk() {
        let chunk = Bytes::<4>::from([0x51, 0x52, 0x43, 0xB6]);
        let mut bytes = Bytes::<8>::default();

        bytes.write_chunk::<2, 4>(&chunk);

        assert_eq!(bytes.read_chunk::<2, 4>(), chunk);
    }

    #[test]
    fn bytes_turned_around_twice_are_the_bytes_they_were() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(bytes.reverse_bytes().reverse_bytes(), bytes);
    }

    #[test]
    fn one_byte_turned_around_is_the_byte_it_was() {
        let bytes = Bytes::<1>::from([Byte::from(0x0A)]);

        assert_eq!(bytes.reverse_bytes(), bytes);
    }

    #[test]
    fn bytes_are_shown_as_the_hexadecimal_writing_of_every_byte() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(bytes.to_string(), "00000A79");
    }

    #[test]
    fn two_bytes_meet_under_every_bit_operation_rust_has() {
        let bytes = Bytes::<2>::from([0b1100, 0b1100]);
        let mask = Bytes::<2>::from([0b1010, 0b1010]);

        assert_eq!(bytes & mask, Bytes::<2>::from([0b1000, 0b1000]));
        assert_eq!(bytes | mask, Bytes::<2>::from([0b1110, 0b1110]));
        assert_eq!(bytes ^ mask, Bytes::<2>::from([0b0110, 0b0110]));
        assert_eq!(!bytes, Bytes::<2>::from([0b11110011, 0b11110011]));
    }

    #[test]
    fn bytes_change_by_a_bit_operation_that_assigns() {
        let mut bytes = Bytes::<1>::from([0b1100]);

        bytes &= Bytes::<1>::from([0b1010]);
        assert_eq!(bytes, Bytes::<1>::from([0b1000]));

        bytes |= Bytes::<1>::from([0b0011]);
        assert_eq!(bytes, Bytes::<1>::from([0b1011]));

        bytes ^= Bytes::<1>::from([0b0001]);
        assert_eq!(bytes, Bytes::<1>::from([0b1010]));
    }

    #[test]
    fn bytes_moved_by_a_count_of_bytes_move_by_that_many() {
        let bytes = Bytes::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(bytes << 8, Bytes::<4>::from([0x00, 0x0A, 0x79, 0x00]));
        assert_eq!(bytes >> 8, Bytes::<4>::from([0x00, 0x00, 0x00, 0x0A]));
    }

    #[test]
    fn bytes_moved_by_fewer_bits_than_a_byte_receive_bits_from_their_neighbour() {
        let bytes = Bytes::<2>::from([0b00000001, 0b10000000]);

        assert_eq!(bytes << 1, Bytes::<2>::from([0b00000011, 0b00000000]));
        assert_eq!(bytes >> 1, Bytes::<2>::from([0b00000000, 0b11000000]));
    }

    #[test]
    fn bytes_whose_first_byte_leads_with_a_set_bit_state_so() {
        let bytes = Bytes::<2>::from([0x80, 0x00]);

        let set = bytes.highest_bit();

        assert!(set);
    }

    #[test]
    fn bytes_whose_first_byte_leads_with_a_zero_state_their_highest_bit_is_not_set() {
        let bytes = Bytes::<2>::from([0x7F, 0xFF]);

        let set = bytes.highest_bit();

        assert!(!set);
    }

    #[test]
    fn bytes_change_by_a_shift_that_assigns() {
        let mut bytes = Bytes::<2>::from([0x0A, 0x79]);

        bytes <<= 8;
        bytes >>= 4;

        assert_eq!(bytes, Bytes::<2>::from([0x07, 0x90]));
    }

    #[test]
    fn bytes_moved_by_more_bits_than_they_have_are_zero() {
        let bytes = Bytes::<2>::from([0xFF, 0xFF]);

        assert!((bytes << 16).is_zero());
        assert!((bytes >> 16).is_zero());
    }

    #[test]
    fn bytes_that_come_of_compile_time_are_the_bytes_of_those_values() {
        const BYTES: Bytes<2> = Bytes::new([Byte::new(0x0A), Byte::new(0x79)]);

        let bytes = Bytes::new([Byte::from(0x0A), Byte::from(0x79)]);

        assert_eq!(BYTES, Bytes::<2>::from([0x0A, 0x79]));
        assert_eq!(bytes, BYTES);
    }

    #[test]
    fn bytes_come_from_an_array_of_bytes() {
        let array = [Byte::from(0x0A), Byte::from(0x79)];

        let bytes = Bytes::from(array);

        assert_eq!(bytes, Bytes::<2>::from([0x0A, 0x79]));
    }

    #[test]
    fn bytes_move_as_the_hexadecimal_text_of_every_byte() {
        let bytes = Bytes::<2>::from([0x0A, 0x79]);

        assert_tokens(&bytes, &[Token::Str("0A79")]);
    }

    #[test]
    fn bytes_lend_out_their_own_bytes_one_by_one() {
        let chunk = Bytes::<2>::from([0x0A, 0x79]);

        let mut bytes = Vec::new();
        for byte in &chunk {
            bytes.push(*byte);
        }

        assert_eq!(bytes, vec![Byte::from(0x0A), Byte::from(0x79)]);
    }

    #[test]
    fn bytes_hand_over_their_own_bytes_one_by_one() {
        let chunk = Bytes::<2>::from([0x0A, 0x79]);

        let bytes: Vec<Byte> = chunk.into_iter().collect();

        assert_eq!(bytes, vec![Byte::from(0x0A), Byte::from(0x79)]);
    }

    #[test]
    fn bytes_cross_into_the_bare_array_rust_writes_and_back() {
        let bytes = Bytes::<3>::from([0x0A, 0x79, 0xFF]);

        let array = <[u8; 3]>::from(bytes);

        assert_eq!(array, [0x0A, 0x79, 0xFF]);
        assert_eq!(Bytes::<3>::from(array), bytes);
    }

    #[test]
    fn a_blob_of_exactly_that_many_bytes_becomes_those_bytes() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let bytes = Bytes::<2>::try_from(&blob).unwrap();

        assert_eq!(bytes, Bytes::<2>::from([0x0A, 0x79]));
    }

    #[test]
    fn a_blob_of_too_few_bytes_is_an_error_with_what_was_there_and_what_was_wanted() {
        let blob = Blob::from(vec![0x0A]);

        let bytes = Bytes::<4>::try_from(&blob);

        assert_eq!(
            bytes.unwrap_err(),
            BytesError::Length {
                reality: 1,
                expectation: 4,
            }
        );
    }

    #[test]
    fn a_blob_of_too_many_bytes_is_an_error_rather_than_cut_down_to_fit() {
        let blob = Blob::from(vec![0x0A, 0x79, 0xFF]);

        let bytes = Bytes::<2>::try_from(&blob);

        assert_eq!(
            bytes.unwrap_err(),
            BytesError::Length {
                reality: 3,
                expectation: 2,
            }
        );
    }

    #[test]
    fn bytes_of_letters_are_read_as_the_text_they_write() {
        let bytes = Bytes::<4>::from([0x50, 0x53, 0x46, 0x00]);

        assert_eq!(bytes.try_decode_text().unwrap(), "PSF");
    }

    #[test]
    fn bytes_of_letters_without_a_zero_letter_are_read_to_the_end() {
        let bytes = Bytes::<4>::from([0x50, 0x53, 0x46, 0x21]);

        assert_eq!(bytes.try_decode_text().unwrap(), "PSF!");
    }

    #[test]
    fn bytes_after_the_first_zero_letter_are_no_part_of_the_text() {
        let bytes = Bytes::<4>::from([0x50, 0x00, 0x53, 0x46]);

        assert_eq!(bytes.try_decode_text().unwrap(), "P");
    }

    #[test]
    fn bytes_that_open_with_a_zero_letter_are_a_text_of_no_letters() {
        let bytes = Bytes::<4>::default();

        assert_eq!(bytes.try_decode_text().unwrap(), "");
    }

    #[test]
    fn a_byte_that_is_no_letter_makes_an_error_of_all_of_the_text() {
        let bytes = Bytes::<4>::from([0x50, 0x53, 0x46, 0xFF]);

        assert_eq!(
            bytes.try_decode_text().unwrap_err(),
            BytesError::Letter {
                byte: Byte::from(0xFF),
            }
        );
    }

    #[test]
    fn a_text_of_the_wrong_count_of_letters_is_no_bytes() {
        assert_de_tokens_error::<Bytes<2>>(&[Token::Str("0A7")], "invalid length 3, expected 4");
    }

    #[test]
    fn a_text_that_is_no_hexadecimal_writing_is_no_bytes() {
        assert_de_tokens_error::<Bytes<2>>(
            &[Token::Str("ZZZZ")],
            "invalid value: string \"ZZ\", expected two hexadecimal digits",
        );
    }

    #[test]
    fn something_that_is_no_text_at_all_is_no_bytes() {
        assert_de_tokens_error::<Bytes<2>>(
            &[Token::U8(7)],
            "invalid type: integer `7`, expected a string",
        );
    }
}
