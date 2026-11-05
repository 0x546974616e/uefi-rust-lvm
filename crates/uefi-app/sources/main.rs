#![no_std]
#![no_main]
#![allow(unused)] // TODO TMP
use {
  core::{
    panic::PanicInfo,
    ptr::{addr_of, addr_of_mut},
    slice,
  },
  uefi_bindings::*,
  uefi_string::L,
  uefi_wrapper::{efi_entry, prelude::*},
};

#[cfg_attr(test, allow(unused))]
#[cfg_attr(not(test), panic_handler)]
fn panic_impl(info: &PanicInfo) -> ! {
  println!("PANIC {info}.");
  loop {
    // TODO: Stall then quit?
    core::hint::spin_loop();
  }
}

pub const BOOT_CODE_LENGTH: usize = 446;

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
/// # Structure
///
/// ```txt
/// ┌─────────────────────────────────────────────────────────┬
/// │                                                         │
/// │                     Bootstrap Code                      │ 446 bytes
/// │                      (Boot Loader)                      │
/// │                                                         │
/// │┌╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴┐╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴┐│
/// │╎      Disk Signature (optional)       ╎    Reserved    ╎│ (4 + 2 bytes)
/// ├┴──────────────────────────────────────┴────────────────┴┼
/// │                     Partition Table                     │ 64 bytes
/// │┌╴╴╴╴╴╴╴╴╴╴╴╴╴┐╴╴╴╴╴╴╴╴╴╴╴╴╴┐╴╴╴╴╴╴╴╴╴╴╴╴╴┐╴╴╴╴╴╴╴╴╴╴╴╴╴┐│
/// │╎ Partition 1 ╎ Partition 2 ╎ Partition 3 ╎ Partition 4 ╎│ (16 bytes each)
/// ├┴─────────────┴─────────────┴─────────────┴─────────────┴┼
/// │              Boot Signature (Magic Number)              │ 2 bytes
/// └─────────────────────────────────────────────────────────┴
/// ```
#[repr(C)]
#[derive(Debug)]
pub struct Mbr {
  /// First 440 bytes: bootstrap code area excluding the last 6 bytes.
  pub boot_code: [u8; 440],

  /// Windows-NT-style disk serial at offset 440 (little-endian `u32`).
  ///
  /// Pre-NT MBRs leave this as zero or random data.
  pub disk_signature: u32,

  /// 2 reserved bytes at offset 444 — should be `[0x00, 0x00]`.
  pub reserved: [u8; 2],

  /// Four 16-byte primary partition entries.
  pub partition_table: [PartitionEntry; 4],

  /// Boot signature at offset 510 — must be `[0x55, 0xAA]`.
  pub boot_signature: [u8; 2],
}

#[repr(C)]
#[derive(Debug)]
pub struct PartitionEntry {
  x: [u8; 16],
}

const _: () = assert!(size_of::<Mbr>() == 512);


