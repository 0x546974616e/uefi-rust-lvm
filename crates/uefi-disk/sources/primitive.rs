use {core::fmt, uefi_utils::const_assert};

/// A 32-bit unsigned integer stored as four bytes in little-endian order.
///
/// `U32Le` provides a way to store a `u32` without requiring 4-byte memory
/// alignment. This is useful when working with packed structures or binary
/// data where values may not be naturally aligned.
///
/// Note that unaligned access is not safe. Some architectures (such as x86
/// and x64) can work with unaligned values (albeit slowly), while others
/// (such as ARM, POWER) cannot.
///
/// # Examples
///
/// ```rust
/// # use uefi_disk::primitive::U32Le;
/// let value = U32Le([0x78, 0x56, 0x34, 0x12]);
/// assert_eq!(value.get(), 0x12345678);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct U32Le(pub [u8; size_of::<u32>()]);
const_assert!(align_of::<U32Le>() == 1);

impl U32Le {
  #[inline]
  #[must_use]
  pub const fn get(self) -> u32 {
    u32::from_le_bytes(self.0)
  }

  pub const fn from_u32(value: u32) -> U32Le {
    U32Le(value.to_le_bytes())
  }
}

impl From<u32> for U32Le {
  fn from(value: u32) -> U32Le {
    U32Le(value.to_le_bytes())
  }
}

impl fmt::Debug for U32Le {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.get().fmt(formatter)
  }
}

/// A 64-bit unsigned integer stored as eight bytes in little-endian order.
///
/// `U64Le` provides a way to store a `u64` without requiring 8-byte memory
/// alignment. This is useful when working with packed structures or binary
/// data where values may not be naturally aligned.
///
/// Note that unaligned access is not safe. Some architectures (such as x86
/// and x64) can work with unaligned values (albeit slowly), while others
/// (such as ARM, POWER) cannot.
///
/// # Examples
///
/// ```rust
/// # use uefi_disk::primitive::U64Le;
/// let value = U64Le([0xF0, 0xDE, 0xBC, 0x9A, 0x78, 0x56, 0x34, 0x12]);
/// assert_eq!(value.get(), 0x123456789ABCDEF0);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct U64Le(pub [u8; size_of::<u64>()]);
const_assert!(align_of::<U64Le>() == 1);

impl U64Le {
  #[inline]
  #[must_use]
  pub const fn get(self) -> u64 {
    u64::from_le_bytes(self.0)
  }

  pub const fn from_bytes(bytes: [u8; size_of::<u64>()]) -> Self {
    U64Le(bytes)
  }
}

impl From<u64> for U64Le {
  fn from(value: u64) -> U64Le {
    U64Le(value.to_le_bytes())
  }
}

impl fmt::Debug for U64Le {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.get().fmt(formatter)
  }
}
