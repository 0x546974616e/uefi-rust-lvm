use {core::fmt, uefi_utils::const_assert};

/// A 32-bit unsigned integer stored as four bytes in little-endian order.
///
/// `UnalignedU32` provides a way to store a `u32` without requiring
/// 4-byte memory alignment. This is useful when working with packed
/// structures or binary data where values may not be naturally aligned.
///
/// Note that unaligned access is not safe. Some architectures (such as x86
/// and x64) can work with unaligned values (albeit slowly), while others
/// (such as ARM, POWER) cannot.
///
/// # Examples
///
/// ```rust
/// # use uefi_disk::primitive::UnalignedLeU32;
/// let value = UnalignedLeU32([0x78, 0x56, 0x34, 0x12]);
/// assert_eq!(value.get(), 0x12345678);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct UnalignedLeU32(pub [u8; size_of::<u32>()]);

const_assert!(align_of::<UnalignedLeU32>() == 1);

impl UnalignedLeU32 {
  #[inline]
  #[must_use]
  pub const fn get(self) -> u32 {
    u32::from_le_bytes(self.0)
  }
}

impl From<u32> for UnalignedLeU32 {
  fn from(value: u32) -> UnalignedLeU32 {
    UnalignedLeU32(value.to_le_bytes())
  }
}

impl fmt::Debug for UnalignedLeU32 {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.get().fmt(formatter)
  }
}
