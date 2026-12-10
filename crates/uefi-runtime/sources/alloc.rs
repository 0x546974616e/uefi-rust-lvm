use {
  crate::globals::try_get_boot_services,
  ::core::{alloc, ptr::addr_of_mut},
  uefi_bindings::{tables::boot::EFI_MEMORY_TYPE, types::NULL_MUT},
  uefi_utils::const_assert,
};

/// Alignment marker
#[repr(transparent)]
pub struct Marker(*mut u8);

/// `AllocatePool()` guarantees 8-byte alignment.
pub const POOL_ALIGNMENT: usize = 8;
const_assert!(POOL_ALIGNMENT >= size_of::<Marker>());
const_assert!(POOL_ALIGNMENT >= align_of::<Marker>());

pub struct RawAllocation {
  layout: alloc::Layout,
}

impl From<alloc::Layout> for RawAllocation {
  fn from(layout: alloc::Layout) -> Self {
    RawAllocation { layout }
  }
}

impl RawAllocation {
  #[cfg(test)]
  /// See [`alloc::Layout::from_size_align()`].
  fn from_size_align(size: usize, align: usize) -> Self {
    Self::from(alloc::Layout::from_size_align(size, align).unwrap())
  }

  /// Returns a pointer to the next address aligned to the layout's alignment.
  ///
  /// The returned pointer is always strictly greater than `pointer`, even if
  /// `pointer` is already aligned.
  ///
  /// # Safety
  ///
  /// Both `pointer` and the resulting aligned pointer must be in bounds of (or
  /// one byte past the end of) that same allocation.
  #[inline]
  pub unsafe fn next_aligned(&self, pointer: *mut u8) -> *mut u8 {
    let align = self.layout.align();
    // The returned alignment is guaranteed to be non-zero power of two, so the
    // offset is always non-zero (specifically in `1..=align`), including when
    // the pointer is already aligned.
    pointer.map_addr(|pointer| pointer.wrapping_add(align) & !(align - 1))
  }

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
  ///               marker pointer
  /// ```
  ///
  /// # Panics
  ///
  /// This function does not [`panic!()`]; instead, it returns a null pointer
  /// on error, as specified by [`core::alloc::GlobalAlloc::alloc()`].
  pub fn allocate(&self, allocate: impl FnOnce(usize) -> *mut u8) -> *mut u8 {
    if self.layout.size() == 0usize {
      // No allocation is necessary for zero-sized layouts.
      // Create a dangling pointer that is properly aligned for this layout.
      return self.layout.dangling_ptr().as_ptr();
    }

    if self.layout.align() <= POOL_ALIGNMENT {
      // Since the `layout` guarantees that alignment is a power of two, any
      // POOL_ALIGNMENT-byte-aligned address satisfies the requested alignment.
      return allocate(self.layout.size());
    }

    // Allocate additional space for alignment padding and the marker.
    let Some(size) = self.layout.size().checked_add(self.layout.align()) else {
      // Overflow is a legitimate failure: report it as allocation failure.
      return NULL_MUT();
    };

    // The underlying allocator guarantees POOL_ALIGNMENT-byte alignment.
    let pointer = allocate(size);
    if pointer.is_null() {
      return NULL_MUT();
    }

    unsafe {
      let aligned_pointer = self.next_aligned(pointer);
      // Store the original pointer immediately before the aligned pointer so
      // that deallocate() can retrieve it and free the original allocation.
      aligned_pointer.cast::<Marker>().sub(1).write(Marker(pointer));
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
    if unsafe { self.next_aligned(original_pointer) } == pointer {
      // NOTE: Should we handle a potentially misaligned pointer?
      deallocate(original_pointer);
    }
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

// NOTE:
// - UEFI does not provide `realloc()`.
// - The global allocator must not `panic!()`.
unsafe impl alloc::GlobalAlloc for GlobalAllocator {
  unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
    let Some(boot_services) = try_get_boot_services() else {
      return NULL_MUT();
    };

    RawAllocation::from(layout).allocate(|total_size| {
      let mut pointer: *mut u8 = NULL_MUT();
      let status = unsafe {
        boot_services.AllocatePool(
          self.memory_type,
          total_size,
          addr_of_mut!(pointer).cast(),
        )
      };

      if status.is_error() { NULL_MUT() } else { pointer }
    })
  }

  unsafe fn dealloc(&self, given_pointer: *mut u8, layout: alloc::Layout) {
    if let Some(boot_services) = try_get_boot_services() {
      RawAllocation::from(layout).deallocate(given_pointer, |pointer| {
        let _status = unsafe { boot_services.FreePool(pointer.cast()) };
        // NOTE: How should we handle a failure (out-of-memory)?
      });
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// A fixed-size memory pool whose base address is aligned to 32 bytes.
  ///
  /// # Description
  ///
  /// Provides a controlled, suitably aligned memory region for testing raw
  /// allocation and pointer alignment behavior without relying on the system
  /// allocator.
  #[repr(align(32))]
  struct AllocatePool32<const N: usize>([u8; N]);

  impl<const N: usize> AllocatePool32<N> {
    /// Creates a zero-initialized memory pool.
    fn new() -> Self {
      let pool = AllocatePool32([0; N]);
      // Ensure the allocated pool is 32-byte aligned.
      // NOTE (2026-12-06): `ptr::is_aligned_to(usize)` is nightly.
      assert_eq!(pool.0.as_ptr().align_offset(32), 0);
      pool
    }

    /// Returns a pointer to the byte at the specified offset.
    ///
    /// # Panics
    ///
    /// Panics if the requested offset does not leave enough room for a
    /// pointer-sized region within the pool.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the returned pointer is used within the
    /// bounds and lifetime of the underlying pool.
    const fn offset(&self, offset: usize) -> *const u8 {
      assert!(offset + size_of::<*const u8>() <= N);
      unsafe { self.0.as_ptr().add(offset) }
    }

    /// Returns a mutable pointer to the byte at the specified offset.
    ///
    /// The pointer refers to the same location as [`Self::offset`].
    ///
    /// # Safety
    ///
    /// The caller must ensure that mutable access through the returned
    /// pointer does not violate Rust's aliasing rules.
    const fn offset_mut(&mut self, offset: usize) -> *mut u8 {
      self.offset(offset).cast_mut()
    }

    /// Reads the original allocation pointer stored in the marker immediately
    /// preceding the specified offset.
    ///
    /// # Description
    ///
    /// This is used to verify that an allocation's original base pointer can be
    /// recovered during deallocation.
    ///
    /// # Safety
    ///
    /// The memory immediately preceding `offset` must contain a valid,
    /// initialized [`Marker`] value.
    const unsafe fn marker_before(&self, offset: usize) -> *const u8 {
      unsafe { self.offset(offset).cast::<Marker>().sub(1).read().0 }
    }
  }

  /// Verifies that a failed allocation returns a null pointer and that
  /// deallocation does not invoke its callback for a null pointer.
  #[test]
  fn allocate_failure() {
    let allocator = RawAllocation::from_size_align(32, 32);
    assert!(allocator.allocate(|_| NULL_MUT()).is_null());
    allocator.deallocate(NULL_MUT(), |_| {
      panic!("Deallocate() must not be called on NULL pointer.");
    });
  }

  /// Verifies that an allocation requiring 4-byte alignment does not
  /// adjust an already suitably aligned pointer.
  #[test]
  fn allocate_4_bytes_aligned() {
    let mut pool = AllocatePool32::<128>::new();
    let allocator = RawAllocation::from_size_align(32, 4);

    let base_pointer = pool.offset_mut(8);
    assert_eq!(base_pointer.align_offset(4), 0); // Aligned.
    let returned_pointer = allocator.allocate(|size| {
      assert_eq!(size, 32);
      base_pointer
    });

    // No pointer adjustment was needed.
    assert_eq!(returned_pointer, base_pointer);
    allocator.deallocate(returned_pointer, |pointer| {
      assert_eq!(pointer, base_pointer)
    });
  }

  /// Verifies that a 32-byte-aligned base pointer is adjusted to the next
  /// 32-byte boundary and that the original pointer is stored in the marker.
  /// NOTE: The pointer is advanced even if it is already aligned because the
  /// deallocator cannot distinguish an adjusted pointer from the original one.
  #[test]
  fn allocate_32_bytes_aligned() {
    let mut pool = AllocatePool32::<128>::new();
    let allocator = RawAllocation::from_size_align(32, 32);

    let base_pointer = pool.offset_mut(0);
    assert_eq!(base_pointer.align_offset(32), 0); // Already aligned.
    let returned_pointer = allocator.allocate(|size| {
      assert_eq!(size, 64);
      base_pointer
    });

    // Verify next 32-byte-aligned address and marker.
    assert_eq!(returned_pointer, pool.offset_mut(32));
    assert_eq!(unsafe { pool.marker_before(32) }, base_pointer);
    allocator.deallocate(returned_pointer, |pointer| {
      assert_eq!(pointer, base_pointer);
    });
  }

  /// Verifies that an unaligned base pointer is adjusted to the next 32-byte
  /// boundary and that the original pointer is preserved in the marker for
  /// deallocation.
  #[test]
  fn allocate_32_bytes_unaligned() {
    let mut pool = AllocatePool32::<128>::new();
    let allocator = RawAllocation::from_size_align(32, 32);

    let base_pointer = pool.offset_mut(8);
    assert_ne!(base_pointer.align_offset(32), 0); // Unaligned.
    let returned_pointer = allocator.allocate(|size| {
      assert_eq!(size, 64);
      base_pointer
    });

    // Verify next 32-byte-aligned address and marker.
    assert_eq!(returned_pointer, pool.offset_mut(32));
    assert_eq!(unsafe { pool.marker_before(32) }, base_pointer);
    allocator.deallocate(returned_pointer, |pointer| {
      assert_eq!(pointer, base_pointer);
    });
  }
}
