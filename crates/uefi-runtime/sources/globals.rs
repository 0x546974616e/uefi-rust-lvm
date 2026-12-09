use {
  ::core::sync::atomic::{AtomicPtr, Ordering},
  uefi_bindings::tables::{
    boot::EFI_BOOT_SERVICES, runtime::EFI_RUNTIME_SERVICES,
    system::EFI_SYSTEM_TABLE,
  },
};

/// Global *System Table* pointer.
pub(crate) static SYSTEM_TABLE: AtomicPtr<EFI_SYSTEM_TABLE> =
  AtomicPtr::new(core::ptr::null_mut());

/// Global *Runtime Services* pointer.
pub(crate) static RUNTIME_SERVICES: AtomicPtr<EFI_RUNTIME_SERVICES> =
  AtomicPtr::new(core::ptr::null_mut());

/// Global *Runtime Services* pointer.
pub(crate) static BOOT_SERVICES: AtomicPtr<EFI_BOOT_SERVICES> =
  AtomicPtr::new(core::ptr::null_mut());

/// Update the global *System Table* pointer.
///
/// # Notes
///
/// This function is automatically invoked from the main entry point by
/// [`efi_main!()`][crate::efi_main]. It should not be called manually, except
/// when the executable does not use [`efi_entry`][crate::efi_entry]. In that
/// case, it must be called exactly once before invoking any other API provided
/// by this crate.
///
/// # Safety
///
/// This function should only be called as described above, and the
/// `pointer` must be a valid [`EFI_SYSTEM_TABLE`].
pub unsafe fn set_system_table(pointer: *const EFI_SYSTEM_TABLE) {
  SYSTEM_TABLE.store(pointer.cast_mut(), Ordering::Release);
}

/// Returns a reference to the global *System Talbe*, if available.
pub fn try_get_system_table() -> Option<&'static EFI_SYSTEM_TABLE> {
  let pointer = SYSTEM_TABLE.load(Ordering::Acquire);
  unsafe { pointer.as_ref() }
}

/// Get a reference to the global *System Table*.
///
/// # Description
///
/// This function may only be called after [`set_system_table`] has been used
/// to initialize the global pointer, and the pointed-to instance must remain
/// valid for the lifetime of the returned reference.
///
/// # Panics
///
/// Panics if the global *System Table* pointer is NULL.
#[track_caller]
pub fn get_system_table() -> &'static EFI_SYSTEM_TABLE {
  try_get_system_table().expect("Global system table pointer is not set.")
}

/// Update the global *Runtime Services* pointer.
///
/// # Notes
///
/// This function is automatically invoked from the main entry point by
/// [`efi_main!()`][crate::efi_main]. It should not be called manually, except
/// when the executable does not use [`efi_entry`][crate::efi_entry]. In that
/// case, it must be called exactly once before invoking any other API provided
/// by this crate.
///
/// # Safety
///
/// This function should only be called as described above, and the
/// `pointer` must be a valid [`EFI_RUNTIME_SERVICES`].
pub unsafe fn set_runtime_services(pointer: *const EFI_RUNTIME_SERVICES) {
  RUNTIME_SERVICES.store(pointer.cast_mut(), Ordering::Release);
}

/// Returns a reference to the global *Runtime Services*, if available.
pub fn try_get_runtime_services() -> Option<&'static EFI_RUNTIME_SERVICES> {
  let pointer = RUNTIME_SERVICES.load(Ordering::Acquire);
  unsafe { pointer.as_ref() }
}

/// Get a reference to the global *Runtime Services*.
///
/// # Description
///
/// This function may only be called after [`set_runtime_services`] has been
/// used to initialize the global pointer, and the pointed-to instance must
/// remain valid for the lifetime of the returned reference.
///
/// # Panics
///
/// Panics if the global *Runtime Services* pointer is NULL.
#[track_caller]
pub fn get_runtime_services() -> &'static EFI_RUNTIME_SERVICES {
  try_get_runtime_services()
    .expect("Global runtime services pointer is not set.")
}

/// Update the global *Boot Services* pointer.
///
/// # Notes
///
/// This function is automatically invoked from the main entry point by
/// [`efi_main!()`][crate::efi_main]. It should not be called manually, except
/// when the executable does not use [`efi_entry`][crate::efi_entry]. In that
/// case, it must be called exactly once before invoking any other API provided
/// by this crate.
///
/// # Safety
///
/// This function should only be called as described above, and the
/// `pointer` must be a valid [`EFI_BOOT_SERVICES`].
pub unsafe fn set_boot_services(pointer: *const EFI_BOOT_SERVICES) {
  BOOT_SERVICES.store(pointer.cast_mut(), Ordering::Release);
}

/// Returns a reference to the global *Boot Services*, if available.
pub fn try_get_boot_services() -> Option<&'static EFI_BOOT_SERVICES> {
  let pointer = BOOT_SERVICES.load(Ordering::Acquire);
  unsafe { pointer.as_ref() }
}

/// Get a reference to the global *Boot Services*.
///
/// # Description
///
/// This function may only be called after [`set_boot_services`] has been used
/// to initialize the global pointer, and the pointed-to instance must remain
/// valid for the lifetime of the returned reference.
///
/// # Panics
///
/// Panics if the global *Boot Services* pointer is NULL.
#[track_caller]
pub fn get_boot_services() -> &'static EFI_BOOT_SERVICES {
  try_get_boot_services().expect("Global boot services pointer is not set.")
}
