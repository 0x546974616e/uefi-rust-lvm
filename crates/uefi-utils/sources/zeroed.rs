/// A type whose zero-initialized representation is valid.
///
/// # Safety
///
/// Implementors must ensure that calling [`core::mem::zeroed()`] for the type
/// produces a valid value. Violating this requirement results in undefined
/// behavior.
pub unsafe trait IsZeroed: Sized + Eq {
  /// Checks whether this value is equal to its zero-initialized value.
  ///
  /// # Example
  ///
  /// ```rust
  /// use uefi_utils::IsZeroed;
  /// let value = [0x0u8, 0x0, 0x0];
  /// assert!(value.is_zeroed());
  /// ```
  fn is_zeroed(&self) -> bool {
    *self == unsafe { core::mem::zeroed() }
  }
}

macro_rules! impl_zeroed {
  ($($TYPE:ty),*) => {
    // TODO: Allows `impl const Trait for T` syntax.
    // https://github.com/rust-lang/rust/issues/143874
    $(unsafe impl<const N: usize> IsZeroed for [$TYPE; N] {})*
  }
}

#[allow(unused)]
pub fn is_zeroed<T: IsZeroed>(value: &T) -> bool {
  *value == unsafe { core::mem::zeroed() }
}

impl_zeroed!(u8, u16, u32, u64);
