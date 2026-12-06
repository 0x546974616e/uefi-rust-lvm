use {
  crate::globals::get_boot_services,
  ::core::alloc::{self, Layout},
  core::ptr::addr_of_mut,
  uefi_bindings::{tables::boot::EFI_MEMORY_TYPE, types::NULL_MUT},
  uefi_utils::const_assert,
};

/// `AllocatePool()` guarantees 8-byte alignment.
pub const POOL_ALIGNMENT: usize = 8;

/// Alignment marker
#[repr(transparent)]
pub struct Marker(*mut u8);

const_assert!(POOL_ALIGNMENT >= size_of::<Marker>());
const_assert!(POOL_ALIGNMENT >= align_of::<Marker>());

pub struct RawAllocation {
  layout: Layout,
}

impl From<Layout> for RawAllocation {
  fn from(layout: Layout) -> Self {
    RawAllocation { layout }
  }
}

impl RawAllocation {
  /// Allocates memory satisfying the layout requirements.
  ///
  /// # Description
  ///
  /// The main idea is that UEFI guarantees only 8-byte alignment, but Rust can
  /// request much larger alignments (16, 32, 64, 4096, etc.). Since
  /// [`AllocatePool()`] cannot accept an alignment argument, this allocator
  /// requests extra memory, manually aligns the returned pointer, and saves the
  /// original pointer immediately before the aligned pointer.
  ///
  /// [`AllocatePool()`]: uefi_bindings::tables::boot::EFI_BOOT_SERVICES::AllocatePool
  ///
  /// # Example
  ///
  /// Suppose Rust requests `Layout::from_size_align(32, 32)` and UEFI
  /// `gBS->AllocatePool(32)` returns address `0x108`:
  ///
  /// ```txt
  ///   ... 0x100 0x108 0x110 0x118 0x120 0x128 0x130 ...
  ///  ├─────┼─────╆━━━━━┿━━━━━┿━━━━━┿━━━━━╅─────┼─────┼─────┼─────┼─────┤
  ///  │     │     ┃  1  │  2  │  3  │  4  ┃     │     │     │     │     │
  ///  └─────┴─────^━━━━━┷━━━━━┷━━━━━┷━━━━━┹─────┴─────┴─────┴─────┴─────┘
  ///              ╰╴╴╴ original pointer
  ///              ├╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴┤
  ///                   size = 32 bytes
  /// ```
  ///
  /// This means that the allocation must provide 32 usable bytes, and the
  /// returned pointer must be aligned to a 32-byte boundary. However, `0x108`
  /// is not aligned to a 32-byte boundary, so we need to advance the pointer to
  /// the next aligned address:
  ///
  /// ```txt
  ///   ... 0x100 0x108 0x110 0x118 0x120 0x128 0x130 ...
  ///  ├─────┼─────╆━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━╅─────┤
  ///  │     │     ┃ PAD │ PAD │ PAD │  1  │  2  │  3  │  4  │ UNU ┃     │
  ///  └─────┴─────o━━━━━┷━━━━━┷━━━━━^━━━━━┷━━━━━┷━━━━━┷━━━━━┷━━━━━┹─────┘
  ///              ╰╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╯ aligned pointer
  ///              ├╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴╴┤
  ///                    total size = size + align = 64 bytes
  /// ```
  ///
  /// By adding the full alignment to the size, we ensure sufficient space for
  /// the data regardless of the returned address, relying on UEFI's 8-byte
  /// alignment guarantee.
  ///
  /// The original allocation pointer is stored immediately before the aligned
  /// pointer. This marker allows [`deallocate()`](Self::deallocate) to recover
  /// the original pointer when releasing the allocation.
  ///
  /// ```txt
  ///   ... 0x100 0x108 0x110 0x118 0x120 0x128 0x130 ...
  ///  ├─────┼─────╆━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━╅─────┤
  ///  │     │     ┃ PAD │ PAD │ 108 │  1  │  2  │  3  │  4  │ UNU ┃     │
  ///  └─────┴─────^━━━━━┷━━━━━┷━━o━━^━━━━━┷━━━━━┷━━━━━┷━━━━━┷━━━━━┹─────┘
  ///              ╰╴╴╴╴╴╴╴╴╴╴╴╴╴╴╯  ╰╴╴╴ returned pointer
  /// ```
  pub fn allocate(&self, allocate: impl FnOnce(usize) -> *mut u8) -> *mut u8 {
    if self.layout.size() == 0usize {
      // No allocation is necessary for zero-sized layouts.
      return self.layout.dangling_ptr().as_ptr();
    }

    if self.layout.align() <= POOL_ALIGNMENT {
      // Since the `layout` guarantees that alignment is a power of two, any
      // POOL_ALIGNMENT-byte-aligned address satisfies the requested alignment.
      return allocate(self.layout.size());
    }

    // Allocate additional space for alignment padding and the marker.
    // The underlying allocator guarantees POOL_ALIGNMENT-byte alignment.
    let pointer = allocate(self.layout.size() + self.layout.align());
    if pointer.is_null() {
      return pointer;
    }

    // Calculate the offset to the next aligned address.
    let offset = pointer.align_offset(self.layout.align());
    assert!(offset >= POOL_ALIGNMENT, "Insufficient space.");
    assert!(offset != usize::MAX, "Unable to align the pointer");

    unsafe {
      let aligned_pointer = pointer.add(offset);
      // Store the original pointer immediately before the aligned pointer so
      // that deallocate() can retrieve it and free the original allocation.
      aligned_pointer.cast::<Marker>().sub(1).write(Marker(pointer.cast()));
      aligned_pointer
    }
  }

