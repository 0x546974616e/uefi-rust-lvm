#![no_std]
#![no_main]
use {
  core::ptr::{addr_of, addr_of_mut, from_ref},
  uefi_disk::mbr::*,
  uefi_runtime::{
    prelude::*,
    protocol::{BlockIo, DevicePath, DevicePathToText, TextOutput},
  },
};

extern crate alloc;
use alloc::vec::Vec;

#[cfg_attr(test, allow(unused))]
#[cfg_attr(not(test), panic_handler)]
fn panic_impl(info: &::core::panic::PanicInfo) -> ! {
  use ::core::sync::atomic::{AtomicBool, Ordering};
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

  let device_path_to_text = DevicePathToText::locate_protocol_as_ref().unwrap();
  let mut test_vector = Vec::<u32>::new();
  for handle in BlockIo::locate_handle_buffer().unwrap().iter() {
    let block_io = BlockIo::handle_protocol_as_ref(handle).unwrap();
    let Some(media) = (unsafe { block_io.Media.as_ref() }) else {
      println!("BlockIo ({:X?}): Media is NULL.", addr_of!(block_io));
      continue;
    };

    // println!("\n{media:#?}");

    let device_path = DevicePath::handle_protocol(*handle).unwrap();
    let text_path = unsafe {
      device_path_to_text.ConvertDevicePathToText(
        device_path.as_ptr(),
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
      block_io.ReadBlocks(media.MediaId, 0, length, addr_of_mut!(buffer).cast())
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
          let crc = gpt.compute_crc();
          println!(
            "Computed CRC-32 0x{:08X} ({})",
            crc,
            crc == gpt.header_crc_32.get()
          );
        }
      }
    } else {
      println!("{:02X?}", buffer);
    }
  }

  println!("{test_vector:X?}");
}

#[efi_entry]
unsafe fn efi_main2() -> EFI_STATUS {
  let system_table = get_system_table();
  let boot_services = get_boot_services();

  let stdout = system_table.ConOut();
  unsafe { stdout.ClearScreen() }.unwrap();

  println!("Hello, World! 😀 = \u{1F600}");
  use uefi_bindings::status::EFI_INCOMPATIBLE_VERSION;
  println!("{EFI_INCOMPATIBLE_VERSION:?}");
  println!("{EFI_INCOMPATIBLE_VERSION}");
  // EFI_INCOMPATIBLE_VERSION.unwrap();

  // Test locate and handle protocol:
  for handle in TextOutput::locate_handle_buffer().unwrap().iter() {
    let text_out = TextOutput::handle_protocol(*handle).unwrap();
    if text_out.as_ptr() == from_ref(stdout).cast_mut() {
      println!("ConOut pointer: {text_out:?}");
      let string = L!("Zażółć gęślą jaźń!\r\n");
      unsafe { text_out.as_ref().OutputString(string) };
    }
  }

  // println!("{:#?}", stdout.Mode());
  println!("{system_table:#X?}\n\n");
  enumerate_block_io();

  let mut index = 0usize;
  let mut key = uefi_bindings::types::EFI_INPUT_KEY::default();
  let event = system_table.ConIn().WaitForKey;
  print!("\nPress any key to exit...\n");
  unsafe { system_table.ConIn().Reset(false) }.unwrap();
  unsafe { boot_services.WaitForEvent(1, &event, &mut index) }.unwrap();
  unsafe { system_table.ConIn().ReadKeyStroke(&mut key) }.unwrap();

  unsafe {
    use uefi_bindings::tables::runtime::EFI_RESET_TYPE;
    system_table.RuntimeServices().ResetSystem(
      EFI_RESET_TYPE::EfiResetShutdown,
      EFI_SUCCESS,
      0usize,
      NULL(),
    )
  };

  EFI_SUCCESS
}
