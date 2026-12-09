use {
  crate::{
    boot_code::{self, BootCodeId},
    chs::Chs,
    primitive::UnalignedLeU32,
  },
  core::{fmt, mem::replace},
  uefi_utils::{IsZeroed, c_enum, const_assert},
};

c_enum! {
  /// Indicates whether a partition is bootable.
  ///
  /// According to the MBR specification, `0x00` means inactive (not bootable)
  /// and `0x80` means active (bootable); any other value is invalid.
  #format("0x{:02X}")
  pub enum BootIndicator = u8 {
    /// Partition is not bootable.
    BOOT_INACTIVE = 0x00,
    /// Partition is bootable.
    BOOT_ACTIVE = 0x80,
  }
}

/// MBR boot signature (magic number).
///
/// This signature consists of the two bytes `0x55` and `0xAA`, stored at
/// offsets 510 and 511 of the MBR sector, respectively.
///
/// Its presence indicates that the sector contains a valid MBR boot signature.
/// It does not, by itself, guarantee that the boot code or partition table is
/// valid.
pub const MBR_MAGIC_BOOT_SIGNATURE: [u8; 2] = [0x55, 0xAA];

/// Master Boot Record
///
/// # Description
///
/// **Master Boot Record** (MBR) is the **first sector of a hard disk** and the
/// place where all the information about the disk and booting can be found. It
/// is the most essential part of the booting process. Along with the bootloader
/// program, MBR also contains details regarding the partitions of the hard
/// disk. The size of MBR is commonly less than or equal to **512 bytes**.
///
/// # Layout
///
/// ```txt
///                   ┏━━━━━━━━━━━━━━━━━━━━━━━━━┓
///                   ┃                         ┃
///   Bootstrap Code  ┃                         ┃
///   (Boot Loader)   ┃       [440 bytes]       ┃
///    [446 bytes]    ┃                         ┃
///                   ┃╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴┐╴╴╴╴╴╴╴╴╴┨
///                   ┃ Signature [4] ╎ RFU [2] ┃
/// ┌─────────────────╂───────────────┴─────────╂──────┐
/// │                 ┃ 1st Entry          [16] ┃      │
/// │                 ┃╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴┨      │
/// │                 ┃ 2nd Entry          [16] ┃      │
/// │                 ┃╴╴╴╴╴╴╴╴╴╴╴┐╴╴╴╴╴╴╴╴╴╴╴╴╴┚╴╴╴╴╴╴┤
/// │                 ┃ 3rd Entry ╎ Partition Flag [1] │
/// │ Partition Table ┃           ╎ Start CHS      [3] │
/// │   [64 bytes]    ┃           ╎ Partition Type [1] │
/// │                 ┃           ╎ End CHS        [3] │
/// │                 ┃           ╎ Start LBA      [4] │
/// │                 ┃           ╎ LBA Count      [4] │
/// │                 ┃╴╴╴╴╴╴╴╴╴╴╴┘╴╴╴╴╴╴╴╴╴╴╴╴╴┒╴╴╴╴╴╴┤
/// │                 ┃ 4th Entry          [16] ┃      │
/// └─────────────────╂────────────┬────────────╂──────┘
///   Boot Signature  ┃  0x55  [1] ╎  0xAA  [1] ┃
///   (Magic Number)  ┗━━━━━━━━━━━━┷━━━━━━━━━━━━┛
///     [2 bytes]
/// ```
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Mbr {
  /// First 440 bytes of the bootstrap code area.
  ///
  /// Contains executable code used during the initial boot process. The
  /// remaining 6 bytes of the traditional 446-byte bootstrap area are occupied
  /// by the disk signature and reserved field.
  pub boot_code: [u8; 440],

  /// Optional 32-bit disk signature at offset 440.
  ///
  /// This field is traditionally used by Windows NT-based operating systems to
  /// identify a disk.
  ///
  /// The value is stored as four raw bytes in little-endian order. Older MBR
  /// implementations may leave this field zeroed or contain arbitrary data.
  pub disk_signature: [u8; 4],

  /// Reserved bytes at offset 444.
  ///
  /// These two bytes are conventionally set to zero.
  pub reserved: [u8; 2],

  /// Partition table containing four primary partition entries.
  ///
  /// Each entry occupies 16 bytes and describes a primary partition or an
  /// extended partition. An unused partition entry is conventionally
  /// represented by an all-zero entry.
  pub partition_table: [MbrPartitionEntry; 4],

  /// Boot signature at offsets 510–511.
  ///
  /// Must contain [`MBR_MAGIC_BOOT_SIGNATURE`] (`[0x55, 0xAA]`) to be
  /// recognized as a valid MBR boot sector by conventional BIOS
  /// implementations.
  pub boot_signature: [u8; 2],
}

