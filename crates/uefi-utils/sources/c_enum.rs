/// Defines a C-style enumeration as a transparent wrapper around an integer
/// type.
///
/// # Description
///
/// Unlike a Rust `enum`, this macro generates a newtype struct that can
/// represent any value of the underlying integer type, including values not
/// explicitly defined as variants. This is useful for working with C enums and
/// other integer-based constants where unknown values must be preserved.
///
/// # Example
///
/// ```rust
/// # use uefi_utils::c_enum;
/// # use std::string::ToString;
/// c_enum! {
///   #format("0x{:02X?}")
///   pub enum ProtocolNumbers = u8 {
///     /// Internet Control Message (RFC 792)
///     ICMP = 0x01,
///     /// Transmission Control (RFC 9293)
///     TCP = 0x06,
///     /// User Datagram (RFC 768)
///     UDP = 0x11,
///   }
/// }
///
/// let protocol = ProtocolNumbers(0x84);
/// assert_eq!(protocol.to_string(), "Unknown(0x84)");
/// assert_eq!(ICMP.to_string(), "ICMP(0x01)");
/// assert_eq!(TCP, ProtocolNumbers(6));
/// assert_eq!(UDP, 17);
/// ```
#[macro_export]
macro_rules! c_enum {
  (
    $(#[$ENUM_ATTRIBUTE:meta])*
    $(#format($FORMAT:literal))?
    $VISIBILITY:vis enum $NAME:ident = $TYPE:ty {
      $(
        $(#[$VARIANT_ATTRIBUTE:meta])*
        $VARIANT:ident = $VALUE:literal
      ),* $(,)?
    }
  ) => {
    #[repr(transparent)]
    $(#[$ENUM_ATTRIBUTE])*
    #[derive(Default, PartialEq, Eq)]
    $VISIBILITY struct $NAME(pub $TYPE);

    $(
      $(#[$VARIANT_ATTRIBUTE])*
      $VISIBILITY const $VARIANT: $NAME = $NAME($VALUE);
    )*

    impl ::core::cmp::PartialEq<$TYPE> for $NAME {
      fn eq(&self, value: &$TYPE) -> bool {
        self.0.eq(value)
      }
    }

    impl ::core::fmt::Debug for $NAME {
      /// Formats the value using its constant name and numeric value.
      fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        write!(f, concat!( "{}(", $crate::c_enum!(@format $($FORMAT)?), ")"),
          match *self {
            $($VARIANT => stringify!($VARIANT),)*
            _ => "Unknown", // stringify!($NAME)
          },
          self.0
        )
      }
    }

    impl ::core::fmt::Display for $NAME {
      /// Formats the value using the same representation as [`Debug`].
      fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::fmt::Debug::fmt(self, f)
      }
    }
  };

  (@format $FORMAT:literal) => { $FORMAT };
  (@format) => { "{}" };
}
