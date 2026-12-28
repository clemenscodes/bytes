use crate::domain::bytes::Bytes;
use crate::domain::bytes::BytesError;
use crate::domain::bytes::blob::Blob;
use crate::domain::bytes::byte::Byte;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, ShlAssign, Shr,
    ShrAssign,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Serialize)]
#[serde(transparent)]
pub struct Integer<const LENGTH: usize> {
    bytes: Bytes<LENGTH>,
}

impl<const LENGTH: usize> Layer for Integer<LENGTH> {
    type Layer = DomainLayer;
}

impl<const LENGTH: usize> ValueObject for Integer<LENGTH> {}

impl<const LENGTH: usize> Integer<LENGTH> {
    pub const LENGTH: usize = LENGTH;

    pub const fn new(bytes: [Byte; LENGTH]) -> Self {
        Self {
            bytes: Bytes::new(bytes),
        }
    }

    pub fn bytes(&self) -> Bytes<LENGTH> {
        self.bytes
    }

    pub fn is_zero(&self) -> bool {
        self.bytes.is_zero()
    }
}

impl<const LENGTH: usize> BitAnd for Integer<LENGTH> {
    type Output = Self;

    fn bitand(self, mask: Self) -> Self {
        let bytes = self.bytes & mask.bytes;
        Self { bytes }
    }
}

impl<const LENGTH: usize> BitOr for Integer<LENGTH> {
    type Output = Self;

    fn bitor(self, mask: Self) -> Self {
        let bytes = self.bytes | mask.bytes;
        Self { bytes }
    }
}

impl<const LENGTH: usize> BitXor for Integer<LENGTH> {
    type Output = Self;

    fn bitxor(self, mask: Self) -> Self {
        let bytes = self.bytes ^ mask.bytes;
        Self { bytes }
    }
}

impl<const LENGTH: usize> Not for Integer<LENGTH> {
    type Output = Self;

    fn not(self) -> Self {
        let bytes = !self.bytes;
        Self { bytes }
    }
}

impl<const LENGTH: usize> BitAndAssign for Integer<LENGTH> {
    fn bitand_assign(&mut self, mask: Self) {
        self.bytes &= mask.bytes;
    }
}

impl<const LENGTH: usize> BitOrAssign for Integer<LENGTH> {
    fn bitor_assign(&mut self, mask: Self) {
        self.bytes |= mask.bytes;
    }
}

impl<const LENGTH: usize> BitXorAssign for Integer<LENGTH> {
    fn bitxor_assign(&mut self, mask: Self) {
        self.bytes ^= mask.bytes;
    }
}

impl<const LENGTH: usize> Shl<usize> for Integer<LENGTH> {
    type Output = Self;

    fn shl(self, bits: usize) -> Self {
        let bytes = self.bytes << bits;
        Self { bytes }
    }
}

impl<const LENGTH: usize> Shr<usize> for Integer<LENGTH> {
    type Output = Self;

    fn shr(self, bits: usize) -> Self {
        let bytes = self.bytes >> bits;
        Self { bytes }
    }
}

impl<const LENGTH: usize> ShlAssign<usize> for Integer<LENGTH> {
    fn shl_assign(&mut self, bits: usize) {
        self.bytes <<= bits;
    }
}

impl<const LENGTH: usize> ShrAssign<usize> for Integer<LENGTH> {
    fn shr_assign(&mut self, bits: usize) {
        self.bytes >>= bits;
    }
}

