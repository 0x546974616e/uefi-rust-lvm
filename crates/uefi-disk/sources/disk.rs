use uefi_bindings::{
  protocols::block_io::EFI_BLOCK_IO_PROTOCOL, types::EFI_HANDLE,
};

struct HardDisk {
  handle: *const EFI_BLOCK_IO_PROTOCOL,
}

impl HardDisk {
  pub fn iter() {}

  pub fn block_size() {}

  pub fn device_path() {}

  pub fn read_at() {}
}

struct HardDiskIterator {
  handle_buffer: *const EFI_HANDLE,
  handle_count: usize,
}

impl Iterator for HardDiskIterator {
  type Item = HardDisk;
  fn next(&mut self) -> Option<Self::Item> {
    todo!()
  }
}
