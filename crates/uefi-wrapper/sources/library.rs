#![cfg_attr(not(test), no_std)]
#![allow(clippy::collapsible_if)]
pub use uefi_wrapper_macros::efi_entry;

#[cfg(feature = "alloc")]
pub mod alloc;

pub mod entry;
pub mod globals;
pub mod output;
pub mod print;

pub mod prelude {
  pub use crate::{eprint, eprintln, print, println};

  pub use crate::globals::{
    get_boot_services, get_runtime_services, get_system_table,
  };
}