const_assert!(size_of::<Mbr>() == 512);

impl Mbr {
  #[must_use]
  pub fn boot_code_id(&self) -> BootCodeId {
    boot_code::identify_loader(&self.boot_code)
  }

  /// Determine if the MBR is a protective MBR.
  ///
  /// # Description
  ///
  /// For a bootable disk, a Protective MBR must be located at LBA 0 (i.e., the
  /// first logical block) of the disk if it is using the GPT disk layout. The
  /// Protective MBR precedes the GUID Partition Table Header to maintain
  /// compatibility with existing tools that do not understand GPT partition
  /// structures. The Protective MBR shall be defined as follows:
  ///
  /// - *BootCode*: Unused by UEFI systems. May be set to zero.
  /// - *DiskSignature*: Unused. Set to zero.
  /// - *Reserved*: Unused. Set to zero.
  /// - *Signature*: Set to [`0x55`, `0xAA`].
  ///
  /// One of the Partition Records shall be as defined in
  /// [`MbrPartitionEntry::is_gpt_protective()`], reserving the entire space on
  /// the disk after the Protective MBR itself for the GPT disk layout. The
  /// remaining Partition Records shall each be set to zeros.
  pub fn is_protective_mbr(&self) -> bool {
    if self.boot_signature != MBR_MAGIC_BOOT_SIGNATURE
      || !self.disk_signature.is_zeroed()
      || !self.reserved.is_zeroed()
    {
      return false;
    }

    let mut protective_found = false;
    self.partition_table.iter().all(|entry| {
      if entry.is_gpt_protective() {
        !replace(&mut protective_found, true)
      } else {
        entry.is_zeroed()
      }
    }) && protective_found
  }
}

/// MBR partition table entry.
///
/// # Description
///
/// Each MBR partition entry occupies exactly 16 bytes and describes a primary
/// or extended partition. Partition boundaries are represented using both CHS
/// (Cylinder-Head-Sector) and LBA (Logical Block Addressing) addressing
/// schemes. CHS fields are retained for compatibility with older BIOS
/// implementations. Modern software generally relies on the LBA fields.
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct MbrPartitionEntry {
  /// Boot indicator.
  ///
  /// Indicates whether the partition is marked as active:
  ///
  /// - `0x80`: Active (bootable).
  /// - `0x00`: Inactive.
  ///
  /// Other values are invalid according to the MBR specification. Only one
  /// primary partition should normally be marked active when using a
  /// conventional MBR boot process.
  pub boot_indicator: BootIndicator,

  /// Starting partition address in CHS (Cylinder-Head-Sector) format.
  ///
  /// Represents the location of the first sector of the partition using the
  /// legacy BIOS disk geometry addressing scheme.
  pub starting_chs: Chs,

  /// Partition type identifier.
  ///
  /// Identifies the type of partition and the filesystem or partitioning
  /// scheme it is intended to contain. The partition type is an identifier,
  /// not a guaranteed description of the actual filesystem contents.
  pub partition_type: MbrPartitionType,

  /// Ending partition address in CHS (Cylinder-Head-Sector) format.
  ///
  /// Represents the location of the last sector of the partition using the
  /// legacy BIOS disk geometry addressing scheme.
  pub ending_chs: Chs,

  /// Starting LBA (Logical Block Address) of the partition.
  ///
  /// Specifies the absolute sector offset of the first sector of the partition
  /// relative to the beginning of the disk.
  pub starting_lba: UnalignedLeU32,

  /// Number of sectors occupied by the partition.
  ///
  /// Specifies the total number of sectors belonging to the partition,
  /// including its first and last sectors. The final sector address can be
  /// calculated as: `start_lba + lba_count - 1`.
  pub size_in_lba: UnalignedLeU32,
}

