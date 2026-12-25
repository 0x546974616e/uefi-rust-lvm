use {
  crate::globals::try_get_boot_services,
  ::core::{ops::Deref, slice},
};

/// An owned UEFI pool allocation.
///
/// # Description
///
/// The allocation is released through UEFI Boot Services [`FreePool()`] when
/// dropped. A null pointer represents an empty allocation and is not freed.
///
/// [`FreePool()`]: uefi_bindings::tables::boot::EFI_FREE_POOL
#[repr(transparent)]
#[derive(Debug, PartialEq, Eq)]
pub struct Owned<T>(*const T);

impl<T> Owned<T> {
  /// Takes ownership of a UEFI pool allocation.
  ///
  /// # Safety
  ///
  /// `pointer` must be null or point to a valid UEFI pool allocation that:
  ///
  /// - Is properly aligned for `T`.
  /// - Is exclusively owned by the caller.
  /// - Is compatible with UEFI `FreePool()`.
  /// - Has not already been freed and will not be freed independently.
  ///
  /// The allocation must remain valid until ownership is transferred or the
  /// owner is dropped.
  pub unsafe fn new_unchecked(pointer: *const T) -> Self {
    Self(pointer)
  }

  /// Returns whether the owned pointer is null.
  #[inline]
  pub const fn is_null(&self) -> bool {
    self.0.is_null()
  }

  /// Returns the raw pointer without transferring ownership.
  ///
  /// # Description
  ///
  /// The returned pointer must not be used to free the allocation while this
  /// owner is still alive.
  pub const fn as_ptr(&self) -> *const T {
    self.0
  }

  /// Consumes the owner and returns the raw pointer.
  ///
  /// # Description
  ///
  /// Ownership is transferred to the caller, who becomes responsible for
  /// releasing the allocation.
  ///
  /// # Example
  ///
  /// ```rust,ignore
  /// let pointer = Owned::into_raw(allocation);
  /// // The caller now owns `pointer`.
  /// ```
  #[must_use = "losing the resource will leak it"]
  pub fn into_raw(owned: Self) -> *const T {
    let owned = ::core::mem::ManuallyDrop::new(owned);
    owned.as_ptr()
  }
}

impl<T> Drop for Owned<T> {
  fn drop(&mut self) {
    if self.0.is_null() {
      return;
    }

    // Boot Services may no longer be available during shutdown.
    // Cleanup failures are intentionally ignored.
    if let Some(boot_services) = try_get_boot_services() {
      let _status = unsafe { boot_services.FreePool(self.0.cast()) };
    }
  }
}

/// An owned UEFI pool allocation containing an array of elements.
///
/// # Description
///
/// Provides slice access through [`Deref`] and [`AsRef`]. The underlying
/// allocation is released through UEFI [`FreePool()`] when dropped.
///
/// **Note:** Elements are not individually dropped. This type is intended for
/// allocations containing values that do not require Rust destructors, such as
/// UEFI-provided data.
///
/// [`FreePool()`]: uefi_bindings::tables::boot::EFI_FREE_POOL
///
/// # Examples
///
/// ```rust,ignore
/// // SAFETY: `pointer` points to a valid UEFI pool allocation containing
/// // `count` initialized elements and is exclusively owned by this instance.
/// let array = unsafe { OwnedArray::new_unchecked(pointer, count) };
///
/// for element in array.iter() {
///   // Access elements through slice methods.
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct OwnedArray<T> {
  buffer: Owned<T>,
  count: usize,
}

impl<T> OwnedArray<T> {
  /// Creates an owned array from a UEFI pool allocation.
  ///
  /// # Safety
  ///
  /// `pointer` must be null if `count` is zero and non-null otherwise. When
  /// `count` is nonzero, the allocation must:
  ///
  /// - Contain at least `count` initialized elements of type `T`.
  /// - Be properly aligned for `T`.
  /// - Be exclusively owned by this instance.
  /// - Be compatible with UEFI `FreePool()`.
  ///
  /// The elements must remain valid and initialized for the lifetime of this
  /// owner. Note that elements are not dropped individually when the allocation
  /// is released.
  #[inline]
  pub unsafe fn new_unchecked(pointer: *const T, count: usize) -> Self {
    Self {
      buffer: unsafe { Owned::new_unchecked(pointer) },
      count,
    }
  }

  /// Returns the number of elements in the array.
  #[inline]
  pub const fn len(&self) -> usize {
    self.count
  }

  /// Returns whether the array contains no elements.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    self.count == 0
  }

  /// Returns the array as a slice.
  #[inline]
  pub const fn as_slice(&self) -> &[T] {
    if self.is_empty() {
      return &[];
    }

    // SAFETY: Guaranteed by the constructor's safety contract.
    unsafe { slice::from_raw_parts(self.buffer.as_ptr(), self.count) }
  }
}

impl<T> AsRef<[T]> for OwnedArray<T> {
  #[inline]
  fn as_ref(&self) -> &[T] {
    self.as_slice()
  }
}

impl<T> Deref for OwnedArray<T> {
  type Target = [T];
  #[inline]
  fn deref(&self) -> &Self::Target {
    self.as_slice()
  }
}