fn enumerate_block_io() {
  let system_table = unsafe { get_system_table() };
  let boot_services = unsafe { get_boot_services() };

  let mut device_path_to_text: *const EFI_DEVICE_PATH_TO_TEXT_PROTOCOL = NULL();
  unsafe {
    boot_services.LocateProtocol(
      &EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID,
      NULL(),
      addr_of_mut!(device_path_to_text).cast(),
    )
  }
  .unwrap();

  let mut handle_count = 0usize;
  let mut handle_buffer: *const EFI_HANDLE = NULL();
  let status = unsafe {
    boot_services.LocateHandleBuffer(
      EFI_LOCATE_SEARCH_TYPE::ByProtocol,
      &EFI_BLOCK_IO_PROTOCOL_GUID,
      NULL(),
      &mut handle_count,
      &mut handle_buffer,
    )
  };

  if status.is_success() {
    let handles = unsafe { slice::from_raw_parts(handle_buffer, handle_count) };
    for handle in handles {
      let mut block_io: *const EFI_BLOCK_IO_PROTOCOL = NULL();

      let status = unsafe {
        boot_services.HandleProtocol(
          *handle,
          &EFI_BLOCK_IO_PROTOCOL_GUID,
          addr_of_mut!(block_io).cast(),
        )
      };

      if status.is_error() {
        continue;
      }

      let Some(block_io) = (unsafe { block_io.as_ref() }) else {
        continue;
      };

      let Some(media) = (unsafe { block_io.Media.as_ref() }) else {
        continue;
      };

      // UEFI, the distinction is:
      // - Device: The physical or virtual hardware that provides access to
      //   storage.
      // - Medium: The actual storage media inserted into or attached to that
      //   device, containing data that can be read or written.
      // Think of a DVD drive:
      // - Device: DVD drive: The hardware exists and UEFI can communicate with
      //   it.
      // - Medium: DVD disk: The actual storage containing data.

      // println!("\n{media:#?}");

      let mut device_path: *const EFI_DEVICE_PATH_PROTOCOL = NULL();
      let status = unsafe {
        boot_services.HandleProtocol(
          *handle,
          &EFI_DEVICE_PATH_PROTOCOL_GUID,
          addr_of_mut!(device_path).cast(),
        )
      };

      if status.is_error() {
        println!("Device Path Error: {status}");
      }

      let text_path = unsafe {
        (*device_path_to_text).ConvertDevicePathToText(
          device_path,
          false,
          false,
        )
      };
      if !text_path.is_null() {
        print!("Device path: ");
        unsafe { system_table.ConOut().OutputString(text_path) }.unwrap();
        unsafe { boot_services.FreePool(text_path.cast()) }.unwrap();
        println!();
      }

      if !media.MediaPresent {
        println!("No medium present");
        continue;
      }

      if media.BlockSize == 0 {
        println!("Invalid block size");
        continue;
      }

      if media.LogicalPartition {
        continue;
      }

      let mut buffer = [0u8; 512];
      let length = buffer.len().min(media.BlockSize as usize);
      let status = unsafe {
        block_io.ReadBlocks(
          media.MediaId,
          0,
          length,
          addr_of_mut!(buffer).cast(),
        )
      };

      if status.is_error() {
        println!("{status}");
        continue;
      }

      let buffer = &buffer[..length];
      let (p, mbr, _s) = unsafe { buffer.align_to::<Mbr>() };
      if p.is_empty() && !mbr.is_empty() {
        // println!("{:X?}", mbr);
        for entry in &mbr[0].partition_table {
          println!("{:?}", entry);
        }
      } else {
        println!("{:02X?}", buffer);
      }
    }
  }
}

#[efi_entry]
unsafe fn efi_main2() -> EFI_STATUS {
  let system_table = unsafe { get_system_table() };
  let boot_services = unsafe { get_boot_services() };

  let stdout = system_table.ConOut();
  unsafe { stdout.ClearScreen() };

  println!("Hello, World! 😀 = \u{1F600}");
  println!("{EFI_INCOMPATIBLE_VERSION}");
  // println!("{:#?}", stdout.Mode());
  println!("{system_table:#X?}");
  // EFI_ACCESS_DENIED.unwrap();

  let mut HandleCount = 0usize;
  let mut HandleBuffer: *const EFI_HANDLE = NULL();
  let status = unsafe {
    boot_services.LocateHandleBuffer(
      EFI_LOCATE_SEARCH_TYPE::ByProtocol,
      &EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL_GUID,
      NULL(),
      &mut HandleCount,
      &mut HandleBuffer,
    )
  };

  if status.is_success() {
    for handle in unsafe { slice::from_raw_parts(HandleBuffer, HandleCount) } {
      let mut text_out: *const EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL = NULL();

      // ⚠️ WARNING:
      // First casting to `c_void` and then taking a mutable reference
      // (`&mut (text_out.cast::<VOID>())`) creates a reference to a
      // temporary value. The original `text_out` will be not modified.
      let status = unsafe {
        boot_services.HandleProtocol(
          *handle,
          &EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL_GUID,
          addr_of_mut!(text_out).cast(),
        )
      };

      if status.is_success() && text_out == stdout {
        println!("Ok: {text_out:?}");
        unsafe {
          (*text_out).OutputString(L!("Zażółć gęślą jaźń!\r\n"))
        };
      }
    }

    unsafe { boot_services.FreePool(HandleBuffer.cast()) }.unwrap();
  }

  enumerate_block_io();

  let mut index = 0usize;
  let mut key = EFI_INPUT_KEY::default();
  let event = system_table.ConIn().WaitForKey;
  print!("\nPress any key to exit...\n");
  unsafe { system_table.ConIn().Reset(false) }.unwrap();
  unsafe { boot_services.WaitForEvent(1, &event, &mut index) }.unwrap();
  unsafe { system_table.ConIn().ReadKeyStroke(&mut key) }.unwrap();

  unsafe {
    system_table.RuntimeServices().ResetSystem(
      EFI_RESET_TYPE::EfiResetShutdown,
      EFI_SUCCESS,
      0usize,
      NULL(),
    )
  };

  EFI_SUCCESS
}
