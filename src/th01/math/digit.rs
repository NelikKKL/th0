//! Port of th01/math/digit.hpp

/// `digit_count(num)`: the number of decimal digits of a number up to 99999.
pub fn digit_count<T: PartialOrd + From<i16>>(num: T) -> i16 {
    if num >= T::from(10000) {
        5
    } else if num >= T::from(1000) {
        4
    } else if num >= T::from(100) {
        3
    } else if num >= T::from(10) {
        2
    } else {
        1
    }
}
