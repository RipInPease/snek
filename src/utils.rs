/// Adds with overflow, returning `true` if overflow occures
pub fn overflowing_add(lhs: &mut u16, rhs: u16) -> bool {
    let (new_val, overflow) = lhs.overflowing_add(rhs);
    *lhs = new_val;

    overflow
}

/// Subtracts with overflow, returning `true` if overflow occures
pub fn overflowing_sub(lhs: &mut u16, rhs: u16) -> bool {
    let (new_val, overflow) = lhs.overflowing_sub(rhs);
    *lhs = new_val;

    overflow
}