const_assert!(size_of::<MbrPartitionEntry>() == 16);

impl MbrPartitionEntry {
  /// Returns whether this partition table entry is zeroed.
  ///
  /// An entry is considered zeroed when all its fields are set to zero,
  /// representing an unused partition entry in a conventional MBR partition.
  #[inline]
  #[must_use]
  pub fn is_zeroed(&self) -> bool {
    *self == Self::zeroed()
  }

  /// Creates an empty partition table entry.
  ///
  /// All fields are initialized to zero, representing an unused partition entry
  /// in a conventional MBR partition table.
  #[inline]
  #[must_use]
  pub const fn zeroed() -> Self {
    unsafe { core::mem::zeroed() }
  }

  /// Returns the LBA of the last sector belonging to this partition.
  #[inline]
  #[must_use]
  pub const fn ending_lba(&self) -> u32 {
    (self.size_in_lba.get() + self.starting_lba.get()).saturating_sub(1)
  }

  /// Check if the partition is from a protective MBR.
  ///
  /// # Description
  ///
  /// In a Protective MBR, a GPT protective partition entry reserves the disk
  /// space occupied by the GPT layout, preventing legacy MBR-based utilities
  /// from treating that space as available for new partitions.
  ///
  /// - *BootIndicator*: Set to `0x00` to indicate a non-bootable partition. If
  ///   set to any value other than `0x00` the behavior of this flag on non-UEFI
  ///   systems is undefined. Must be ignored by UEFI implementations.
  ///
  /// - *StartingCHS*: Set to `0x000200`, corresponding to the Starting LBA.
  /// - *PartitionType*: Set to `0xEE` (i.e., GPT Protective).
  ///
  /// - *EndingCHS*: Set to the CHS address of the last logical block on the
  ///   disk. Set to `0xFFFFFF` if it is not possible to represent the value in
  ///   this field.
  ///
  /// - *StartingLBA*: Set to `0x00000001` (i.e., the LBA of the GPT Partition
  ///   Header).
  ///
  /// - *SizeInLBA*: Set to the size of the disk minus one. Set to `0xFFFFFFFF`
  ///   if the size of the disk is too large to be represented in this field.
  #[must_use]
  pub fn is_gpt_protective(&self) -> bool {
    self.boot_indicator == BOOT_INACTIVE
      && self.partition_type == MBR_PARTTYPE_GPT
      && self.starting_chs == Chs::from_values(0, 0, 2)
      && self.starting_lba.get() == 0x1
  }
}

/// MBR partition type identifier.
///
/// This one-byte value identifies the partition type stored in an MBR partition
/// table entry  The identifier is used by operating systems and bootloaders to
/// determine how a partition should be interpreted. The value does not
/// guarantee the actual filesystem or data format contained in the partition.
#[repr(transparent)]
#[derive(PartialEq, Eq)]
pub struct MbrPartitionType(pub u8);