  /// Deallocates a previously allocated memory block.
  ///
  /// # Description
  ///
  /// For non-zero-sized layouts, this method restores the original pointer
  /// returned by the underlying allocator before passing it to `deallocate`.
  ///
  /// When the requested alignment exceeds `POOL_ALIGNMENT`, the original
  /// allocation pointer is recovered from the [`Marker`] stored immediately
  /// before the aligned pointer. The recovered pointer is then validated
  /// against the expected alignment.
  ///
  /// ```txt
  ///   ... 0x100 0x108 0x110 0x118 0x120 0x128 0x130 ...
  ///  ├─────┼─────╆━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━┿━━━━━╅─────┤
  ///  │     │     ┃ PAD │ PAD │ 108 │  1  │  2  │  3  │  4  │ UNU ┃     │
  ///  └─────┴─────^━━━━━┷━━━━━┷━━o━━^━━━━━┷━━━━━┷━━━━━┷━━━━━┷━━━━━┹─────┘
  ///              ╰╴╴╴╴╴╴╴╴╴╴╴╴╴╴╯  ╰╴╴╴ given pointer
  ///              original pointer
  /// ```
  pub fn deallocate(&self, pointer: *mut u8, deallocate: impl FnOnce(*mut u8)) {
    if pointer.is_null() || self.layout.size() == 0usize {
      // Nothing to deallocate.
      return;
    }

    if self.layout.align() <= POOL_ALIGNMENT {
      // No adjustment needed for UEFI-guaranteed alignment.
      return deallocate(pointer);
    }

    // Recover the original allocation pointer stored before the aligned one.
    let original_pointer = unsafe { pointer.cast::<Marker>().sub(1).read().0 };
    // Ensure the recovered pointer produces the expected aligned pointer.
    let offset = original_pointer.align_offset(self.layout.align());
    assert_ne!(offset, usize::MAX, "Misaligned pointer.");
    assert_eq!(unsafe { original_pointer.add(offset) }, pointer);
    deallocate(original_pointer);
  }
}

pub struct GlobalAllocator {
  memory_type: EFI_MEMORY_TYPE,
}

impl GlobalAllocator {
  pub const fn new(memory_type: EFI_MEMORY_TYPE) -> Self {
    GlobalAllocator { memory_type }
  }
}

// NOTE: UEFI does not have realloc()
unsafe impl alloc::GlobalAlloc for GlobalAllocator {
  unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
    RawAllocation::from(layout).allocate(|total_size| {
      let mut pointer: *mut u8 = NULL_MUT();

      let status = unsafe {
        get_boot_services().AllocatePool(
          self.memory_type,
          total_size,
          addr_of_mut!(pointer).cast(),
        )
      };

      if status.is_error() { NULL_MUT() } else { pointer }
    })
  }

  unsafe fn dealloc(&self, given_pointer: *mut u8, layout: alloc::Layout) {
    RawAllocation::from(layout).deallocate(given_pointer, |pointer| {
      let status = unsafe { get_boot_services().FreePool(pointer.cast()) };
      status.unwrap();
    });
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn allocate_size_32_align_32() {
    let layout = Layout::from_size_align(32, 32).unwrap();
    let raw_allocator = RawAllocation::from(layout);

    #[repr(align(32))]
    struct Aligned<T>(T);
    let mut pool = Aligned([0u8; 128]);
    // Ensure the allocated pool is 32-byte aligned.
    assert_eq!(pool.0.as_ptr().align_offset(32), 0);

    // NOTE (2026-12-06): `ptr::is_aligned_to(usize)` is nightly.
    let original_pointer = unsafe { pool.0.as_mut_ptr().add(8) };
    assert_eq!(original_pointer.align_offset(POOL_ALIGNMENT), 0);
    let returned_pointer = raw_allocator.allocate(|size| {
      assert_eq!(size, 64);
      original_pointer
    });

    // The returned pointer must be the next 32-byte-aligned address.
    let expected_pointer = unsafe { pool.0.as_mut_ptr().add(32) };
    assert_eq!(returned_pointer, expected_pointer);

    // Verify that the original pointer is stored before the aligned pointer.
    assert_eq!(&pool.0[24..32], original_pointer.addr().to_ne_bytes());
    raw_allocator.deallocate(returned_pointer, |pointer| {
      assert_eq!(pointer, original_pointer)
    });
  }
}
