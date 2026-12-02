#![cfg_attr(not(test), no_std)]

mod c_enum;
mod concat;
mod hexdump;
mod zeroed;

pub use {concat::concat_bytes, hexdump::hexdump, zeroed::IsZeroed};

#[macro_export]
macro_rules! const_assert {
  ($EXPRESSION:expr) => {
    const _: () = ::core::assert!($EXPRESSION);
  };
}
