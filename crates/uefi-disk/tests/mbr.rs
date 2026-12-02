use uefi_disk::{
  boot_code::BootCodeId,
  chs::{CHS_OVERFLOW_MARKER_FE, Chs},
  mbr::{
    BOOT_ACTIVE, BOOT_INACTIVE, MBR_MAGIC_BOOT_SIGNATURE,
    MBR_PARTTYPE_EXTENDED, MBR_PARTTYPE_GPT, MBR_PARTTYPE_HPFS_NTFS_EXFAT,
    MBR_PARTTYPE_LINUX, MBR_PARTTYPE_W95_EXT_D_LBA, MBR_PARTTYPE_W95_FAT32,
    MBR_PARTTYPE_W95_FAT32_LBA, Mbr, MbrPartitionEntry,
  },
};

macro_rules! include_mbr {
  (
    $(
      $(#[doc = $DOCUMENTATION:literal])*
      #[source($SOURCE:literal)]
      $NAME:ident = $FILENAME:literal
    ),* $(,)?
  ) => {
    $(
      #[allow(unused)]
      $(#[doc = $DOCUMENTATION])*
      #[doc = ""]
      #[doc = concat!("Source: <", $SOURCE, ">")]
      const $NAME: &[u8; 512] =
        include_bytes!(concat!("../resources/", $FILENAME));
    )*
  };
}

include_mbr!(
  /// MS-DOS 3.30 through MS-Windows™ 95 (A) MBR.
  #[source("https://daniel.sedory.com/asm/mbr/STDMBR.htm#CHS")]
  MBR_MSDOS_3_30 = "mbr-msdos-3-30.bin",
  /// MS-Windows™ 95B, 98, 98SE and ME MBR.
  #[source("https://daniel.sedory.com/asm/mbr/95BMEMBR.htm#CHS")]
  MBR_WINDOWS_95_98_ME = "mbr-windows-95-98-ME.bin",
  /// Windows™ 2000 or XP MBR.
  #[source("https://daniel.sedory.com/asm/mbr/Win2kmbr.htm#CHS")]
  MBR_WINDOWS_2000_OR_XP = "mbr-windows-2000-or-XP.bin",
  /// Windows™ Vista MBR.
  #[source("https://daniel.sedory.com/asm/mbr/VistaMBR.htm#CHS")]
  MBR_WINDOWS_VISTA = "mbr-windows-vista.bin",
  /// Windows™ 7, 8/8.1 or 10 MBR.
  #[source("https://daniel.sedory.com/asm/mbr/W7MBR.htm#CHS")]
  MBR_WINDOWS_7_8_10 = "mbr-windows-7-8-10.bin",
  /// GRUB Legacy MBR.
  #[source("https://daniel.sedory.com/asm/mbr/GRUB.htm")]
  MBR_GRUB_LEGACY = "mbr-grub-legacy.bin",
  /// GRUB2 MBR.
  #[source("#MyComputer")]
  MBR_GRUB_2 = "mbr-grub-2.bin",
  /// Lilo MBR.
  #[source("https://daniel.sedory.com/asm/mbr/LILOmbr.htm")]
  MBR_LILO = "mbr-lilo.bin",
  // SysLinux MBR.
  #[source("https://www.kernel.org/pub/linux/utils/boot/syslinux/")]
  MBR_SYSLINUX = "mbr-syslinux.bin",
  /// TrueCrypt boot loader.
  #[source("https://github.com/ANSSI-FR/bootcode_parser/")]
  MBR_TRUECRYPT = "mbr-truecrypt.bin",
  /// Protective MBR.
  #[source("https://github.com/ANSSI-FR/bootcode_parser/")]
  PROTECTIVE_MBR = "mbr-protect-uefi.bin",
);

fn read_mbr(bytes: &[u8; 512]) -> &Mbr {
  let (prefix, mbr, _suffix) = unsafe { bytes.align_to::<Mbr>() };
  assert!(prefix.is_empty() && !mbr.is_empty());
  &mbr[0]
}

#[test]
fn test_empty() {
  let mbr: Mbr = unsafe { core::mem::zeroed() };
  assert_eq!(mbr.boot_code_id(), BootCodeId::AllZeros);
}

#[test]
fn test_msdos_3_30() {
  let mbr = read_mbr(MBR_MSDOS_3_30);
  assert_eq!(mbr.boot_code_id(), BootCodeId::MsDos("3.30"));
  assert_eq!(mbr.disk_signature, [0x00, 0x00, 0x00, 0x00]);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(mbr.reserved, [0x00, 0x00]);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 1, 1),
        partition_type: MBR_PARTTYPE_W95_FAT32,
        ending_chs: Chs::from_values(765, 127, 63),
        starting_lba: 63.into(),
        size_in_lba: 6176961.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_windows_95_98_me() {
  let mbr = read_mbr(MBR_WINDOWS_95_98_ME);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Windows("95/98/ME"));
  assert_eq!(mbr.disk_signature, [0x00, 0x00, 0x00, 0x00]);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(mbr.reserved, [0x00, 0x00]);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 1, 1),
        partition_type: MBR_PARTTYPE_W95_FAT32,
        ending_chs: Chs::from_values(765, 127, 63),
        starting_lba: 63.into(),
        size_in_lba: 6176961.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_windows_2000_or_xp() {
  let mbr = read_mbr(MBR_WINDOWS_2000_OR_XP);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Windows("2000/XP"));
  assert_eq!(mbr.disk_signature, [0xA8, 0xE1, 0xA8, 0xE1]);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(mbr.reserved, [0x00, 0x00]);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 1, 1),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: Chs::from_values(765, 127, 63),
        starting_lba: 63.into(),
        size_in_lba: 6176961.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_windows_vista() {
  let mbr = read_mbr(MBR_WINDOWS_VISTA);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Windows("Vista"));
  assert_eq!(mbr.disk_signature, [0xD4, 0x34, 0xA0, 0x2E]);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(mbr.reserved, [0x00, 0x00]);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 32, 33),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 2048.into(),
        size_in_lba: 25331712.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_windows_7_8_10() {
  let mbr = read_mbr(MBR_WINDOWS_7_8_10);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Windows("7/8/10"));
  assert_eq!(mbr.disk_signature, [0xD4, 0x34, 0xA0, 0x2E]);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(mbr.reserved, [0x00, 0x00]);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 32, 33),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: Chs::from_values(12, 223, 19),
        starting_lba: 2048.into(),
        size_in_lba: 204800.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: Chs::from_values(12, 223, 20),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 206848.into(),
        size_in_lba: 0.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_grub_legacy() {
  let mbr = read_mbr(MBR_GRUB_LEGACY);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Grub("Legacy"));
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 1, 1),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: Chs::from_values(877, 254, 63,),
        starting_lba: 63.into(),
        size_in_lba: 14105007.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: Chs::from_values(878, 0, 1),
        partition_type: MBR_PARTTYPE_W95_FAT32_LBA,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 14105070.into(),
        size_in_lba: 12289725.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: CHS_OVERFLOW_MARKER_FE,
        partition_type: MBR_PARTTYPE_LINUX,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 26394795.into(),
        size_in_lba: 208845.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: CHS_OVERFLOW_MARKER_FE,
        partition_type: MBR_PARTTYPE_W95_EXT_D_LBA,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 26603640.into(),
        size_in_lba: 13414275.into(),
      },
    ]
  );
}

