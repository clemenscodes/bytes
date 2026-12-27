use serde::{Deserialize, Serialize};
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use stack_domain_driven_design_core::value_object::ValueObject;
use std::array;
use std::fmt;
use std::ops::{
    BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, ShlAssign, Shr,
    ShrAssign,
};

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
#[repr(transparent)]
pub struct Byte {
    byte: u8,
}

impl Layer for Byte {
    type Layer = DomainLayer;
}

impl ValueObject for Byte {}

impl Byte {
    pub const BITS: usize = 8;

    pub const fn new(byte: u8) -> Self {
        Self { byte }
    }

    pub fn is_zero(&self) -> bool {
        self.byte == 0
    }

    pub fn is_letter(&self) -> bool {
        self.byte.is_ascii()
    }

    pub fn bit(&self, index: usize) -> Option<bool> {
        if index >= Self::BITS {
            return None;
        }
        Some(self.byte & (1 << index) != 0)
    }

    pub fn count_ones(&self) -> usize {
        let ones = self.byte.count_ones();
        usize::try_from(ones).unwrap_or_default()
    }

    pub fn count_zeros(&self) -> usize {
        let zeros = self.byte.count_zeros();
        usize::try_from(zeros).unwrap_or_default()
    }
}

impl BitAnd for Byte {
    type Output = Self;

    fn bitand(self, mask: Self) -> Self {
        Self::from(self.byte & mask.byte)
    }
}

impl BitOr for Byte {
    type Output = Self;

    fn bitor(self, mask: Self) -> Self {
        Self::from(self.byte | mask.byte)
    }
}

impl BitXor for Byte {
    type Output = Self;

    fn bitxor(self, mask: Self) -> Self {
        Self::from(self.byte ^ mask.byte)
    }
}

impl Not for Byte {
    type Output = Self;

    fn not(self) -> Self {
        Self::from(!self.byte)
    }
}

impl BitAndAssign for Byte {
    fn bitand_assign(&mut self, mask: Self) {
        self.byte &= mask.byte;
    }
}

impl BitOrAssign for Byte {
    fn bitor_assign(&mut self, mask: Self) {
        self.byte |= mask.byte;
    }
}

impl BitXorAssign for Byte {
    fn bitxor_assign(&mut self, mask: Self) {
        self.byte ^= mask.byte;
    }
}

impl Shl<usize> for Byte {
    type Output = Self;

    fn shl(self, bits: usize) -> Self {
        if bits >= Self::BITS {
            return Self::default();
        }
        Self::from(self.byte << bits)
    }
}

impl Shr<usize> for Byte {
    type Output = Self;

    fn shr(self, bits: usize) -> Self {
        if bits >= Self::BITS {
            return Self::default();
        }
        Self::from(self.byte >> bits)
    }
}

impl IntoIterator for Byte {
    type Item = bool;
    type IntoIter = array::IntoIter<bool, { Byte::BITS }>;

    fn into_iter(self) -> Self::IntoIter {
        let bits = array::from_fn(|index| self.byte & (1 << index) != 0);
        bits.into_iter()
    }
}

impl ShlAssign<usize> for Byte {
    fn shl_assign(&mut self, bits: usize) {
        *self = *self << bits;
    }
}

impl ShrAssign<usize> for Byte {
    fn shr_assign(&mut self, bits: usize) {
        *self = *self >> bits;
    }
}

impl From<u8> for Byte {
    fn from(byte: u8) -> Self {
        Self { byte }
    }
}

impl From<Byte> for u8 {
    fn from(byte: Byte) -> Self {
        byte.byte
    }
}

impl From<Byte> for usize {
    fn from(byte: Byte) -> Self {
        usize::from(byte.byte)
    }
}

impl fmt::Display for Byte {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let byte = self.byte;
        write!(formatter, "{byte:02X}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_is_one_byte_and_crosses_into_the_one_rust_writes() {
        let byte = Byte::from(0x0A);

        assert_eq!(u8::from(byte), 0x0A);
    }

    #[test]
    fn a_byte_is_eight_bits() {
        assert_eq!(Byte::BITS, 8);
    }

    #[test]
    fn a_byte_of_no_bits_set_states_so() {
        let byte = Byte::from(0);

        assert!(byte.is_zero());
    }

    #[test]
    fn a_single_bit_set_is_enough_to_state_a_byte_is_not_zero() {
        let byte = Byte::from(1);

        assert!(!byte.is_zero());
    }

