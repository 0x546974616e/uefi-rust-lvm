use {
  crate::{
    handle::{
      OwnedHandles, handle_protocol, locate_handle_buffer, locate_protocol,
    },
    result::EfiResult,
  },
  ::core::ptr::NonNull,
  uefi_bindings::{
    guid::{self, EFI_GUID},
    protocols,
    types::EFI_HANDLE,
  },
};

/// Implements a typed wrapper around an EFI protocol.
///
/// # Description
///
/// Each generated type provides convenient access to the corresponding protocol
/// through its GUID and protocol interface type. The generated methods support:
///
/// - Enumerating handles that support the protocol.
/// - Locating a protocol interface in the system.
/// - Retrieving a protocol interface from a specific handle.
macro_rules! impl_protocol {
  (
    $(#[$ATTRIBUTE:meta])*
    $NAME:ident {
      Guid: $GUID:expr,
      Protocol: $PROTOCOL:ty $(,)?
    }
  ) => {
    $(#[$ATTRIBUTE])*
    pub struct $NAME;

    impl $NAME {
      /// GUID identifying this EFI protocol.
      pub const GUID: &'static EFI_GUID = &$GUID;

      /// Returns all handles supporting this protocol.
      #[must_use]
      pub fn locate_handle_buffer() -> EfiResult<OwnedHandles> {
        locate_handle_buffer(Self::GUID)
      }

      /// Locates an instance of this protocol in the system.
      #[must_use]
      pub fn locate_protocol() -> EfiResult<NonNull<$PROTOCOL>> {
        locate_protocol(Self::GUID)
      }

      /// Locates an instance of this protocol in the system.
      #[must_use]
      pub fn locate_protocol_as_ref() -> EfiResult<&'static $PROTOCOL> {
        let interface = locate_protocol(Self::GUID)?;
        Ok(unsafe { interface.as_ref() })
      }

      /// Retrieves this protocol interface from a specific handle.
      #[must_use]
      pub fn handle_protocol(
        handle: EFI_HANDLE,
      ) -> EfiResult<NonNull<$PROTOCOL>> {
        handle_protocol(handle, Self::GUID)
      }

      /// Retrieves this protocol interface from a specific handle.
      #[must_use]
      pub fn handle_protocol_as_ref(
        handle: &EFI_HANDLE,
      ) -> EfiResult<&$PROTOCOL> {
        let interface = handle_protocol(*handle, Self::GUID)?;
        Ok(unsafe { interface.as_ref() })
      }
    }
  };
}

impl_protocol! {
  /// UEFI Simple Text Output Protocol.
  ///
  /// Provides access to text output functionality, such as writing characters
  /// and managing the console display.
  TextOutput {
    Guid: guid::EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL_GUID,
    Protocol: protocols::text_output::EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL,
  }
}

impl_protocol! {
  /// UEFI Block I/O Protocol.
  ///
  /// Provides block-level access to a device, allowing clients to read and
  /// write fixed-size blocks of data.
  BlockIo {
    Guid: guid::EFI_BLOCK_IO_PROTOCOL_GUID,
    Protocol: protocols::block_io::EFI_BLOCK_IO_PROTOCOL,
  }
}

impl_protocol! {
  /// UEFI Device Path Protocol.
  ///
  /// Represents the location of a device in the UEFI device hierarchy. Device
  /// paths describe how to identify and access devices.
  DevicePath {
    Guid: guid::EFI_DEVICE_PATH_PROTOCOL_GUID,
    Protocol: protocols::device_path::EFI_DEVICE_PATH_PROTOCOL,
  }
}

impl_protocol! {
  /// UEFI Device Path To Text Protocol.
  ///
  /// Provides functionality for converting device paths into human-readable
  /// text representations.
  DevicePathToText {
    Guid: guid::EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID,
    Protocol: protocols::device_path::EFI_DEVICE_PATH_TO_TEXT_PROTOCOL,
  }
}
