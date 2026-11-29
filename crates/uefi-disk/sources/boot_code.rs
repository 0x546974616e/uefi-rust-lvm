use crate::utils::concat_bytes;

/// Windows™ entry stub shared by XP, Vista and 7+.
///
/// ```txt
/// 7C00 33C0          XOR   AX,AX         ; Zero out the Accumulator and
/// 7C02 8ED0          MOV   SS,AX         ;   Stack Segment register.
/// 7C04 BC007C        MOV   SP,7C00       ; Set Stack Pointer to 0000:7C00
/// ```
///
/// Source: <https://daniel.sedory.com/asm/mbr/VistaMBR.htm>
const WINDOWS_STUB: [u8; 7] = [0x33, 0xC0, 0x8E, 0xD0, 0xBC, 0x00, 0x7C];

/// MS-Windows™ 95B, 98, 98SE and ME.
///
/// ```txt
/// 7C00 33C0          XOR   AX,AX         ; Zero out both the Accumulator and
/// 7C02 8ED0          MOV   SS,AX         ;    the Stack Segment register.
/// 7C04 BC007C        MOV   SP,7C00       ; Set Stack Pointer to 0000:7C00
/// 7C07 FB            STI                 ; Enable Interrupts
/// ```
/// Source: <https://daniel.sedory.com/asm/mbr/95BMEMBR.htm>
const WINDOWS_95_98_ME_STUB: [u8; 8] = concat_bytes(&WINDOWS_STUB, &[0xFB]);

/// MS-DOS 3.30 through MS-Windows™ 95 (A).
///
/// ```txt
/// 7C00 FA            CLI                 ; Disable maskable Interrupts
/// 7C01 33C0          XOR   AX,AX         ; Zero out both the Accumulator and
/// 7C03 8ED0          MOV   SS,AX         ;    the Stack Segment register.
/// 7C05 BC007C        MOV   SP,7C00       ; Set Stack Pointer to 0000:7C00
/// ```
///
/// Source: <https://daniel.sedory.com/asm/mbr/STDMBR.htm>
const MSDOS_3_30_STUB: [u8; 8] = concat_bytes(&[0xFA], &WINDOWS_STUB);

/// GRUB (Legacy) stage 1 MBR Code.
///
/// ```txt
/// 7C00 EB48          JMP   7C4A          ; Jump (short) over BPB data
/// 7C02 90            NOP                 ;  area to main body of code.
/// ```
///
/// In older versions (GRUB Legacy), this code resides in `stage1/stage1.S`. In
/// modern GRUB2, it is found in `grub-core/boot/i386/pc/boot.S`, which compiles
/// down into the raw `boot.img` written directly to the Master Boot Record
/// (MBR) or the boot sector of a partition.
///
/// Source: <https://daniel.sedory.com/asm/mbr/GRUB.htm>
const GRUD_LEGACY_STUB: [u8; 3] = [0xEB, 0x48, 0x90];

/// GRUB 2 stub.
///
/// ```txt
/// 7C00 EB63          JMP   7C4A          ; Jump (short) over BPB data
/// 7C02 90            NOP                 ;  area to main body of code.
/// ```
const GRUD_2_STUB: [u8; 3] = [0xEB, 0x63, 0x90];

