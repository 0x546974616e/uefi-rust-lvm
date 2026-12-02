#![cfg_attr(not(test), no_std)]
#![allow(clippy::collapsible_if)]

pub mod boot_code;
pub mod chs;
pub mod gpt;
pub mod mbr;
pub mod primitive;
