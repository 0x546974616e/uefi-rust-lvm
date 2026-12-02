#![cfg_attr(not(test), no_std)]
#![allow(clippy::collapsible_if)]
pub use uefi_runtime_macros::efi_entry;

#[cfg(feature = "alloc")]
pub mod alloc;

pub mod entry;
pub mod globals;
pub mod output;
pub mod print;
pub mod string;

pub mod prelude {
  pub use {
    crate::{
      L, efi_entry, eprint, eprintln,
      globals::{get_boot_services, get_runtime_services, get_system_table},
      print, println,
    },
    uefi_bindings::prelude::*,
  };
}
