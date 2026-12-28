use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Capacity {
    length: usize,
}

impl Layer for Capacity {
    type Layer = DomainLayer;
}

impl ValueObject for Capacity {}

impl Capacity {
    pub fn length(&self) -> usize {
        self.length
    }
}

impl From<usize> for Capacity {
    fn from(length: usize) -> Self {
        Self { length }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_capacity_yields_its_length() {
        let length = 64;

        let capacity = Capacity::from(length);

        assert_eq!(capacity.length(), length);
    }
}