impl<const LENGTH: usize> Default for Integer<LENGTH> {
    fn default() -> Self {
        let bytes = Bytes::default();
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<[u8; LENGTH]> for Integer<LENGTH> {
    fn from(bytes: [u8; LENGTH]) -> Self {
        let bytes = Bytes::from(bytes);
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<Bytes<LENGTH>> for Integer<LENGTH> {
    fn from(bytes: Bytes<LENGTH>) -> Self {
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<Integer<LENGTH>> for Bytes<LENGTH> {
    fn from(integer: Integer<LENGTH>) -> Self {
        integer.bytes
    }
}

impl<const LENGTH: usize> TryFrom<&Blob> for Integer<LENGTH> {
    type Error = BytesError;

    fn try_from(blob: &Blob) -> Result<Self, Self::Error> {
        let bytes = Bytes::try_from(blob)?;
        Ok(Self { bytes })
    }
}

impl<'bytes, const LENGTH: usize> Deserialize<'bytes> for Integer<LENGTH> {
    fn deserialize<DeserializerType>(
        deserializer: DeserializerType,
    ) -> Result<Self, DeserializerType::Error>
    where
        DeserializerType: Deserializer<'bytes>,
    {
        let bytes = Bytes::<LENGTH>::deserialize(deserializer)?;
        Ok(Self { bytes })
    }
}

impl From<u8> for Integer<1> {
    fn from(value: u8) -> Self {
        let bytes = [value];
        Self::from(bytes)
    }
}

impl From<u16> for Integer<2> {
    fn from(value: u16) -> Self {
        let bytes = value.to_be_bytes();
        Self::from(bytes)
    }
}

impl From<i32> for Integer<4> {
    fn from(value: i32) -> Self {
        let bytes = value.to_be_bytes();
        Self::from(bytes)
    }
}

impl From<u32> for Integer<4> {
    fn from(value: u32) -> Self {
        let bytes = value.to_be_bytes();
        Self::from(bytes)
    }
}

impl From<u64> for Integer<8> {
    fn from(value: u64) -> Self {
        let bytes = value.to_be_bytes();
        Self::from(bytes)
    }
}

impl From<usize> for Integer<8> {
    fn from(value: usize) -> Self {
        let bytes = value.to_be_bytes();
        Self::from(bytes)
    }
}

impl From<Integer<1>> for u8 {
    fn from(integer: Integer<1>) -> Self {
        let [value] = <[u8; 1]>::from(integer.bytes);
        value
    }
}

impl From<Integer<2>> for u16 {
    fn from(integer: Integer<2>) -> Self {
        let bytes = <[u8; 2]>::from(integer.bytes);
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<3>> for u32 {
    fn from(integer: Integer<3>) -> Self {
        let bytes = <[u8; 3]>::from(integer.bytes);
        let mut value_bytes = [0; size_of::<Self>()];
        let offset = size_of::<Self>() - bytes.len();
        value_bytes[offset..].copy_from_slice(&bytes);
        Self::from_be_bytes(value_bytes)
    }
}

impl From<Integer<4>> for u32 {
    fn from(integer: Integer<4>) -> Self {
        let bytes = <[u8; 4]>::from(integer.bytes);
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<5>> for u64 {
    fn from(integer: Integer<5>) -> Self {
        let bytes = <[u8; 5]>::from(integer.bytes);
        let mut value_bytes = [0; size_of::<Self>()];
        let offset = size_of::<Self>() - bytes.len();
        value_bytes[offset..].copy_from_slice(&bytes);
        Self::from_be_bytes(value_bytes)
    }
}

impl From<Integer<6>> for u64 {
    fn from(integer: Integer<6>) -> Self {
        let bytes = <[u8; 6]>::from(integer.bytes);
        let mut value_bytes = [0; size_of::<Self>()];
        let offset = size_of::<Self>() - bytes.len();
        value_bytes[offset..].copy_from_slice(&bytes);
        Self::from_be_bytes(value_bytes)
    }
}

impl From<Integer<7>> for u64 {
    fn from(integer: Integer<7>) -> Self {
        let bytes = <[u8; 7]>::from(integer.bytes);
        let mut value_bytes = [0; size_of::<Self>()];
        let offset = size_of::<Self>() - bytes.len();
        value_bytes[offset..].copy_from_slice(&bytes);
        Self::from_be_bytes(value_bytes)
    }
}

impl From<Integer<8>> for u64 {
    fn from(integer: Integer<8>) -> Self {
        let bytes = <[u8; 8]>::from(integer.bytes);
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<1>> for usize {
    fn from(integer: Integer<1>) -> Self {
        let value = u8::from(integer);
        Self::from(value)
    }
}

impl From<Integer<2>> for usize {
    fn from(integer: Integer<2>) -> Self {
        let value = u16::from(integer);
        Self::from(value)
    }
}

impl From<Integer<3>> for usize {
    fn from(integer: Integer<3>) -> Self {
        let value = u32::from(integer);
        let value = u64::from(value);
        let bytes = value.to_be_bytes();
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<4>> for usize {
    fn from(integer: Integer<4>) -> Self {
        let value = u32::from(integer);
        let value = u64::from(value);
        let bytes = value.to_be_bytes();
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<5>> for usize {
    fn from(integer: Integer<5>) -> Self {
        let value = u64::from(integer);
        let bytes = value.to_be_bytes();
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<6>> for usize {
    fn from(integer: Integer<6>) -> Self {
        let value = u64::from(integer);
        let bytes = value.to_be_bytes();
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<7>> for usize {
    fn from(integer: Integer<7>) -> Self {
        let value = u64::from(integer);
        let bytes = value.to_be_bytes();
        Self::from_be_bytes(bytes)
    }
}

impl From<Integer<8>> for usize {
    fn from(integer: Integer<8>) -> Self {
        let value = u64::from(integer);
        let bytes = value.to_be_bytes();
        Self::from_be_bytes(bytes)
    }
}

impl<const LENGTH: usize> fmt::Display for Integer<LENGTH> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes = self.bytes;
        write!(formatter, "0x{bytes}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_test::{Token, assert_de_tokens_error, assert_tokens};

    #[test]
    fn an_integer_is_shown_as_the_hexadecimal_text_of_its_bytes() {
        let integer = Integer::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_eq!(integer.bytes().to_string(), "00000A79");
        assert_eq!(integer.to_string(), "0x00000A79");
    }

    #[test]
    fn an_integer_of_one_byte_is_shown_with_that_one_byte() {
        let integer = Integer::<1>::from([0x7F]);

        assert_eq!(integer.to_string(), "0x7F");
    }

    #[test]
    fn an_integer_longer_than_any_number_of_rust_is_shown_all_the_same() {
        let integer = Integer::<40>::from([0xAB; 40]);

        assert_eq!(integer.to_string(), format!("0x{}", "AB".repeat(40)));
        assert_eq!(Integer::<40>::LENGTH, 40);
    }

    #[test]
    fn an_integer_of_nothing_but_zero_bytes_is_zero() {
        let integer = Integer::<4>::default();

        assert!(integer.is_zero());
    }

    #[test]
    fn one_byte_that_is_not_zero_is_enough_for_an_integer_not_to_be() {
        let integer = Integer::<4>::from([0x00, 0x00, 0x00, 0x01]);

        assert!(!integer.is_zero());
    }

    #[test]
    fn an_integer_that_comes_of_compile_time_is_the_integer_of_those_bytes() {
        const INTEGER: Integer<2> = Integer::new([Byte::new(0x0A), Byte::new(0x79)]);

        let integer = Integer::new([Byte::from(0x0A), Byte::from(0x79)]);

        assert_eq!(INTEGER, Integer::<2>::from([0x0A, 0x79]));
        assert_eq!(integer, INTEGER);
    }

    #[test]
    fn six_bytes_fold_into_a_number_of_rust_although_it_has_no_such_width() {
        let integer = Integer::<6>::from([0x00, 0x00, 0x00, 0x01, 0x0A, 0x79]);

        assert_eq!(u64::from(integer), 68217);
        assert_eq!(usize::from(integer), 68217);
    }

    #[test]
    fn seven_bytes_fold_into_a_number_of_rust_although_it_has_no_such_width() {
        let integer = Integer::<7>::from([0x00, 0x00, 0x00, 0x00, 0x01, 0x0A, 0x79]);

        assert_eq!(u64::from(integer), 68217);
        assert_eq!(usize::from(integer), 68217);
    }

    #[test]
    fn an_integer_yields_the_bytes_it_was_read_from() {
        let bytes = Bytes::<2>::from([0x0A, 0x79]);

        let integer = Integer::from(bytes);

        assert_eq!(integer.bytes(), bytes);
        assert_eq!(Bytes::from(integer), bytes);
    }

    #[test]
    fn every_length_rust_has_a_number_for_crosses_into_it_big_endian() {
        assert_eq!(u8::from(Integer::<1>::from([0x7F])), 0x7F);
        assert_eq!(u16::from(Integer::<2>::from([0x0A, 0x79])), 0x0A79);
        assert_eq!(u32::from(Integer::<3>::from([0x01, 0x0A, 0x79])), 0x010A79);
        assert_eq!(
            u32::from(Integer::<4>::from([0x00, 0x01, 0x0A, 0x79])),
            0x010A79
        );
        assert_eq!(
            u64::from(Integer::<5>::from([0x02, 0x00, 0x00, 0x00, 0x00])),
            8589934592
        );
    }

    #[test]
    fn a_number_of_rust_with_a_sign_crosses_into_four_bytes() {
        let value: i32 = -2;

        let integer = Integer::from(value);

        assert_eq!(integer, Integer::<4>::from([0xFF, 0xFF, 0xFF, 0xFE]));
    }

    #[test]
    fn a_number_of_rust_crosses_into_the_integer_of_its_own_length() {
        let byte: u8 = 0x7F;
        let index: u16 = 0x0A79;
        let address: u32 = 0x010A79;
        let length: u64 = 8589934592;

        assert_eq!(Integer::from(byte), Integer::<1>::from([0x7F]));
        assert_eq!(Integer::from(index), Integer::<2>::from([0x0A, 0x79]));
        assert_eq!(
            Integer::from(address),
            Integer::<4>::from([0x00, 0x01, 0x0A, 0x79])
        );
        assert_eq!(
            Integer::from(length),
            Integer::<8>::from([0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00])
        );
    }

    #[test]
    fn every_length_rust_has_a_number_for_crosses_into_a_count_of_things() {
        assert_eq!(usize::from(Integer::<1>::from([0x7F])), 127);
        assert_eq!(usize::from(Integer::<2>::from([0x0A, 0x79])), 2681);
        assert_eq!(usize::from(Integer::<3>::from([0x01, 0x0A, 0x79])), 68217);
        assert_eq!(
            usize::from(Integer::<4>::from([0x00, 0x01, 0x0A, 0x79])),
            68217
        );
        assert_eq!(
            usize::from(Integer::<5>::from([0x02, 0x00, 0x00, 0x00, 0x00])),
            8589934592
        );
        assert_eq!(
            usize::from(Integer::<8>::from([
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0x79
            ])),
            2681
        );
    }

    #[test]
    fn a_count_of_things_crosses_into_eight_bytes() {
        let count: usize = 2681;

        let integer = Integer::<8>::from(count);

        assert_eq!(
            integer,
            Integer::<8>::from([0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A, 0x79])
        );
        assert_eq!(usize::from(integer), 2681);
    }

    #[test]
    fn an_integer_is_read_out_of_a_blob_of_exactly_its_length() {
        let blob = Blob::from(vec![0x0A, 0x79]);

        let integer = Integer::<2>::try_from(&blob).unwrap();

        assert_eq!(u16::from(integer), 0x0A79);
    }

    #[test]
    fn a_blob_that_is_not_the_length_of_the_integer_is_an_error() {
        let blob = Blob::from(vec![0x0A]);

        let integer = Integer::<2>::try_from(&blob);

        assert_eq!(
            integer.unwrap_err(),
            BytesError::Length {
                reality: 1,
                expectation: 2,
            }
        );
    }

    #[test]
    fn two_integers_meet_under_every_bit_operation_rust_has() {
        let integer = Integer::<1>::from([0b1100]);
        let mask = Integer::<1>::from([0b1010]);

        assert_eq!(integer & mask, Integer::<1>::from([0b1000]));
        assert_eq!(integer | mask, Integer::<1>::from([0b1110]));
        assert_eq!(integer ^ mask, Integer::<1>::from([0b0110]));
        assert_eq!(!integer, Integer::<1>::from([0b11110011]));
    }

    #[test]
    fn an_integer_changes_by_a_bit_operation_that_assigns() {
        let mut integer = Integer::<1>::from([0b1100]);

        integer &= Integer::<1>::from([0b1010]);
        assert_eq!(integer, Integer::<1>::from([0b1000]));

        integer |= Integer::<1>::from([0b0011]);
        assert_eq!(integer, Integer::<1>::from([0b1011]));

        integer ^= Integer::<1>::from([0b0001]);
        assert_eq!(integer, Integer::<1>::from([0b1010]));
    }

    #[test]
    fn an_integer_moved_by_so_many_bits_moves_by_that_many() {
        let integer = Integer::<2>::from([0x00, 0x01]);

        assert_eq!(integer << 8, Integer::<2>::from([0x01, 0x00]));
        assert_eq!(integer >> 1, Integer::<2>::from([0x00, 0x00]));
    }

    #[test]
    fn an_integer_changes_by_a_shift_that_assigns() {
        let mut integer = Integer::<2>::from([0x00, 0x01]);

        integer <<= 8;
        integer >>= 4;

        assert_eq!(integer, Integer::<2>::from([0x00, 0x10]));
    }

    #[test]
    fn an_integer_moves_as_the_hexadecimal_text_of_its_bytes() {
        let integer = Integer::<4>::from([0x00, 0x00, 0x0A, 0x79]);

        assert_tokens(&integer, &[Token::Str("00000A79")]);
        assert_eq!(u32::from(integer), 0x0A79);
    }

    #[test]
    fn something_that_is_no_text_at_all_is_no_integer() {
        assert_de_tokens_error::<Integer<4>>(
            &[Token::U8(7)],
            "invalid type: integer `7`, expected a string",
        );
    }
}