#[test]
fn test_grub_2() {
  let mbr = read_mbr(MBR_GRUB_2);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Grub("2"));
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(4, 4, 1),
        partition_type: MBR_PARTTYPE_LINUX,
        ending_chs: Chs::from_values(1023, 254, 2),
        starting_lba: 2048.into(),
        size_in_lba: 7337984.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: Chs::from_values(1023, 254, 2),
        partition_type: MBR_PARTTYPE_EXTENDED,
        ending_chs: Chs::from_values(1023, 254, 2),
        starting_lba: 7342078.into(),
        size_in_lba: 1044482.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_lilo() {
  let mbr = read_mbr(MBR_LILO);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Lilo);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 1, 1),
        partition_type: MBR_PARTTYPE_LINUX,
        ending_chs: Chs::from_values(456, 31, 63),
        starting_lba: 63.into(),
        size_in_lba: 921249.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: Chs::from_values(457, 0, 1),
        partition_type: MBR_PARTTYPE_EXTENDED,
        ending_chs: Chs::from_values(522, 31, 63),
        starting_lba: 921312.into(),
        size_in_lba: 133056.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_syslinux() {
  let mbr = read_mbr(MBR_SYSLINUX);
  assert_eq!(mbr.boot_code_id(), BootCodeId::Syslinux);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
}

#[test]
fn test_truecrypt() {
  let mbr = read_mbr(MBR_TRUECRYPT);
  assert_eq!(mbr.boot_code_id(), BootCodeId::TrueCrypt);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_ACTIVE,
        starting_chs: Chs::from_values(0, 32, 33),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: Chs::from_values(12, 223, 19),
        starting_lba: 2048.into(),
        size_in_lba: 204800.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: Chs::from_values(12, 223, 20),
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 206848.into(),
        size_in_lba: 40685568.into(),
      },
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        starting_chs: CHS_OVERFLOW_MARKER_FE,
        partition_type: MBR_PARTTYPE_HPFS_NTFS_EXFAT,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 40892416.into(),
        size_in_lba: 1046528.into(),
      },
      MbrPartitionEntry::zeroed(),
    ]
  );
}

#[test]
fn test_protective_mbr() {
  let mbr = read_mbr(PROTECTIVE_MBR);
  assert!(mbr.is_protective_mbr());
  assert_eq!(mbr.boot_code_id(), BootCodeId::AllZeros);
  assert_eq!(mbr.disk_signature, [0x00, 0x00, 0x00, 0x00]);
  assert_eq!(mbr.boot_signature, MBR_MAGIC_BOOT_SIGNATURE);
  assert_eq!(mbr.reserved, [0x00, 0x00]);
  assert_eq!(
    mbr.partition_table,
    [
      MbrPartitionEntry {
        boot_indicator: BOOT_INACTIVE,
        // NOTE: StartCHS was `0x000100`, why ?
        starting_chs: Chs::from_values(0, 0, 2),
        partition_type: MBR_PARTTYPE_GPT,
        ending_chs: CHS_OVERFLOW_MARKER_FE,
        starting_lba: 1.into(),
        size_in_lba: 41943039.into(),
      },
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
      MbrPartitionEntry::zeroed(),
    ]
  );
}
