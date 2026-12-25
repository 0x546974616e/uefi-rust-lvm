use uefi_bindings::status::EFI_STATUS;

/// Result type for operations returning an EFI status code.
pub type EfiResult<T> = Result<T, EFI_STATUS>;

/// Extension methods for converting EFI status codes into Rust results.
pub trait EfiStatusExt {
  /// Converts an EFI status into a result.
  ///
  /// The closure is evaluated only if the status indicates success. EFI
  /// warnings are considered successful, as defined by `is_error()`.
  ///
  /// # Example
  ///
  /// ```rust
  /// use uefi_runtime::result::EfiStatusExt;
  /// # use uefi_bindings::status::{EFI_SUCCESS, EFI_NOT_FOUND};
  /// assert_eq!(EFI_SUCCESS.to_result(|| 1337), Ok(1337));
  /// assert_eq!(EFI_NOT_FOUND.to_result(|| "Found"), Err(EFI_NOT_FOUND));
  /// ```
  fn to_result<T>(self, f: impl FnOnce() -> T) -> EfiResult<T>;
}

impl EfiStatusExt for EFI_STATUS {
  #[inline]
  fn to_result<T>(self, f: impl FnOnce() -> T) -> EfiResult<T> {
    if self.is_error() { Err(self) } else { Ok(f()) }
  }
}
