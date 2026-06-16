pub fn add(left: i32, right: i32) -> i32 {
    left + right
}

pub fn double(value: i32) -> i32 {
    value * 2
}

pub fn ordered_pair(left: i32, right: i32) -> (i32, i32) {
    if left <= right {
        (left, right)
    } else {
        (right, left)
    }
}

pub fn increase(value: &mut i32, amount: i32) {
    *value += amount;
}
