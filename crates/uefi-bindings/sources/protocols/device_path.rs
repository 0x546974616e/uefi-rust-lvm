use crate::{BOOLEAN, CHAR16, VOID};

uefi_guid! {
  #[version(2.11, "10.2")]
  /// Device path protocol.
  pub const EFI_DEVICE_PATH_PROTOCOL_GUID =
    "09576E91-6D3F-11D2-8E39-00A0C969723B";
}

/// Device path protocol.
///
/// # Description
///
/// This protocol can be used on any device handle to obtain generic
/// path/location information concerning the physical device or logical device.
/// If the handle does not logically map to a physical device, the handle may
/// not necessarily support the device path protocol. The device path describes
/// the location of the device the handle is for. The size of the Device Path
/// can be determined from the structures that make up the Device Path.
///
/// The device path protocol itself is an opaque structure:
///
/// ```c
/// struct EFI_DEVICE_PATH_PROTOCOL {
///   UINT8 Type;
///   UINT8 SubType;
///   UINT8 Length[2];
/// };
/// ```
#[doc = ""]
#[doc = uefi_version!(2.11, "10.2")]
pub type EFI_DEVICE_PATH_PROTOCOL = VOID;

uefi_guid! {
  #[version(2.11, "10.6.2")]
  /// Device path protocol.
  pub const EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID  =
    "8B843E20-8132-4852-90CC-551A4E4A7F1C";
}

uefi_function! {
  #[version(2.11, "10.6.3")]
  /// Convert a device node to its text representation.
  ///
  /// # Parameters
  ///
  /// * `DevicePath`     - Points to the device node to be converted.
  /// * `DisplayOnly`    - If `DisplayOnly` is `TRUE`, then the shorter text
  ///                      representation of the display node is used, where
  ///                      applicable. If `DisplayOnly` is `FALSE`, then the
  ///                      longer text representation of the display node is
  ///                      used.
  /// * `AllowShortcuts` - If `AllowShortcuts` is `TRUE`, then the shortcut
  ///                      forms of text representation for a device node can be
  ///                      used, where applicable.
  ///
  /// # Description
  ///
  /// The `ConvertDeviceNodeToText` function converts a device node to its text
  /// representation and copies it into a newly allocated buffer.
  ///
  /// The `DisplayOnly` parameter controls whether the longer (parseable) or
  /// shorter (display-only) form of the conversion is used.
  ///
  /// The `AllowShortcuts` is `FALSE`, then the shortcut forms of text
  /// representation for a device node cannot be used. A shortcut form is one
  /// which uses information other than the type or subtype.
  ///
  /// The memory is allocated from EFI boot services memory. It is the
  /// responsibility of the caller to free the memory allocated.
  ///
  /// # Returns
  ///
  /// This function returns the pointer to the allocated text representation of
  /// the device node data or else `NULL` if `DeviceNode` was `NULL` or there
  /// was insufficient memory.
  pub fn EFI_DEVICE_PATH_TO_TEXT_NODE
    for EFI_DEVICE_PATH_TO_TEXT_PROTOCOL::ConvertDeviceNodeToText(
      #[in] DeviceNode: *const EFI_DEVICE_PATH_PROTOCOL,
      #[in] DisplayOnly: BOOLEAN,
      #[in] AllowShortcuts: BOOLEAN,
    ) -> *const CHAR16;
}

uefi_function! {
  #[version(2.11, "10.6.4")]
  /// Convert a device path to its text representation.
  ///
  /// # Parameters
  ///
  /// * `DevicePath`     - Points to the device path to be converted.
  /// * `DisplayOnly`    - If `DisplayOnly` is `TRUE`, then the shorter text
  ///                      representation of the display node is used, where
  ///                      applicable. If `DisplayOnly` is `FALSE`, then the
  ///                      longer text representation of the display node is
  ///                      used.
  /// * `AllowShortcuts` - The `AllowShortcuts` is `FALSE`, then the shortcut
  ///                      forms of text representation for a device node cannot
  ///                      be used.
  ///
  /// # Description
  ///
  /// This function converts a device path into its text representation and
  /// copies it into an allocated buffer.
  ///
  /// The `DisplayOnly` parameter controls whether the longer (parseable) or
  /// shorter (display-only) form of the conversion is used.
  ///
  /// The `AllowShortcuts` is `FALSE`, then the shortcut forms of text
  /// representation for a device node cannot be used. A shortcut form is one
  /// which uses information other than the type or subtype.
  ///
  /// The memory is allocated from EFI boot services memory. It is the
  /// responsibility of the caller to free the memory allocated.
  ///
  /// # Returns
  ///
  /// This function returns a pointer to the allocated text representation of
  /// the device node or `NULL` if `DevicePath` was `NULL` or there was
  /// insufficient memory.
  ///
  pub fn EFI_DEVICE_PATH_TO_TEXT_PATH
    for EFI_DEVICE_PATH_TO_TEXT_PROTOCOL::ConvertDevicePathToText(
      #[in] DevicePath: *const EFI_DEVICE_PATH_PROTOCOL,
      #[in] DisplayOnly: BOOLEAN,
      #[in] AllowShortcuts: BOOLEAN,
    ) -> *const CHAR16;
}

uefi_struct! {
  #[version(2.11, "10.6.2")]
  /// Convert device nodes and paths to text.
  ///
  /// # Description
  ///
  /// The `EFI_DEVICE_PATH_TO_TEXT_PROTOCOL` provides common utility functions
  /// for converting device nodes and device paths to a text representation.
  pub struct EFI_DEVICE_PATH_TO_TEXT_PROTOCOL {
    /// Converts a device node to text.
    ConvertDeviceNodeToText: #[function] EFI_DEVICE_PATH_TO_TEXT_NODE,

    /// Converts a device path to text.
    ConvertDevicePathToText: #[function] EFI_DEVICE_PATH_TO_TEXT_PATH,
  }
}
