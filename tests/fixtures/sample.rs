use std::cmp::max;

struct Scale {
    factor: i32,
}

fn positive(value: i32) -> i32 {
    max(value, 0)
}

fn total(value: i32, scale: Scale) -> i32 {
    positive(value) * scale.factor
}