macro_rules! partition_type {
  (
    $(
      #[doc = $VARIANT_DOCUMENTION:literal]
      $VARIANT_NAME:ident = $VARIANT_VALUE:literal
    ),* $(,)?
  ) => {
    $(
      #[doc = $VARIANT_DOCUMENTION]
      pub const $VARIANT_NAME: MbrPartitionType =
        MbrPartitionType($VARIANT_VALUE);
    )*

    impl fmt::Debug for MbrPartitionType {
      /// Formats the partition type using its constant name and numeric value.
      ///
      /// Unknown partition types are formatted as `Unknown(value)`.
      ///
      /// # Example
      ///
      /// ```rust
      /// # use uefi_disk::mbr::{MBR_PARTTYPE_GPT, MbrPartitionType};
      /// let unknown = MbrPartitionType(0xF3);
      /// assert_eq!(format!("{unknown:?}"), "PartitionType(0xF3)");
      /// assert_eq!(format!("{MBR_PARTTYPE_GPT:?}"), "MBR_PARTTYPE_GPT(0xEE)");
      /// ```
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let variant = match self.0 {
          $(x if x == $VARIANT_NAME.0 => stringify!($VARIANT_NAME),)*
          _ => "PartitionType",
        };
        write!(f, "{variant}(0x{:02X})", self.0)
      }
    }

    impl fmt::Display for MbrPartitionType {
      /// Formats the partition type using its human-readable description.
      ///
      /// Unknown partition types are formatted as `PartitionType(value)`.
      ///
      /// # Example
      ///
      /// ```rust
      /// # use uefi_disk::mbr::MBR_PARTTYPE_LINUX_LVM;
      /// assert_eq!(
      ///   format!("{MBR_PARTTYPE_LINUX_LVM}"),
      ///   "Linux LVM (MBR_PARTTYPE_LINUX_LVM)"
      /// );
      /// ```
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (variant, description) = match self.0 {
          $(x if x == $VARIANT_NAME.0 => (stringify!($VARIANT_NAME),
            concat!($VARIANT_DOCUMENTION).trim_ascii_start()),)*
          value => return write!(f, "PartitionType({value})"),
        };
        write!(f, "{description} ({variant})")
      }
    }
  };
}

