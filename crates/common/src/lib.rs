pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_basic() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn add_zero() {
        assert_eq!(add(0, 0), 0);
        assert_eq!(add(0, 5), 5);
        assert_eq!(add(5, 0), 5);
    }

    #[test]
    fn add_large_numbers() {
        assert_eq!(add(1_000_000, 2_000_000), 3_000_000);
    }

    #[test]
    fn add_max_value() {
        assert_eq!(add(u64::MAX, 0), u64::MAX);
    }

    #[test]
    #[should_panic]
    fn add_overflow_panics() {
        add(u64::MAX, 1);
    }
}
