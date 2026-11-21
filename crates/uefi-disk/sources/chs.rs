use core::fmt;

/// Highest cylinder representable in the packed 10-bit CHS cylinder field.
///
/// The MBR CHS format allocates 10 bits to the cylinder number, allowing values
/// from 0 to 1023. This limit is imposed by the on-disk encoding, regardless
/// of the integer type used to represent the decoded cylinder.
pub const CHS_MAX_CYLINDER: u16 = 1023;

/// Conventional CHS overflow marker with Head 255, Sector 63, Cylinder 1023.
///
/// Used in MBR partition entries when the partition address exceeds the
/// representable CHS addressing range.
pub const CHS_OVERFLOW_MARKER_FF: Chs = Chs::from_raw([0xFF, 0xFF, 0xFF]);

/// Conventional CHS overflow marker with Head 254, Sector 63, Cylinder 1023.
///
/// Used in MBR partition entries when the partition address exceeds the
/// representable CHS addressing range.
pub const CHS_OVERFLOW_MARKER_FE: Chs = Chs::from_raw([0xFE, 0xFF, 0xFF]);

/// De-facto standard LBA-assist geometry: 255 heads per cylinder.
///
/// Virtually every modern MBR partitioning tool (`fdisk`, *Windows*, `gparted`)
/// uses this when translating between CHS and LBA. Note that head numbers are
/// zero-indexed, so valid head values range from 0 to 254 under this geometry.
pub const STANDARD_HEADS_PER_CYLINDER: u8 = 255;

/// De-facto standard LBA-assist geometry: 63 sectors per track.
///
/// The sector number occupies 6 bits in the packed MBR CHS field. Sector
/// numbers are one-indexed, so valid values range from 1 to 63.
pub const STANDARD_SECTORS_PER_TRACK: u8 = 63;

/// Raw CHS (Cylinder-Head-Sector) address stored in the MBR partition table.
///
/// # Description
///
/// CHS addressing identifies a disk location using three coordinates:
///
/// - Cylinder (**C**): 10-bit, zero-indexed cylinder number (0-1023).
/// - Head (**H**): 8-bit, zero-indexed head number (0-255).
/// - Sector (**S**): 6-bit, one-indexed sector number (1-63).
///
/// # Byte Layout
///
/// The three bytes are packed as follows:
///
/// ```txt
/// ┌──────────┬──────────┬──────────┐
/// │  Byte 1  │  Byte 2  │  Byte 3  │
/// ├──────────┼──────────┼──────────┤
/// │ HHHHHHHH │ CCSSSSSS │ CCCCCCCC │
/// └──────────┴──────────┴──────────┘
/// ```
///
/// Reordering the bits thus yields:
///
/// ```txt
///    8 bits    6 bits     10 bits
/// ┌──────────┬────────┬────────────┐
/// │ HHHHHHHH │ SSSSSS │ CCCCCCCCCC │
/// ├──────────┼────────┼────────────┤
/// │   Head   │ Sector │  Cylinder  │
/// └──────────┴────────┴────────────┘
/// ```
///
/// # Examples
///
/// Decode a raw CHS address:
///
/// ```rust
/// # use uefi_disk::chs::Chs;
/// let chs = Chs::from_raw([0xFE, 0xFF, 0xFF]);
/// assert_eq!(chs.cylinder(), 1023);
/// assert_eq!(chs.head(), 254);
/// assert_eq!(chs.sector(), 63);
/// ```
///
/// The CHS address can also be converted to an LBA using a disk geometry:
///
/// ```rust
/// # use uefi_disk::chs::Chs;
/// let chs = Chs::from_raw([0x00, 0x02, 0x00]);
/// assert_eq!(chs.to_lba(255, 63), Some(1));
/// assert_eq!(chs.to_standard_lba(), Some(1));
/// ```
#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct Chs([u8; 3]);

