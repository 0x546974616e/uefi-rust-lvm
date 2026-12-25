#![cfg_attr(not(test), no_std)]
#![allow(clippy::collapsible_if)]
pub use uefi_runtime_macros::efi_entry;

#[cfg(feature = "alloc")]
pub mod alloc;
pub mod entry;
pub mod globals;
pub mod handle;
pub mod output;
pub mod owned;
pub mod print;
pub mod protocol;
pub mod result;
pub mod string;

#[cfg(feature = "prelude")]
pub mod prelude {
  pub use {
    crate::{
      L, eprint, eprintln,
      globals::{get_boot_services, get_runtime_services, get_system_table},
      print, println,
    },
    uefi_bindings::prelude::*,
    uefi_runtime_macros::efi_entry,
  };
}

#[global_allocator]
#[cfg(all(feature = "alloc", any(target_os = "uefi", clippy)))]
static GLOBAL: alloc::GlobalAllocator = alloc::GlobalAllocator::new(
  uefi_bindings::tables::boot::EFI_MEMORY_TYPE::EfiBootServicesData,
);

/// Abort without unwinding, formatting, or allocating.
///
/// TODO: How should we handle unrecoverable errors in UEFI? Should we
/// gracefully terminate execution using ResetSystem(), or force a system
/// shutdown?
#[cold]
#[inline(never)]
#[cfg(not(all()))]
fn fatal() -> ! {
  #[cfg(test)]
  panic!("Allocator invariant violated");
  #[cfg(not(test))]
  // https://doc.rust-lang.org/core/intrinsics/fn.abort.html
  core::intrinsics::abort();
}