    #[test]
    fn a_byte_is_shown_as_two_upper_case_hexadecimal_digits() {
        assert_eq!(Byte::from(0x00).to_string(), "00");
        assert_eq!(Byte::from(0x0A).to_string(), "0A");
        assert_eq!(Byte::from(0xFF).to_string(), "FF");
    }

    #[test]
    fn a_byte_reaches_the_value_it_is_without_a_cast() {
        let byte = Byte::from(0xFF);

        assert_eq!(usize::from(byte), 255);
    }

    #[test]
    fn a_byte_up_to_seven_bits_of_ones_is_a_letter() {
        assert!(Byte::from(0x00).is_letter());
        assert!(Byte::from(0x41).is_letter());
        assert!(Byte::from(0x7F).is_letter());
    }

    #[test]
    fn a_byte_with_its_high_bit_set_is_no_letter() {
        assert!(!Byte::from(0x80).is_letter());
        assert!(!Byte::from(0xFF).is_letter());
    }

    #[test]
    fn a_bit_of_a_byte_is_set_or_it_is_not() {
        let byte = Byte::from(0b00000101);

        assert_eq!(byte.bit(0), Some(true));
        assert_eq!(byte.bit(1), Some(false));
        assert_eq!(byte.bit(2), Some(true));
    }

    #[test]
    fn a_byte_has_no_eighth_bit_because_it_has_eight_of_them_counted_from_zero() {
        let byte = Byte::from(0xFF);

        assert_eq!(byte.bit(7), Some(true));
        assert_eq!(byte.bit(8), None);
    }

    #[test]
    fn a_byte_counts_the_bits_that_are_set_and_the_bits_that_are_not() {
        let byte = Byte::from(0b00000111);

        assert_eq!(byte.count_ones(), 3);
        assert_eq!(byte.count_zeros(), 5);
    }

    #[test]
    fn two_bytes_meet_under_every_bit_operation_rust_has() {
        let byte = Byte::from(0b1100);
        let mask = Byte::from(0b1010);

        assert_eq!(byte & mask, Byte::from(0b1000));
        assert_eq!(byte | mask, Byte::from(0b1110));
        assert_eq!(byte ^ mask, Byte::from(0b0110));
    }

    #[test]
    fn a_byte_turned_over_has_every_bit_the_other_way() {
        let byte = Byte::from(0b00001111);

        assert_eq!(!byte, Byte::from(0b11110000));
    }

    #[test]
    fn a_byte_takes_a_bit_operation_and_keeps_the_answer() {
        let mut byte = Byte::from(0b1100);

        byte &= Byte::from(0b1010);

        assert_eq!(byte, Byte::from(0b1000));
    }

    #[test]
    fn a_byte_that_takes_an_or_and_an_exclusive_or_keeps_both_answers() {
        let mut byte = Byte::from(0b1100);

        byte |= Byte::from(0b0011);
        byte ^= Byte::from(0b0101);

        assert_eq!(byte, Byte::from(0b1010));
    }

    #[test]
    fn a_byte_moved_by_so_many_bits_moves_by_that_many() {
        let byte = Byte::from(0b00000011);

        assert_eq!(byte << 2, Byte::from(0b00001100));
        assert_eq!(byte >> 1, Byte::from(0b00000001));
    }

    #[test]
    fn a_byte_hands_out_its_eight_bits_one_by_one() {
        let byte = Byte::from(0b00000101);

        let bits: Vec<bool> = byte.into_iter().collect();

        let set_bits = [true, false, true, false, false, false, false, false];
        assert_eq!(bits, set_bits);
    }

    #[test]
    fn a_byte_that_takes_a_move_keeps_where_it_moved_to() {
        let mut byte = Byte::from(0b00000011);

        byte <<= 2;
        byte >>= 1;

        assert_eq!(byte, Byte::from(0b00000110));
    }

    #[test]
    fn a_byte_moved_by_more_bits_than_it_has_keeps_none_of_them() {
        let byte = Byte::from(0xFF);

        assert!((byte << 8).is_zero());
        assert!((byte >> 8).is_zero());
    }

    #[test]
    fn a_byte_that_comes_of_compile_time_is_the_byte_of_that_value() {
        const BYTE: Byte = Byte::new(0x0A);

        let byte = Byte::new(0x0A);

        assert_eq!(u8::from(BYTE), 0x0A);
        assert_eq!(byte, BYTE);
    }

    #[test]
    fn the_highest_byte_there_is_and_the_lowest_are_both_bytes() {
        assert_eq!(u8::from(Byte::from(u8::MIN)), 0);
        assert_eq!(u8::from(Byte::from(u8::MAX)), 255);
    }
}
