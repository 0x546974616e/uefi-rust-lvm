#![cfg_attr(not(test), no_std)]
#![allow(clippy::doc_overindented_list_items)]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

#[macro_use]
mod macros;

pub mod guid;
pub mod status;
pub mod types;

pub mod tables {
  pub mod boot;
  pub mod header;
  pub mod runtime;
  pub mod system;
}

pub mod protocols {
  pub mod block_io;
  pub mod device_path;
  pub mod text_input;
  pub mod text_output;
}

#[cfg(feature = "prelude")]
pub mod prelude {
  pub use crate::{
    guid::EFI_GUID,
    status::{EFI_STATUS, EFI_SUCCESS},
    tables::{
      boot::EFI_BOOT_SERVICES, runtime::EFI_RUNTIME_SERVICES,
      system::EFI_SYSTEM_TABLE,
    },
    types::{
      BOOLEAN, EFI_EVENT, EFI_HANDLE, INT32, NULL, UINT32, UINT64, UINTN, VOID,
    },
  };
}
