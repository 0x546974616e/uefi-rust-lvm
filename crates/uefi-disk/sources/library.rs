#![cfg_attr(not(test), no_std)]
#![allow(clippy::collapsible_if)]

pub mod boot_code;
pub mod chs;
pub mod gpt;
pub mod mbr;
pub mod primitive;
mod utils;

macro_rules! const_assert {
  ($EXPRESSION:expr) => {
    const _: () = ::core::assert!($EXPRESSION);
  };
}

pub(crate) use const_assert;
