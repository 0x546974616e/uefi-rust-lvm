use {
  ::core::{alloc, sync::atomic::AtomicPtr},
  uefi_bindings::tables::system::EFI_SYSTEM_TABLE,
};

pub struct Allocator {
  system_table: AtomicPtr<EFI_SYSTEM_TABLE>,
  // memory_type: efi::MemoryType,
}

impl Allocator {
  pub fn attach(&self, system_table: *mut EFI_SYSTEM_TABLE) {}
}

// NOTE: UEFI does not have realloc()
unsafe impl alloc::GlobalAlloc for Allocator {
  unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
    todo!()
  }

  unsafe fn dealloc(&self, ptr: *mut u8, layout: alloc::Layout) {
    todo!()
  }
}
