use {
  crate::{
    globals::get_boot_services,
    owned::OwnedArray,
    result::{EfiResult, EfiStatusExt},
  },
  ::core::ptr::{NonNull, addr_of_mut},
  uefi_bindings::{
    guid::EFI_GUID,
    status::EFI_UNSUPPORTED,
    tables::boot::EFI_LOCATE_SEARCH_TYPE,
    types::{EFI_HANDLE, NULL, NULL_MUT},
  },
};

pub type OwnedHandles = OwnedArray<EFI_HANDLE>;

/// Locates all handles supporting the specified protocol.
///
/// # Description
///
/// Searches for handles that support the specified protocol and returns them in
/// an owned array. Returns an error if [`LocateHandleBuffer()`] fails.
///
/// [`LocateHandleBuffer()`]: uefi_bindings::tables::boot::EFI_LOCATE_HANDLE_BUFFER
pub fn locate_handle_buffer(protocol: &EFI_GUID) -> EfiResult<OwnedHandles> {
  let mut handle_buffer: *const EFI_HANDLE = NULL();
  let mut handle_count = 0usize;

  let status = unsafe {
    get_boot_services().LocateHandleBuffer(
      EFI_LOCATE_SEARCH_TYPE::ByProtocol,
      protocol,
      NULL(),
      &mut handle_count,
      &mut handle_buffer,
    )
  };

  status.to_result(|| unsafe {
    debug_assert!(handle_buffer.is_aligned());
    OwnedHandles::new_unchecked(handle_buffer, handle_count)
  })
}

/// Locates the interface of the specified protocol.
///
/// # Description
///
/// Searches for a handle supporting the specified protocol and retrieves its
/// interface. Returns a non-null pointer to the protocol interface on success,
/// or an error if [`LocateProtocol()`] fails or returns a null interface.
///
/// [`LocateProtocol()`]: uefi_bindings::tables::boot::EFI_LOCATE_PROTOCOL
///
/// # Safety
///
/// The caller must ensure that `I` correctly represents the specified protocol
/// interface and that the returned pointer is not used after the interface
/// becomes invalid.
pub fn locate_protocol<I>(protocol: &EFI_GUID) -> EfiResult<NonNull<I>> {
  let mut interface: *mut I = NULL_MUT();

  let status = unsafe {
    get_boot_services().LocateProtocol(
      protocol,
      NULL(),
      addr_of_mut!(interface).cast(),
    )
  };

  status.to_result(|| NonNull::new(interface).ok_or(EFI_UNSUPPORTED))?
}

/// Retrieves the interface of the specified protocol from a handle.
///
/// Returns a non-null pointer to the protocol interface on success, or an error
/// if [`HandleProtocol()`] fails or returns a null interface.
///
/// [`HandleProtocol()`]: uefi_bindings::tables::boot::EFI_HANDLE_PROTOCOL
///
/// # Safety
///
/// The caller must ensure that `I` correctly represents the specified protocol
/// interface and that the returned pointer is not used after the interface
/// becomes invalid.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn handle_protocol<I>(
  handle: EFI_HANDLE,
  protocol: &EFI_GUID,
) -> EfiResult<NonNull<I>> {
  let mut interface: *mut I = NULL_MUT();

  // ⚠️ WARNING:
  // First casting to `c_void` and then taking a mutable reference
  // (`&mut (text_out.cast::<VOID>())`) creates a reference to a
  // temporary value. The original `text_out` will be not modified.
  let status = unsafe {
    get_boot_services().HandleProtocol(
      handle, // clippy::not_unsafe_ptr_arg_deref
      protocol,
      addr_of_mut!(interface).cast(),
    )
  };

  status.to_result(|| NonNull::new(interface).ok_or(EFI_UNSUPPORTED))?
}