impl Chs {
  /// Creates a CHS address from its raw three-byte representation.
  ///
  /// # Description
  ///
  /// This function preserves the provided bytes without performing any
  /// validation or conversion.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// let chs = Chs::from_raw([0xFE, 0xFF, 0xFF]);
  /// assert_eq!(chs.cylinder(), 1023);
  /// assert_eq!(chs.head(), 254);
  /// assert_eq!(chs.sector(), 63);
  /// ```
  #[inline]
  #[must_use]
  pub const fn from_raw(bytes: [u8; 3]) -> Chs {
    Chs(bytes)
  }

  /// Creates a CHS address from its cylinder, head, and sector values.
  ///
  /// # Description
  ///
  /// The values are packed into the three-byte MBR partition table
  /// representation. No validation is performed, and bits outside the
  /// supported CHS ranges are truncated.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// let chs = Chs::from_values(1023, 254, 63);
  /// assert_eq!(chs, Chs::from_raw([0xFE, 0xFF, 0xFF]));
  /// ```
  #[must_use]
  // NOTE: Chs::from_values_unchecked()?
  pub const fn from_values(cylinder: u16, head: u8, sector: u8) -> Chs {
    let cylinder_high = (cylinder >> 2) & 0b1100_0000;
    let cylinder_low = cylinder & 0b1111_1111;
    let sector = sector & 0b0011_1111;

    Chs([head, cylinder_high as u8 | sector, cylinder_low as u8])
  }

  /// Returns the decoded cylinder number.
  ///
  /// # Description
  ///
  /// The 10-bit cylinder value is split across two bytes:
  ///
  /// - Bits 6–7 of the second byte contain the upper 2 bits.
  /// - Bits 0–7 of the third byte contain the lower 8 bits.
  ///
  /// The resulting value is 10 bits wide and ranges from 0 to 1023.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// let chs = Chs::from_raw([0x00, 0x80, 0xFE]);
  /// assert_eq!(chs.cylinder(), 766);
  /// ```
  #[inline]
  #[must_use]
  pub const fn cylinder(&self) -> u16 {
    ((self.0[1] as u16 & 0b1100_0000) << 2) | self.0[2] as u16
  }

  /// Returns the zero-indexed head number.
  ///
  /// # Description
  ///
  /// The head is stored directly in the first byte.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// let chs = Chs::from_raw([0xFE, 0x00, 0x00]);
  /// assert_eq!(chs.head(), 254);
  /// ```
  #[inline]
  #[must_use]
  pub const fn head(&self) -> u8 {
    self.0[0]
  }

  /// Returns the one-indexed sector number.
  ///
  /// # Description
  ///
  /// The sector occupies the lower six bits of the second byte. Valid sector
  /// numbers range from 1 to 63; zero is not a valid sector address.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// let chs = Chs::from_raw([0x00, 0x3E, 0x00]);
  /// assert_eq!(chs.sector(), 62);
  /// ```
  #[inline]
  #[must_use]
  pub const fn sector(&self) -> u8 {
    self.0[1] & 0b0011_1111
  }

  /// Returns `true` when the CHS field uses the all-zero unused convention.
  ///
  /// # Description
  ///
  /// LBA-only partitioning tools routinely zero CHS fields because they rely
  /// exclusively on LBA addressing. An unused CHS address is not necessarily an
  /// inconsistency.
  ///
  /// # Example
  ///
  /// ```
  /// # use uefi_disk::chs::Chs;
  /// assert!(Chs::from_raw([0x00, 0x00, 0x00]).is_unused());
  /// assert!(!Chs::from_raw([0x00, 0x02, 0x00]).is_unused());
  /// ```
  #[inline]
  #[must_use]
  pub const fn is_unused(self) -> bool {
    // NOTE: `self.0 == [0, 0, 0]` does not work in const fn.
    let [head, cylinder_sector, cylinder] = self.0;
    head == 0 && cylinder_sector == 0 && cylinder == 0
  }

