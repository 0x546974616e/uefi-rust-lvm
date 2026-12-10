// GUID
// Header
// Entry
// CRC

use {
  crate::primitive::{U32Le, U64Le},
  ::core::fmt,
  uefi_bindings::guid::EFI_GUID,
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
    <EFI_GUID as fmt::Debug>::fmt(&self.0, formatter)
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
  pub revision: U32Le,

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
  pub reserved: [u8; 4],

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
  _reserved: (),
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
}