partition_type! {
  /// Empty
  MBR_PARTTYPE_EMPTY = 0x00,
  /// FAT12
  MBR_PARTTYPE_FAT12 = 0x01,
  /// XENIX root
  MBR_PARTTYPE_XENIX_ROOT = 0x02,
  /// XENIX usr
  MBR_PARTTYPE_XENIX_USR = 0x03,
  /// FAT16 <32M
  MBR_PARTTYPE_FAT16_LT32M = 0x04,
  /// Extended
  MBR_PARTTYPE_EXTENDED = 0x05,
  /// FAT16
  MBR_PARTTYPE_FAT16 = 0x06,
  /// HPFS/NTFS/exFAT
  MBR_PARTTYPE_HPFS_NTFS_EXFAT = 0x07,
  /// AIX
  MBR_PARTTYPE_AIX = 0x08,
  /// AIX bootable
  MBR_PARTTYPE_AIX_BOOTABLE = 0x09,
  /// OS/2 Boot Manager
  MBR_PARTTYPE_OS2_BOOT_MANAGER = 0x0A,
  /// W95 FAT32
  MBR_PARTTYPE_W95_FAT32 = 0x0B,
  /// W95 FAT32 (LBA)
  MBR_PARTTYPE_W95_FAT32_LBA = 0x0C,
  /// W95 FAT16 (LBA)
  MBR_PARTTYPE_W95_FAT16_LBA = 0x0E,
  /// W95 Ext'd (LBA)
  MBR_PARTTYPE_W95_EXT_D_LBA = 0x0F,
  /// OPUS
  MBR_PARTTYPE_OPUS = 0x10,
  /// Hidden FAT12
  MBR_PARTTYPE_HIDDEN_FAT12 = 0x11,
  /// Compaq diagnostics
  MBR_PARTTYPE_COMPAQ_DIAGNOSTICS = 0x12,
  /// Hidden FAT16 <32M
  MBR_PARTTYPE_HIDDEN_FAT16_LT32M = 0x14,
  /// Hidden FAT16
  MBR_PARTTYPE_HIDDEN_FAT16 = 0x16,
  /// Hidden HPFS/NTFS
  MBR_PARTTYPE_HIDDEN_HPFS_NTFS = 0x17,
  /// AST SmartSleep
  MBR_PARTTYPE_AST_SMARTSLEEP = 0x18,
  /// Hidden W95 FAT32
  MBR_PARTTYPE_HIDDEN_W95_FAT32 = 0x1B,
  /// Hidden W95 FAT32 (LBA)
  MBR_PARTTYPE_HIDDEN_W95_FAT32_LBA = 0x1C,
  /// Hidden W95 FAT16 (LBA)
  MBR_PARTTYPE_HIDDEN_W95_FAT16_LBA = 0x1E,
  /// NEC DOS
  MBR_PARTTYPE_NEC_DOS = 0x24,
  /// Hidden NTFS WinRE
  MBR_PARTTYPE_HIDDEN_NTFS_WINRE = 0x27,
  /// Plan 9
  MBR_PARTTYPE_PLAN_9 = 0x39,
  /// PartitionMagic recovery
  MBR_PARTTYPE_PARTITIONMAGIC_RECOVERY = 0x3C,
  /// Venix 80286
  MBR_PARTTYPE_VENIX_80286 = 0x40,
  /// PPC PReP Boot
  MBR_PARTTYPE_PPC_PREP_BOOT = 0x41,
  /// SFS
  MBR_PARTTYPE_SFS = 0x42,
  /// QNX4.x
  MBR_PARTTYPE_QNX4_X = 0x4D,
  /// QNX4.x 2nd part
  MBR_PARTTYPE_QNX4_X_2ND_PART = 0x4E,
  /// QNX4.x 3rd part
  MBR_PARTTYPE_QNX4_X_3RD_PART = 0x4F,
  /// OnTrack DM
  MBR_PARTTYPE_ONTRACK_DM = 0x50,
  /// OnTrack DM6 Aux1
  MBR_PARTTYPE_ONTRACK_DM6_AUX1 = 0x51,
  /// CP/M
  MBR_PARTTYPE_CP_M = 0x52,
  /// OnTrack DM6 Aux3
  MBR_PARTTYPE_ONTRACK_DM6_AUX3 = 0x53,
  /// OnTrackDM6
  MBR_PARTTYPE_ONTRACKDM6 = 0x54,
  /// EZ-Drive
  MBR_PARTTYPE_EZDRIVE = 0x55,
  /// Golden Bow
  MBR_PARTTYPE_GOLDEN_BOW = 0x56,
  /// Priam Edisk
  MBR_PARTTYPE_PRIAM_EDISK = 0x5C,
  /// SpeedStor
  MBR_PARTTYPE_SPEEDSTOR_1 = 0x61,
  /// GNU HURD or SysV
  MBR_PARTTYPE_GNU_HURD_OR_SYSV = 0x63,
  /// Novell Netware 286
  MBR_PARTTYPE_NOVELL_NETWARE_286 = 0x64,
  /// Novell Netware 386
  MBR_PARTTYPE_NOVELL_NETWARE_386 = 0x65,
  /// DiskSecure Multi-Boot
  MBR_PARTTYPE_DISKSECURE_MULTIBOOT = 0x70,
  /// PC/IX
  MBR_PARTTYPE_PC_IX = 0x75,
  /// Old Minix
  MBR_PARTTYPE_OLD_MINIX = 0x80,
  /// Minix / old Linux
  MBR_PARTTYPE_MINIX_OR_OLD_LINUX = 0x81,
  /// Linux swap / Solaris
  MBR_PARTTYPE_LINUX_SWAP_OR_SOLARIS = 0x82,
  /// Linux
  MBR_PARTTYPE_LINUX = 0x83,
  /// OS/2 hidden or Intel hibernation
  MBR_PARTTYPE_OS2_HIDDEN_OR_INTEL_HIBERNATION = 0x84,
  /// Linux extended
  MBR_PARTTYPE_LINUX_EXTENDED = 0x85,
  /// NTFS volume set
  MBR_PARTTYPE_NTFS_VOLUME_SET = 0x86,
  /// NTFS volume set
  MBR_PARTTYPE_NTFS_VOLUME_SET_BIS = 0x87,
  /// Linux plaintext
  MBR_PARTTYPE_LINUX_PLAINTEXT = 0x88,
  /// Linux LVM
  MBR_PARTTYPE_LINUX_LVM = 0x8E,
  /// Amoeba
  MBR_PARTTYPE_AMOEBA = 0x93,
  /// Amoeba BBT
  MBR_PARTTYPE_AMOEBA_BBT = 0x94,
  /// BSD/OS
  MBR_PARTTYPE_BSD_OS = 0x9F,
  /// IBM Thinkpad hibernation
  MBR_PARTTYPE_IBM_THINKPAD_HIBERNATION = 0xA0,
  /// FreeBSD
  MBR_PARTTYPE_FREEBSD = 0xA5,
  /// OpenBSD
  MBR_PARTTYPE_OPENBSD = 0xA6,
  /// NeXTSTEP
  MBR_PARTTYPE_NEXTSTEP = 0xA7,
  /// Darwin UFS
  MBR_PARTTYPE_DARWIN_UFS = 0xA8,
  /// NetBSD
  MBR_PARTTYPE_NETBSD = 0xA9,
  /// Darwin boot
  MBR_PARTTYPE_DARWIN_BOOT = 0xAB,
  /// HFS / HFS+
  MBR_PARTTYPE_HFS_OR_HFS_PLUS = 0xAF,
  /// BSDI fs
  MBR_PARTTYPE_BSDI_FS = 0xB7,
  /// BSDI swap
  MBR_PARTTYPE_BSDI_SWAP = 0xB8,
  /// Boot Wizard hidden
  MBR_PARTTYPE_BOOT_WIZARD_HIDDEN = 0xBB,
  /// Acronis FAT32 LBA
  MBR_PARTTYPE_ACRONIS_FAT32_LBA = 0xBC,
  /// Solaris boot
  MBR_PARTTYPE_SOLARIS_BOOT = 0xBE,
  /// Solaris
  MBR_PARTTYPE_SOLARIS = 0xBF,
  /// DRDOS/sec (FAT-12)
  MBR_PARTTYPE_DRDOS_SEC_FAT12 = 0xC1,
  /// DRDOS/sec (FAT-16 < 32M)
  MBR_PARTTYPE_DRDOS_SEC_FAT16_LT_32M = 0xC4,
  /// DRDOS/sec (FAT-16)
  MBR_PARTTYPE_DRDOS_SEC_FAT16 = 0xC6,
  /// Syrinx
  MBR_PARTTYPE_SYRINX = 0xC7,
  /// Non-FS data
  MBR_PARTTYPE_NONFS_DATA = 0xDA,
  /// CP/M / CTOS / ...
  MBR_PARTTYPE_CPM_OR_CTOS = 0xDB,
  /// Dell Utility
  MBR_PARTTYPE_DELL_UTILITY = 0xDE,
  /// BootIt
  MBR_PARTTYPE_BOOTIT = 0xDF,
  /// DOS access
  MBR_PARTTYPE_DOS_ACCESS = 0xE1,
  /// DOS R/O
  MBR_PARTTYPE_DOS_RO = 0xE3,
  /// SpeedStor
  MBR_PARTTYPE_SPEEDSTOR_2 = 0xE4,
  /// Linux extended boot
  MBR_PARTTYPE_LINUX_EXTENDED_BOOT = 0xEA,
  /// BeOS fs
  MBR_PARTTYPE_BEOS_FS = 0xEB,
  /// GPT
  MBR_PARTTYPE_GPT = 0xEE,
  /// EFI (FAT-12/16/32)
  MBR_PARTTYPE_EFI_FAT12_16_32 = 0xEF,
  /// Linux/PA-RISC boot
  MBR_PARTTYPE_LINUX_PARISC_BOOT = 0xF0,
  /// SpeedStor
  MBR_PARTTYPE_SPEEDSTOR_3 = 0xF1,
  /// SpeedStor
  MBR_PARTTYPE_SPEEDSTOR_4 = 0xF4,
  /// DOS secondary
  MBR_PARTTYPE_DOS_SECONDARY = 0xF2,
  /// EBBR protective
  MBR_PARTTYPE_EBBR_PROTECTIVE = 0xF8,
  /// VMware VMFS
  MBR_PARTTYPE_VMWARE_VMFS = 0xFB,
  /// VMware VMKCORE
  MBR_PARTTYPE_VMWARE_VMKCORE = 0xFC,
  /// Linux raid autodetect
  MBR_PARTTYPE_LINUX_RAID_AUTODETECT = 0xFD,
  /// LANstep
  MBR_PARTTYPE_LANSTEP = 0xFE,
  /// BBT
  MBR_PARTTYPE_BBT = 0xFF,
}
