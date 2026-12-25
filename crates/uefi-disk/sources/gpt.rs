// GUID
// Header
// Entry
// CRC

use {
  crate::primitive::{U32Le, U64Le},
  ::core::{fmt, ptr, slice},
  uefi_bindings::guid::EFI_GUID,
  uefi_utils::calculate_crc32,
};

/// EFI Partition Table Signature: "EFI PART".
pub const GPT_HEADER_SIGNATURE: U64Le = U64Le::from_bytes(*b"EFI PART");

/// TODO
pub const GPT_HEADER_REVISION: U32Le = U32Le::from_u32(0x00010000);

#[repr(transparent)]
#[allow(non_camel_case_types)]
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct GPT_GUID(EFI_GUID);

impl fmt::Debug for GPT_GUID {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Debug::fmt(&self.0, formatter)
  }
}

/// A wrapper around a little-endian 32-bit [GPT revision value][revision].
///
/// [revision]: uefi_bindings::tables::header::EFI_TABLE_HEADER::Revision
///
/// # Description
///
/// The upper 16 bits store the major revision, and the lower 16 bits store the
/// minor revision. The minor revision is split into two decimal parts: the
/// upper digits (`minor / 10`) and the lowest digit (`minor % 10`). It is
/// formatted as `{major}.{minor_upper}` when the lowest digit is zero, or as
/// `{major}.{minor_upper}.{minor_lowest}` otherwise.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct GPT_REVISION(U32Le);

impl GPT_REVISION {
  /// Creates a revision from its raw 32-bit value.
  ///
  /// # Description
  ///
  /// The upper 16 bits contain the major revision, and the lower 16 bits
  /// contain the minor revision.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::gpt::GPT_REVISION;
  /// let revision = GPT_REVISION::from_u32((2 << 16) | 113);
  /// assert_eq!(revision.to_string(), "2.11.3");
  /// ```
  pub const fn from_u32(revision: u32) -> Self {
    Self(U32Le::from_u32(revision))
  }

  /// Creates a revision from its major and minor components.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::gpt::GPT_REVISION;
  /// let revision = GPT_REVISION::from_major_minor(2, 110);
  /// assert_eq!(revision.to_string(), "2.11");
  /// ```
  pub const fn from_major_minor(major: u16, minor: u16) -> Self {
    Self::from_u32(((major as u32) << 16) | (minor as u32))
  }

  /// Returns the revision in native-endian format.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::gpt::GPT_REVISION;
  /// let revision = GPT_REVISION::from_major_minor(1, 0);
  /// assert_eq!(revision.get(), 0x00010000);
  /// ```
  pub const fn get(&self) -> u32 {
    self.0.get()
  }

  /// Returns the major revision.
  pub const fn major(&self) -> u16 {
    (self.0.get() >> 16) as u16
  }

  /// Returns the minor revision.
  pub const fn minor(&self) -> u16 {
    self.0.get() as u16
  }
}

impl fmt::Debug for GPT_REVISION {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let major_revision = self.major();
    let minor_revision = self.minor();
    let minor_upper_digits = minor_revision / 10;
    let minor_lowest_digit = minor_revision % 10;

    if minor_lowest_digit == 0 {
      write!(formatter, "{major_revision}.{minor_upper_digits}")
    } else {
      write!(
        formatter,
        "{major_revision}.{minor_upper_digits}.{minor_lowest_digit}",
      )
    }
  }
}

impl fmt::Display for GPT_REVISION {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Debug::fmt(&self, formatter)
  }
}

