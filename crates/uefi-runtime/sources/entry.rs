use {
  crate::globals::{set_boot_services, set_runtime_services, set_system_table},
  uefi_bindings::{
    status::{EFI_INVALID_PARAMETER, EFI_STATUS},
    tables::system::EFI_SYSTEM_TABLE,
    types::EFI_HANDLE,
  },
};

/// Defines the UEFI application entry point.
///
/// # Description
///
/// This macro generates the `efi_main` symbol expected by the UEFI firmware.
/// The [`efi_entry`](crate::efi_entry) procedural attribute macro can also be
/// used to define the UEFI application entry point as an alternative to
/// invoking this macro directly.
///
/// The provided function is defined as a regular Rust function and is invoked
/// after the UEFI system table, boot services, and runtime services have been
/// initialized and made globally accessible.
///
/// # Example
///
/// ```rust
/// # use uefi_runtime::efi_entry;
/// # use uefi_bindings::status::{EFI_STATUS, EFI_SUCCESS};
/// #[efi_entry]
/// fn my_entry_point() -> EFI_STATUS {
///   EFI_SUCCESS
/// }
/// ```
#[macro_export]
macro_rules! efi_main {
  ($VISIBILITY:vis $(unsafe)?
    fn $FUNCTION_NAME:ident() -> $RETURN_TYPE:ty {
      $($FUNCTION_BODY:tt)*
    }
  ) => {
    #[doc(hidden)]
    #[unsafe(export_name = "efi_main")]
    pub unsafe extern "efiapi" fn efi_main(
      handle: ::uefi_bindings::types::EFI_HANDLE,
      system_table: *const ::uefi_bindings::tables::system::EFI_SYSTEM_TABLE,
    ) -> ::uefi_bindings::status::EFI_STATUS {
      unsafe fn $FUNCTION_NAME() -> $RETURN_TYPE {
        $($FUNCTION_BODY)*
      }

      unsafe {
        $crate::entry::_impl_efi_main(
          handle, system_table, $FUNCTION_NAME
        )
      }
    }
  };
}

/// Initializes the global UEFI environment and invokes the main entry.
///
/// # Description
///
/// This function validates the provided system table and its associated
/// service tables before registering them as global services. Once
/// initialization succeeds, the supplied `main` function is invoked.
///
/// # Returns
///
/// Returns the status produced by `main` on successful initialization, or
/// [`EFI_INVALID_PARAMETER`] if the system table, runtime services, or boot
/// services pointer is null.
///
/// # Safety
///
/// The caller must ensure that `system_table` and its associated service table
/// pointers are valid, properly aligned, and remain accessible for the duration
/// of this function.
pub unsafe fn _impl_efi_main(
  _handle: EFI_HANDLE,
  system_table: *const EFI_SYSTEM_TABLE,
  main: unsafe fn() -> EFI_STATUS,
) -> EFI_STATUS {
  let Some(system_table) = (unsafe { system_table.as_ref() }) else {
    return EFI_INVALID_PARAMETER;
  };

  let runtime_services = system_table.RuntimeServices;
  let Some(runtime_services) = (unsafe { runtime_services.as_ref() }) else {
    return EFI_INVALID_PARAMETER;
  };

  let boot_services = system_table.BootServices;
  let Some(boot_services) = (unsafe { boot_services.as_ref() }) else {
    return EFI_INVALID_PARAMETER;
  };

  unsafe {
    set_system_table(system_table);
    set_runtime_services(runtime_services);
    set_boot_services(boot_services);
    main()
  }
}
