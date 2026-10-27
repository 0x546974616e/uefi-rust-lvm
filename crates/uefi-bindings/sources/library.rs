#![cfg_attr(not(test), no_std)]
#![allow(clippy::doc_overindented_list_items)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

#[macro_use]
mod macros;

mod guid;
mod status;
mod types;

mod tables {
  pub mod boot;
  pub mod header;
  pub mod runtime;
  pub mod system;
}

mod protocols {
  pub mod block_io;
  pub mod text_input;
  pub mod text_output;
}

pub use {
  guid::*,
  protocols::{block_io::*, text_input::*, text_output::*},
  status::*,
  tables::{boot::*, header::*, runtime::*, system::*},
  types::*,
};

// TODO: core::ptr::NonNull::dangling();
pub static mut SYSTEM_TABLE: *const EFI_SYSTEM_TABLE = NULL();
pub static mut RUNTIME_SERVICES: *const EFI_RUNTIME_SERVICES = NULL();
pub static mut BOOT_SERVICES: *const EFI_BOOT_SERVICES = NULL();

pub unsafe fn init_table_and_services(system_table: *const EFI_SYSTEM_TABLE) {
  unsafe {
    SYSTEM_TABLE = system_table;
    RUNTIME_SERVICES = (*system_table).RuntimeServices();
    BOOT_SERVICES = (*system_table).BootServices();
  };
}