/// # Note
///
/// The first fields is EFI_TABLE_HEADER.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GptHeader {
  /// Identifies EFI-compatible partition table header.
  ///
  /// This value must contain the ASCII string "EFI PART", encoded with the
  /// 64-bit constant `0x5452415020494645` ([`GPT_HEADER_SIGNATURE`]).
  pub signature: U64Le,

  /// The revision number for this header.
  ///
  /// This revision value is not related to the UEFI Specification version.
  /// This header is version 1.0, so the correct value is `0x00010000`.
  pub revision: GPT_REVISION,

  /// Size in bytes of the GPT Header.
  ///
  /// The `header_size` must be greater than or equal to 92 and must be less
  /// than or equal to the logical block size.
  pub header_size: U32Le,

  /// CRC32 checksum for the GPT Header structure.
  ///
  /// This value is computed by setting this field to 0, and computing the
  /// 32-bit CRC for `header_size` bytes.
  pub header_crc_32: U32Le,

  /// Must be zero.
  pub reserved: U32Le,

  /// The LBA that contains this data structure.
  pub my_lba: U64Le,

  /// LBA address of the alternate GPT Header.
  pub alternate_lba: U64Le,

  /// The first usable logical block that may be used by a partition described
  /// by a GUID Partition Entry.
  pub first_usable_lba: U64Le,

  /// The last usable logical block that may be used by a partition described
  /// by a GUID Partition Entry.
  pub last_usable_lba: U64Le,

  /// GUID that can be used to uniquely identify the disk.
  pub disk_guid: GPT_GUID,

  /// The starting LBA of the GUID Partition Entry array.
  pub partition_entry_lba: U64Le,

  /// The number of Partition Entries in the GUID Partition Entry array.
  pub number_of_partition_entries: U32Le,

  /// The size, in bytes, of each the GUID Partition Entry structures in the
  /// GUID Partition Entry array.
  ///
  /// This field shall be set to a value of `128 × 2n` where `n` is an integer
  /// greater than or equal to zero (e.g., 128, 256, 512, etc.). NOTE: Previous
  /// versions of this specification allowed any multiple of 8.
  pub size_of_partition_entry: U32Le,

  /// The CRC32 of the GUID Partition Entry array.
  ///
  /// Starts at `partition_entry_lba` and is computed over a byte length of
  /// `number_of_partition_entries` × `size_of_partition_entry`.
  pub partition_entry_array_crc_32: U32Le,

  /// The rest of the block is reserved by UEFI and must be zero.
  #[cfg(not(all()))]
  _reserved: (),
}

impl GptHeader {
  /// Returns a byte slice representing the raw in-memory contents of the GPT
  /// header.
  ///
  /// The returned slice has a length equal to the size of `GptHeader`.
  pub const fn as_bytes(&self) -> &[u8] {
    unsafe {
      slice::from_raw_parts(ptr::from_ref(self).cast::<u8>(), size_of::<Self>())
    }
  }

  /// Computes the CRC-32 checksum of the GPT header.
  ///
  /// The `header_crc_32` field is set to zero before computing the checksum,
  /// as required by the GPT specification.
  pub fn compute_crc(&self) -> u32 {
    calculate_crc32(
      GptHeader {
        header_crc_32: 0.into(),
        ..*self
      }
      .as_bytes(),
    )
  }

  pub fn validate() {
    // TODO ?
  }
}

struct Gpt;

impl Gpt {
  /// TODO
  ///
  /// ## GPT disk layout with protective MBR
  ///
  /// ```txt
  ///  LBA 0      ╭╴╴╴╴╴╴╴╴╴╮╴╴╴╴╴╴╴╴╮╴╴╴╴╴╴╴╴╴╴╴╴╴╴╮          LBA z
  /// ┌──────┬────o────┬─┬──v──┬─────v─────┬──┬─────v─────┬─┬────────┐
  /// │ PMBR │ Primary │ │ ESP │ Partition │  │ Partition │ │ Backup │
  /// │      │   GPT   │ │     │           │  │           │ │  GPT   │
  /// │      ├─────────┴─┴─────┴───────────┴──┴───────────┴─┴────────┤
  /// │      │               GPT Protective Partition                │
  /// └───o──┴───────────────────────^───────────────────────────────┘
  ///     ╰╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╯
  /// ```
  ///
  /// ## GPT disk layout with protective MBR on a diskwith capacity > LBA `0xFFFFFFFF`
  ///
  /// ```txt
  ///  LBA 0      ╭╴╴╴╴╴╴╴╴╴╮╴╴╴╴╴╴╴╴╮╴╴╴╴╴╴╴╴╴╴╴╴╴╴╮          LBA z
  /// ┌──────┬────o────┬─┬──v──┬─────v─────┬──┬─────v─────┬─┬────────┐
  /// │ PMBR │ Primary │ │ ESP │ Partition │  │ Partition │ │ Backup │
  /// │      │   GPT   │ │     │           │  │           │ │  GPT   │
  /// │      ├─────────┴─┴─────┴───────────┴──┴─────┬─────┴─┴────────┤
  /// │      │       GPT Protective Partition       │                │
  /// └───o──┴──────────────────^───────────────────┼────────────────┘
  ///     ╰╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╯     LBA 0xFFFFFFFF
  /// ```
  fn dada() {}

  ///
  /// ```txt
  ///  partition table
  ///
  ///  Part
  ///  itio
  ///  n ta
  ///  ble
  ///
  ///
  /// ```
  fn fafa() {}
}
