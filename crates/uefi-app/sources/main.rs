#![no_std]
#![no_main]
#![allow(unused)] // TODO TMP
use {
  core::{
    fmt,
    panic::PanicInfo,
    ptr::{addr_of, addr_of_mut},
    slice,
    sync::atomic::{AtomicBool, Ordering},
  },
  uefi_bindings::{
    guid::{
      EFI_BLOCK_IO_PROTOCOL_GUID, EFI_DEVICE_PATH_PROTOCOL_GUID,
      EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID,
      EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL_GUID,
    },
    protocols::{
      block_io::EFI_BLOCK_IO_PROTOCOL,
      device_path::{
        EFI_DEVICE_PATH_PROTOCOL, EFI_DEVICE_PATH_TO_TEXT_PROTOCOL,
      },
      text_output::EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL,
    },
    status::EFI_INCOMPATIBLE_VERSION,
    tables::{boot::EFI_LOCATE_SEARCH_TYPE, runtime::EFI_RESET_TYPE},
    types::EFI_INPUT_KEY,
  },
  uefi_disk::mbr::*,
  uefi_runtime::prelude::*,
};

extern crate alloc;
use alloc::vec::Vec;

#[cfg_attr(test, allow(unused))]
#[cfg_attr(not(test), panic_handler)]
fn panic_impl(info: &PanicInfo) -> ! {
  static PANICKING: AtomicBool = AtomicBool::new(false);

  // Detecting double-panic.
  // Ordering::Relaxed if interrupts are disabled?
  if !PANICKING.swap(true, Ordering::SeqCst) {
    println!("PANIC {info}.");
  }

  loop {
    // TODO: Stall then quit?
    ::core::hint::spin_loop();
  }
}

fn enumerate_block_io() {
  let system_table = get_system_table();
  let boot_services = get_boot_services();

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
    let mut test_vector = Vec::<u32>::new();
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

      // HD(
      //   PartitionNumber,
      //   PartitionFormat,
      //   Signature,
      //   StartingLBA,
      //   SizeInLBA
      // )

      // HD(
      //   PartitionNumber,
      //   GPT,
      //   UniquePartitionGUID,
      //   StartingLBA,
      //   SizeInLBA
      // )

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

      // 5.2.4 Partition Information
      // EFI_PARTITION_INFO

      let buffer = &buffer[..length];
      // uefi_utils::hexdump(&buffer);
      let (p, mbr, _s) = unsafe { buffer.align_to::<Mbr>() };
      if p.is_empty() && !mbr.is_empty() {
        let mbr = &mbr[0];
        // let id = identify_loader(&mbr.boot_code[..]);
        // println!("Loader = {id:?}");
        println!("Id = {:?}", mbr.boot_code_id());
        // println!("{:X?}", mbr);
        println!("0x{:X}", u32::from_le_bytes(mbr.disk_signature));
        for entry in &mbr.partition_table {
          if entry.is_zeroed() {
            println!("Empty MbrPartitionEntry");
            continue;
          }

          println!("{:X?}", entry);
          // [lba_start, lba_start+lba_count−1]
          let number_of_sectors = media.LastBlock + 1;
          // EFI_ATA_PASS_THRU_PROTOCOL can provided HPC AND SPT
          let lba_end = entry.ending_lba();
          test_vector.push(entry.starting_lba.get());

          println!(
            "    LBA End: {lba_end:X}, CHS End: {:X?}",
            if number_of_sectors / (1024 * 63) == 16 {
              entry.ending_chs.to_lba(16, 63) // TMP QEMU
            } else {
              entry.ending_chs.to_standard_lba()
            },
          );
        }

        if mbr.is_protective_mbr() {
          let mut buffer = [0u8; 512];
          let length = buffer.len().min(media.BlockSize as usize);
          let status = unsafe {
            block_io.ReadBlocks(
              media.MediaId,
              1,
              length,
              addr_of_mut!(buffer).cast(),
            )
          };

          if status.is_error() {
            println!("{status}");
            continue;
          }

          use uefi_disk::gpt::GptHeader;
          let (p, gpt, _s) = unsafe { buffer.align_to::<GptHeader>() };
          if p.is_empty() && !gpt.is_empty() {
            let gpt = &gpt[0];
            println!("{gpt:#X?}");
          }
        }
      } else {
        println!("{:02X?}", buffer);
      }
    }

    println!("{test_vector:X?}");
  }
}

#[efi_entry]
unsafe fn efi_main2() -> EFI_STATUS {
  let system_table = get_system_table();
  let boot_services = get_boot_services();

  let stdout = system_table.ConOut();
  unsafe { stdout.ClearScreen() }.unwrap();

  println!("Hello, World! 😀 = \u{1F600}");
  println!("{EFI_INCOMPATIBLE_VERSION:?}");
  println!("{EFI_INCOMPATIBLE_VERSION}");
  // println!("{:#?}", stdout.Mode());
  println!("{system_table:#X?}");
  // EFI_ACCESS_DENIED.unwrap();

  let mut handle_count = 0usize;
  let mut handle_buffer: *const EFI_HANDLE = NULL();
  let status = unsafe {
    boot_services.LocateHandleBuffer(
      EFI_LOCATE_SEARCH_TYPE::ByProtocol,
      &EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL_GUID,
      NULL(),
      &mut handle_count,
      &mut handle_buffer,
    )
  };

  if status.is_success() {
    let handles = unsafe { slice::from_raw_parts(handle_buffer, handle_count) };
    for handle in handles {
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

    unsafe { boot_services.FreePool(handle_buffer.cast()) }.unwrap();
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
