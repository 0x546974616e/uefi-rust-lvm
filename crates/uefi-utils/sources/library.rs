#![cfg_attr(not(test), no_std)]

mod c_enum;
mod concat;
mod crc32;
mod zeroed;

pub use {concat::concat_bytes, crc32::calculate_crc32, zeroed::IsZeroed};

#[macro_export]
macro_rules! const_assert {
  ($EXPRESSION:expr) => {
    const _: () = ::core::assert!($EXPRESSION);
  };
}