/// Identity of the boot code in the first 446 bytes of the MBR.
///
/// The identification is based on known instruction sequences, signatures and,
/// for some Windows versions, metadata embedded in the boot code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootCodeId {
  AllZeros,
  AllOnes,
  Grub(&'static str),
  Windows(&'static str),
  MsDos(&'static str),
  Lilo,
  Syslinux,
  BitLocker,
  TrueCrypt,
  Unknown,
}

/// Identifies a boot loader from the executable code of an MBR.
///
/// # Description
///
/// The input should contain the first 446 bytes of an MBR, corresponding to its
/// boot code. The partition table and boot signature are not needed. Detection
/// is based on known byte sequences and signatures.
///
/// # Examples
///
/// ```rust
/// # use uefi_disk::boot_code::{identify_loader, BootCodeId};
/// let boot_code = [0x00u8; 440]; // 440 instead of 446 for the disk signature.
/// assert_eq!(identify_loader(&boot_code), BootCodeId::AllZeros);
/// ```
#[must_use]
pub fn identify_loader(boot_code: &[u8; 440]) -> BootCodeId {
  if boot_code.starts_with(&GRUD_LEGACY_STUB) {
    return BootCodeId::Grub("Legacy");
  }

  if boot_code.starts_with(&GRUD_2_STUB) {
    return BootCodeId::Grub("2");
  }

  // """
  // Windows MBR cannot be detected with hardcoded strings, so they fall in the
  // default case and further checks are then made based on the hypothesis that
  // this is indeed a Windows MBR.
  //
  // Starting with NT5.0, the MBR contains localized strings which must be
  // excluded from the hash computation. These strings are located after the
  // code, at 3 different offsets which can be calculated by adding `0x100` to
  // the values respectively stored in bytes `0x1B5`, `0x1B6` and `0x1B7` (last
  // bytes of the code section). Eg: The first localized string is at: `0x100` +
  // the value saved at offset `0x1B5` Even though localized strings can be of
  // different lengths, the offset of the first one does not vary given one
  // Windows version. This can therefore be used to tell Windows versions apart.
  // """
  // Source:
  // https://github.com/ANSSI-FR/bootcode_parser/blob/master/bootcode_parser.py
  let windows_id = boot_code.starts_with(&WINDOWS_STUB).then(|| {
    match boot_code.get(0x1B5) {
      // Windows 2000 (NT 5.0)
      // Windows XP (NT 5.1), 2001
      // Windows Server (NT 5.2), 2003
      Some(0x2C) => BootCodeId::Windows("2000/XP"),

      // Windows Vista (NT 6.0), 2006
      // Windows Server (NT 6.0), 2008
      Some(0x62) => BootCodeId::Windows("Vista"),

      // Windows 7 (NT 6.1), 2009
      // Windows 8 (NT 6.2), 2012
      // Windows 8.1 (NT 6.3), 2013
      // Windows 10 (NT 10), 2015
      Some(0x63) => BootCodeId::Windows("7/8/10"),

      // Windows 95 (NT 4.0), 1995
      // Windows 98 (NT 4.1), 1998
      // Windows ME (NT 4.90), 2000
      _ if boot_code.starts_with(&WINDOWS_95_98_ME_STUB) => {
        BootCodeId::Windows("95/98/ME")
      }

      // TODO: Check for Windows 11.
      _ => BootCodeId::Windows("??"),
    }
  });

  if let Some(boot_code_id) = windows_id {
    return boot_code_id;
  }

  // MS-DOS 3.30, 1987
  // IBM® Personal Computer™ DOS 2.00
  if boot_code.starts_with(&MSDOS_3_30_STUB) {
    return BootCodeId::MsDos("3.30");
  }

  if let Some(bytes) = boot_code.get(3..) {
    if bytes.starts_with(b"SYSLINUX") {
      return BootCodeId::Syslinux;
    }
  }

  // """
  // The executable code of the LILO MBR begins with a 'Clear Interrupts' (CLI)
  // instruction (`FA`), then continues with a two-byte Jump Instruction (`EB
  // 6C`) pointing to the body of the code at offsets `0x06F` through `0x170`.
  // Although the code is that of a Master Boot Record, it contains a section of
  // data at the beginning of the sector (similar to many OS Boot Records)
  // making it necessary to JMP (Jump) over that section to the rest of the
  // code. The LILO Name is embedded near the start of this data section to
  // identify the sector as a LILO MBR (from offsets 006h through 009h). The
  // `lba` string is optional; it indicates that LILO should use its LBA sector
  // code. The Hex Word at offset `0x00C-0x00D` (̀0x0014`) shows this code is
  // for version 20 (14 hex = 20 decimal) of LILO.
  // """
  // Source: https://daniel.sedory.com/asm/mbr/LILOmbr.htm
  if let Some(bytes) = boot_code.get(6..) {
    if bytes.starts_with(b"LILO") {
      return BootCodeId::Lilo;
    }
  }

  // """
  // TrueCrypt is detected with the hardcoded string following the first jump:
  // `␣TrueCrypt␣Boot␣Loader` at offset 5. TrueCrypt uses hardcoded and
  // not-localized error strings. Therefore every TrueCrypt MBR should have the
  // same code from start to end.
  // """
  // Source:
  // https://github.com/ANSSI-FR/bootcode_parser/blob/master/bootcode_parser.py
  if let Some(bytes) = boot_code.get(6..) {
    if bytes.starts_with(b"TrueCrypt") {
      return BootCodeId::TrueCrypt;
    }
  }

  if boot_code.iter().all(|&x| x == 0x00) {
    return BootCodeId::AllZeros;
  }

  if boot_code.iter().all(|&x| x == 0xFF) {
    return BootCodeId::AllOnes;
  }

  BootCodeId::Unknown
}
