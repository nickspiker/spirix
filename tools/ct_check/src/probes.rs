//! One exported, never-inlined function per constant-time operation and rung. Each holds the operation's whole kernel (the kernels are `#[inline]`), so the function's assembly is everything the operation executes.
#![no_std]
use spirix::*;

macro_rules! probes {
    ($t:ty, $add:ident, $subtract:ident, $multiply:ident, $divide:ident, $negate:ident, $square:ident, $sqrt:ident) => {
        #[no_mangle]
        #[inline(never)]
        pub fn $add(a: &$t, b: &$t) -> $t {
            *a + *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $subtract(a: &$t, b: &$t) -> $t {
            *a - *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $multiply(a: &$t, b: &$t) -> $t {
            *a * *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $divide(a: &$t, b: &$t) -> $t {
            *a / *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $negate(a: &$t) -> $t {
            -*a
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $square(a: &$t) -> $t {
            a.square()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $sqrt(a: &$t) -> $t {
            a.sqrt()
        }
    };
}

// A probe's name ends in `_loop` when its kernel has a counted loop (one quotient or root bit per round); the checker allows it the loop's own back edge and nothing else.
probes!(ScalarF3E3, ct_f3e3_add, ct_f3e3_subtract, ct_f3e3_multiply, ct_f3e3_divide_loop, ct_f3e3_negate, ct_f3e3_square, ct_f3e3_sqrt_loop);
probes!(ScalarF4E3, ct_f4e3_add, ct_f4e3_subtract, ct_f4e3_multiply, ct_f4e3_divide_loop, ct_f4e3_negate, ct_f4e3_square, ct_f4e3_sqrt_loop);
probes!(ScalarF5E3, ct_f5e3_add, ct_f5e3_subtract, ct_f5e3_multiply, ct_f5e3_divide_loop, ct_f5e3_negate, ct_f5e3_square, ct_f5e3_sqrt_loop);
probes!(ScalarF5E5, ct_f5e5_add, ct_f5e5_subtract, ct_f5e5_multiply, ct_f5e5_divide_loop, ct_f5e5_negate, ct_f5e5_square, ct_f5e5_sqrt_loop);
probes!(ScalarF6E4, ct_f6e4_add, ct_f6e4_subtract, ct_f6e4_multiply, ct_f6e4_divide_loop, ct_f6e4_negate, ct_f6e4_square, ct_f6e4_sqrt_loop);
probes!(ScalarF6E6, ct_f6e6_add, ct_f6e6_subtract, ct_f6e6_multiply, ct_f6e6_divide_loop, ct_f6e6_negate, ct_f6e6_square, ct_f6e6_sqrt_loop);

macro_rules! more_probes {
    ($t:ty, $compare:ident, $equal:ident, $floor:ident, $ceil:ident, $round:ident, $from_i64:ident, $from_u64:ident, $from_i128:ident, $to_i64:ident, $to_u64:ident, $to_i128:ident, $to_i8:ident) => {
        #[no_mangle]
        #[inline(never)]
        pub fn $compare(a: &$t, b: &$t) -> Option<::core::cmp::Ordering> {
            a.partial_cmp(b)
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $equal(a: &$t, b: &$t) -> bool {
            a == b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $floor(a: &$t) -> $t {
            a.floor()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $ceil(a: &$t) -> $t {
            a.ceil()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $round(a: &$t) -> $t {
            a.round()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $from_i64(a: i64) -> $t {
            <$t>::from(a)
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $from_u64(a: u64) -> $t {
            <$t>::from(a)
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $from_i128(a: i128) -> $t {
            <$t>::from(a)
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $to_i64(a: &$t) -> i64 {
            a.to_i64()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $to_u64(a: &$t) -> u64 {
            a.to_u64()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $to_i128(a: &$t) -> i128 {
            a.to_i128()
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $to_i8(a: &$t) -> i8 {
            a.to_i8()
        }
    };
}

more_probes!(ScalarF3E3, ct_f3e3_compare, ct_f3e3_equal, ct_f3e3_floor, ct_f3e3_ceil, ct_f3e3_round, ct_f3e3_from_i64, ct_f3e3_from_u64, ct_f3e3_from_i128, ct_f3e3_to_i64, ct_f3e3_to_u64, ct_f3e3_to_i128, ct_f3e3_to_i8);
more_probes!(ScalarF5E3, ct_f5e3_compare, ct_f5e3_equal, ct_f5e3_floor, ct_f5e3_ceil, ct_f5e3_round, ct_f5e3_from_i64, ct_f5e3_from_u64, ct_f5e3_from_i128, ct_f5e3_to_i64, ct_f5e3_to_u64, ct_f5e3_to_i128, ct_f5e3_to_i8);
more_probes!(ScalarF6E4, ct_f6e4_compare, ct_f6e4_equal, ct_f6e4_floor, ct_f6e4_ceil, ct_f6e4_round, ct_f6e4_from_i64, ct_f6e4_from_u64, ct_f6e4_from_i128, ct_f6e4_to_i64, ct_f6e4_to_u64, ct_f6e4_to_i128, ct_f6e4_to_i8);
more_probes!(ScalarF6E6, ct_f6e6_compare, ct_f6e6_equal, ct_f6e6_floor, ct_f6e6_ceil, ct_f6e6_round, ct_f6e6_from_i64, ct_f6e6_from_u64, ct_f6e6_from_i128, ct_f6e6_to_i64, ct_f6e6_to_u64, ct_f6e6_to_i128, ct_f6e6_to_i8);

macro_rules! circle_probes {
    ($t:ty, $add:ident, $subtract:ident, $multiply:ident, $divide:ident, $negate:ident) => {
        #[no_mangle]
        #[inline(never)]
        pub fn $add(a: &$t, b: &$t) -> $t {
            *a + *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $subtract(a: &$t, b: &$t) -> $t {
            *a - *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $multiply(a: &$t, b: &$t) -> $t {
            *a * *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $divide(a: &$t, b: &$t) -> $t {
            *a / *b
        }
        #[no_mangle]
        #[inline(never)]
        pub fn $negate(a: &$t) -> $t {
            -*a
        }
    };
}

circle_probes!(CircleF3E3, ct_circle_f3e3_add, ct_circle_f3e3_subtract, ct_circle_f3e3_multiply, ct_circle_f3e3_divide_loop, ct_circle_f3e3_negate);
circle_probes!(CircleF4E3, ct_circle_f4e3_add, ct_circle_f4e3_subtract, ct_circle_f4e3_multiply, ct_circle_f4e3_divide_loop, ct_circle_f4e3_negate);
circle_probes!(CircleF5E3, ct_circle_f5e3_add, ct_circle_f5e3_subtract, ct_circle_f5e3_multiply, ct_circle_f5e3_divide_loop, ct_circle_f5e3_negate);
circle_probes!(CircleF5E5, ct_circle_f5e5_add, ct_circle_f5e5_subtract, ct_circle_f5e5_multiply, ct_circle_f5e5_divide_loop, ct_circle_f5e5_negate);
circle_probes!(CircleF6E4, ct_circle_f6e4_add, ct_circle_f6e4_subtract, ct_circle_f6e4_multiply, ct_circle_f6e4_divide_loop, ct_circle_f6e4_negate);
circle_probes!(CircleF6E6, ct_circle_f6e6_add, ct_circle_f6e6_subtract, ct_circle_f6e6_multiply, ct_circle_f6e6_divide_loop, ct_circle_f6e6_negate);