  /// Returns `true` when the CHS field contains the conventional
  /// maximum-address overflow marker.
  ///
  /// # Description
  ///
  /// This marker is written when a partition's start or end address exceeds the
  /// CHS-addressable range. Two encodings are commonly encountered:
  ///
  /// - `[0xFE, 0xFF, 0xFF]`: Head 254, Sector 63, Cylinder 1023.
  /// - `[0xFF, 0xFF, 0xFF]`: Head 255, Sector 63, Cylinder 1023.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// assert!(Chs::from_raw([0xFE, 0xFF, 0xFF]).is_overflow_marker());
  /// assert!(Chs::from_raw([0xFF, 0xFF, 0xFF]).is_overflow_marker());
  /// assert!(!Chs::from_raw([0x00, 0x02, 0x00]).is_overflow_marker());
  /// ```
  #[must_use]
  pub const fn is_overflow_marker(self) -> bool {
    matches!(
      self,
      // (https://daniel.sedory.com/asm/mbr/PartTables.htm)
      // Traditional CHS overflow markers used when the partition endpoint
      // exceeds the representable CHS addressing range.
      CHS_OVERFLOW_MARKER_FE |
      CHS_OVERFLOW_MARKER_FF |

      // NOTE: Alternative saturation pattern observed with QEMU.
      // The cylinder is at the CHS maximum (1023), the sector is at its
      // maximum (63), but the head is only 15.
      // This is consistent with a legacy 16-head geometry (heads 0-15),
      // rather than the more common 255/256-head translation geometry.
      Chs([0x0F, 0xFF, 0xFF])
    )
  }

  /// Converts this CHS address to a logical block address (LBA).
  ///
  /// # Description
  ///
  /// Returns `None` when CHS indicates "not used" (all zeros).
  /// The resulting LBA is zero-indexed and calculated as:
  ///
  /// ```txt
  /// LBA = (C × HPC + H) × SPT + (S - 1)
  /// ```
  ///
  /// # Limitations
  ///
  /// CHS-to-LBA conversion depends on the disk geometry. The resulting address
  /// is therefore only meaningful when the supplied geometry matches the
  /// geometry used to interpret the disk.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// // Cylinder 0, Head 0, Sector 2.
  /// let chs = Chs::from_raw([0x00, 0x02, 0x00]);
  /// assert_eq!(chs.to_lba(16, 63), Some(1));
  /// ```
  #[must_use]
  pub const fn to_lba(
    self,
    heads_per_cylinder: u8,
    sectors_per_track: u8,
  ) -> Option<u32> {
    let sector = self.sector();
    if self.is_unused() || sector == 0 {
      return None;
    }

    Some(
      ((self.cylinder() as u32 * heads_per_cylinder as u32)
        + self.head() as u32)
        * sectors_per_track as u32
        + (sector as u32 - 1),
    )
  }

  /// Converts this CHS address to an LBA using the "standard" MBR geometry.
  ///
  /// # Description
  ///
  /// Uses the conventional LBA-assist geometry of 255 heads per cylinder
  /// and 63 sectors per track.
  ///
  /// This geometry is commonly used by modern MBR partitioning tools when
  /// translating between CHS and LBA addresses. It does not necessarily reflect
  /// the physical geometry of the disk.
  ///
  /// # Example
  ///
  /// ```rust
  /// # use uefi_disk::chs::Chs;
  /// // Cylinder 0, Head 0, Sector 2.
  /// let chs = Chs::from_raw([0x00, 0x02, 0x00]);
  /// assert_eq!(chs.to_standard_lba(), Some(1));
  /// ```
  #[inline]
  #[must_use]
  pub const fn to_standard_lba(self) -> Option<u32> {
    self.to_lba(STANDARD_HEADS_PER_CYLINDER, STANDARD_SECTORS_PER_TRACK)
  }
}

impl fmt::Debug for Chs {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    if self.is_unused() {
      return formatter.write_str("Unused");
    }

    if self.is_overflow_marker() {
      return write!(formatter, "Overflow({:02X})", self.head());
    }

    formatter
      .debug_tuple("CHS")
      .field(&self.cylinder())
      .field(&self.head())
      .field(&self.sector())
      .finish()
  }
}
