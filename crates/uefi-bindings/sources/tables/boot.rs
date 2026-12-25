use {
  super::header::EFI_TABLE_HEADER,
  crate::{
    guid::EFI_GUID,
    status::EFI_STATUS,
    types::{EFI_EVENT, EFI_HANDLE, UINT32, UINTN, VOID},
  },
};

uefi_function! {
  #[version(2.11, "7.1.5")]
  /// Stops execution until an event is signaled.
  ///
  /// # Parameters
  ///
  /// * `NumberOfEvents` - The number of events in the `Event` array.
  /// * `Event`          - An array of `EFI_EVENT`.
  /// * `Index`          - Pointer to the index of the event which satisfied
  ///                      the wait condition.
  ///
  /// # Description
  ///
  /// This function must be called at priority level `TPL_APPLICATION`. If an
  /// attempt is made to call it at any other priority level, `EFI_UNSUPPORTED`
  /// is returned.
  ///
  /// The list of events in the `Event` array are evaluated in order from first
  /// to last, and this evaluation is repeated until an event is signaled or an
  /// error is detected. The following checks are performed on each event in the
  /// `Event` array.
  ///
  /// - If an event is of type `EVT_NOTIFY_SIGNAL`, then `EFI_INVALID_PARAMETER`
  ///   is returned and `Index` indicates the event that caused the failure.
  ///
  /// - If an event is in the signaled state, the signaled state is cleared and
  ///   `EFI_SUCCESS` is returned, and `Index` indicates the event that was
  ///   signaled.
  ///
  /// - If an event is not in the signaled state but does have a notification
  ///   function, the notification function is queued at the event's
  ///   notification task priority level. If the execution of the event's
  ///   notification function causes the event to be signaled, then the signaled
  ///   state is cleared, `EFI_SUCCESS` is returned, and `Index` indicates the
  ///   event that was signaled.
  ///
  /// To wait for a specified time, a timer event must be included in the
  /// `Event` array.
  ///
  /// To check if an event is signaled without waiting, an already signaled
  /// event can be used as the last event in the list being checked, or the
  /// `CheckEvent()` interface may be used.
  ///
  /// # Errors
  ///
  /// * `EFI_SUCCESS`           - The event indicated by `Index` was signaled.
  /// * `EFI_INVALID_PARAMETER` - `NumberOfEvents` is 0.
  /// * `EFI_INVALID_PARAMETER` - The event indicated by `Index` is of
  ///                             type `EVT_NOTIFY_SIGNAL`.
  /// * `EFI_UNSUPPORTED`       - The current TPL is not `TPL_APPLICATION`.
  pub fn EFI_WAIT_FOR_EVENT for EFI_BOOT_SERVICES::WaitForEvent(
    #[in] NumberOfEvents: UINTN,
    #[in] Event: *const EFI_EVENT,
    #[out] Index: *mut UINTN,
  ) -> EFI_STATUS;
}

uefi_enum! {
  #[version(2.11, "7.2.1")]
  /// Enumeration of memory types introduced in UEFI.
  ///
  /// # See
  ///
  /// - [Memory Type Usage before `ExitBootServices()`][before]
  /// - [Memory Type Usage after `ExitBootServices()`][after]
  ///
  /// [before]: https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html#memory-type-usage-before-exitbootservices
  /// [after]: https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html#memory-type-usage-after-exitbootservices
  pub enum EFI_MEMORY_TYPE {
    /// Not used.
    EfiReservedMemoryType = 0,

    /// The code portions of a loaded application.
    /// (Note that UEFI OS loaders are UEFI applications.)
    EfiLoaderCode = 1,

    /// The data portions of a loaded application and the default data
    /// allocation type used by an application to allocate pool memory.
    EfiLoaderData = 2,

    /// The code portions of a loaded Boot Services Driver.
    EfiBootServicesCode = 3,

    /// The data portions of a loaded Boot Serves Driver, and the default data
    /// allocation type used by a Boot Services Driver to allocate pool memory.
    EfiBootServicesData = 4,

    /// The code portions of a loaded Runtime Services Driver.
    EfiRuntimeServicesCode = 5,

    /// The data portions of a loaded Runtime Services Driver and the default
    /// data allocation type used by a Runtime Services Driver to allocate pool
    /// memory.
    EfiRuntimeServicesData = 6,

    /// Free (unallocated) memory.
    EfiConventionalMemory = 7,

    /// Memory in which errors have been detected.
    EfiUnusableMemory = 8,

    /// Memory that holds the ACPI tables.
    EfiACPIReclaimMemory = 9,

    /// Address space reserved for use by the firmware.
    EfiACPIMemoryNVS = 10,

    /// Used by system firmware to request that a memory-mapped IO region be
    /// mapped by the OS to a virtual address so it can be accessed by EFI
    /// runtime services.
    EfiMemoryMappedIO = 11,

    /// System memory-mapped IO region that is used to translate memory cycles
    /// to IO cycles by the processor.
    EfiMemoryMappedIOPortSpace = 12,

    /// Address space reserved by the firmware for code that is part of the
    /// processor.
    EfiPalCode = 13,

    /// A memory region that operates as `EfiConventionalMemory`. However it
    /// happens to also support byte-addressable non-volatility.
    EfiPersistentMemory = 14,

    /// A memory region that describes system memory that has not been accepted
    /// by a corresponding call to the underlying isolation architecture.
    ///
    /// A memory region that represents unaccepted memory, that must be accepted
    /// by the boot target before it can be used. Unless otherwise noted, all
    /// other EFI memory types are accepted. For platforms that support
    /// unaccepted memory, all unaccepted valid memory will be reported as
    /// unaccepted in the mem- ory map. Unreported physical address ranges must
    /// be treated as not-present memory.
    EfiUnacceptedMemoryType = 15,

    EfiMaxMemoryType = 16,

    /// Values in the range `0x70000000`..`0x7FFFFFFF` are reserved for OEM use.
    MEMORY_TYPE_OEM_RESERVED_MIN = 0x70000000,

    /// Values in the range `0x70000000`..`0x7FFFFFFF` are reserved for OEM use.
    MEMORY_TYPE_OEM_RESERVED_MAX = 0x7FFFFFFF,

    /// Values in the range `0x80000000`..`0xFFFFFFFF` are reserved for use by
    /// UEFI OS loaders that are provided by operating system vendors.
    MEMORY_TYPE_OS_RESERVED_MIN = 0x80000000,

    /// Values in the range `0x80000000`..`0xFFFFFFFF` are reserved for use by
    /// UEFI OS loaders that are provided by operating system vendors.
    MEMORY_TYPE_OS_RESERVED_MAX = 0xFFFFFFFF,
  }
}

uefi_function! {
  #[version(2.11, "7.2.4")]
  /// Allocates pool memory.
  ///
  /// # Parameters
  ///
  /// * `PoolType` - The type of pool to allocate.
  /// * `Size`     - The number of bytes to allocate from the pool.
  /// * `Buffer`   - A pointer to a pointer to the allocated buffer if the call
  ///                succeeds; undefined otherwise.
  ///
  /// # Note
  ///
  /// UEFI applications and UEFI drivers must not allocate memory of type
  /// `EfiReservedMemoryType`.
  ///
  /// # Description
  ///
  /// The `AllocatePool()` function allocates a memory region of `Size` bytes
  /// from memory of type `PoolType` and returns the address of the allocated
  /// memory in the location referenced by `Buffer`. This function allocates
  /// pages from `EfiConventionalMemory` as needed to grow the requested pool
  /// type. All allocations are eight-byte aligned.
  ///
  /// The allocated pool memory is returned to the available pool with the
  /// [`EFI_BOOT_SERVICES::FreePool()`] function.
  ///
  /// # Errors
  ///
  /// - `EFI_SUCCESS`           - The requested number of bytes was allocated.
  /// - `EFI_OUT_OF_RESOURCES`  - The pool requested could not be allocated.
  /// - `EFI_INVALID_PARAMETER` - `PoolType` is in the range [`EfiMaxMemoryType`,
  ///                             `0x6FFFFFFF`].
  /// - `EFI_INVALID_PARAMETER` - `PoolType` is `EfiPersistentMemory`.
  /// - `EFI_INVALID_PARAMETER` - `Buffer` is `NULL`.
  pub fn EFI_ALLOCATE_POOL for EFI_BOOT_SERVICES::AllocatePool (
    #[in] PoolType: EFI_MEMORY_TYPE,
    #[in] Size: UINTN,
    #[out] Buffer: *mut *const VOID,
  ) -> EFI_STATUS;
}

uefi_function! {
  #[version(2.11, "7.2.5")]
  /// Returns pool memory to the system.
  ///
  /// # Parameters
  ///
  /// * `Buffer` - Pointer to the buffer to free.
  ///
  /// # Description
  ///
  /// The `FreePool()` function returns the memory specified by `Buffer` to the
  /// system. On return, the memory’s type is `EfiConventionalMemory`. The
  /// `Buffer` that is freed must have been allocated by `AllocatePool()`.
  ///
  /// # Errors
  ///
  /// * `EFI_SUCCESS`           - The memory was returned to the system.
  /// * `EFI_INVALID_PARAMETER` - `Buffer` was invalid.
  pub fn EFI_FREE_POOL for EFI_BOOT_SERVICES::FreePool(
    #[in] Buffer: *const VOID,
  ) -> EFI_STATUS;
}

uefi_enum! {
  #[version(2.11, "7.3.6")]
  /// Enumeration of *EFI Locate Search Types*.
  pub enum EFI_LOCATE_SEARCH_TYPE {
    /// Retrieve all the handles in the handle database.
    ///
    /// In `EFI_LOCATE_HANDLE` and `EFI_LOCATE_HANDLE_BUFFER`, `Protocol` and
    /// `SearchKey` are ignored and the function returns an array of every
    /// handle in the system.
    AllHandles = 0,

    /// Retrieve the next handle fron a `RegisterProtocolNotify()` event.
    ///
    /// SearchKey supplies the Registration value returned by
    /// `EFI_BOOT_SERVICES.RegisterProtocolNotify()`. The function returns the
    /// next handle that is new for the registration. Only one handle is
    /// returned at a time, starting with the first, and the caller must loop
    /// until no more handles are returned. Protocol is ignored for this search
    /// type.
    ByRegisterNotify = 1,

    /// Retrieve the set of handles from the handle database that support a
    /// specified protocol.
    ///
    /// All handles that support `Protocol` are returned. `SearchKey` is ignored
    /// for this search type.
    ByProtocol = 2,
  }
}

uefi_function! {
  #[version(2.11, "7.3.7")]
  /// Queries a handle to determine if it supports a specified protocol.
  ///
  /// # Parameters
  ///
  /// * `Handle`    - The handle being queried. If `Handle` is `NULL`, then
  ///                 `EFI_INVALID_PARAMETER` is returned.
  /// * `Protocol`  - The published unique identifier of the protocol. It is the
  ///                 caller's responsibility to pass in a valid GUID. For a
  ///                 description of valid GUID values, see "Links to
  ///                 UEFI-Related Documents" (<http://uefi.org/uefi>) under the
  ///                 heading "RFC 4122".
  /// * `Interface` - Supplies the address where a pointer to the corresponding
  ///                 `Protocol` interface is returned. `NULL` will be returned
  ///                 in `*Interface` if a structure is not associated with
  ///                 `Protocol`.
  ///
  /// # Description
  ///
  /// The `HandleProtocol()` function queries `Handle` to determine if it
  /// supports `Protocol`. If it does, then on return `Interface` points to a
  /// pointer to the corresponding protocol interface. `Interface` can then be
  /// passed to any protocol service to identify the context of the request.
  ///
  /// # EFI 1.10 Extension
  ///
  /// The `HandleProtocol()` function is still available for use by old EFI
  /// applications and drivers. However, all new applications and drivers
  /// should use `OpenProtocol()` in place of `HandleProtocol()`. The following
  /// code fragment shows a possible implementation of `HandleProtocol()` using
  /// `OpenProtocol()`. The variable `EfiCoreImageHandle` is the image handle of
  /// the EFI core.
  ///
  /// ```c
  /// EFI_STATUS
  /// HandleProtocol(
  ///   IN EFI_HANDLE Handle,
  ///   IN EFI_GUID *Protocol,
  ///   OUT VOID** Interface)
  /// {
  ///   return OpenProtocol(
  ///     Handle,
  ///     Protocol,
  ///     Interface,
  ///     EfiCoreImageHandle,
  ///     NULL,
  ///     EFI_OPEN_PROTOCOL_BY_HANDLE_PROTOCOL
  ///   );
  /// }
  /// ```
  ///
  /// # Errors
  ///
  /// * `EFI_SUCCESS`           - The interface information for the specified
  ///                             protocol was returned.
  /// * `EFI_UNSUPPORTED`       - The device does not support the specified
  ///                             protocol.
  /// * `EFI_INVALID_PARAMETER` - `Buffer`, `Protocol` or `Interface` is `NULL`.
  pub fn EFI_HANDLE_PROTOCOL for EFI_BOOT_SERVICES::HandleProtocol(
    #[in] Handle: EFI_HANDLE,
    #[in] Protocol: *const EFI_GUID,
    #[out] Interface: *mut *const VOID,
  ) -> EFI_STATUS;
}

uefi_function! {
  #[version(2.11, "7.3.15")]
  /// Returns an array of handles that support the requested protocol in a
  /// buffer allocated from pool.
  ///
  /// # Parameters
  ///
  /// * `SearchType` - Specifies which handle(s) are to be returned.
  /// * `Protocol`   - Provides the protocol to search by. This parameter is
  ///                  only valid for a `SearchType` of `ByProtocol`.
  /// * `SearchKey`  - Supplies the search key depending on the `SearchType`.
  /// * `NoHandles`  - The number of handles returned in `Buffer`.
  /// * `Buffer`     - A pointer to the buffer to return the requested array of
  ///                  handles that support `Protocol`.
  ///
  ///   This buffer is allocated with a call to the Boot Service
  ///   `EFI_BOOT_SERVICES.AllocatePool()`. It is the caller's responsibility to
  ///   call the Boot Service `EFI_BOOT_SERVICES.FreePool()` when the caller no
  ///   longer requires the contents of `Buffer`.
  ///
  /// # Description
  ///
  /// The `LocateHandleBuffer()` function returns one or more handles that match
  /// the `SearchType` request. `Buffer` is allocated from pool, and the number
  /// of entries in `Buffer` is returned in `NoHandles`. Each `SearchType` is
  /// described in [`EFI_LOCATE_SEARCH_TYPE`].
  ///
  /// If `NoHandles` or `Buffer` is `NULL`, then `EFI_INVALID_PARAMETER` is
  /// returned.  If there are no handles in the handle database that match the
  /// search criteria, then `EFI_NOT_FOUND` is returned. If there are not
  /// enough resources available to allocate `Buffer`, then
  /// `EFI_OUT_OF_RESOURCES` is returned.
  ///
  /// # Errors
  ///
  /// * `EFI_SUCCESS`           - The array of handles was returned in `Buffer`,
  ///                             and the number of handles in `Buffer` was
  ///                             returned in `NoHandles`.
  /// * `EFI_INVALID_PARAMETER` - `NoHandles` is `NULL`
  /// * `EFI_INVALID_PARAMETER` - `Buffer` is `NULL`
  /// * `EFI_NOT_FOUND`         - No handles match the search.
  /// * `EFI_OUT_OF_RESOURCES`  - There is not enough pool memory to store the
  ///                             matching results.
  pub fn EFI_LOCATE_HANDLE_BUFFER for EFI_BOOT_SERVICES::LocateHandleBuffer(
    #[in] SearchType: EFI_LOCATE_SEARCH_TYPE,
    #[in(optional)] Protocol: *const EFI_GUID,
    #[in(optional)] SearchKey: *const VOID,
    #[out] NoHandles: *mut UINTN,
    #[out] Buffer: *mut *const EFI_HANDLE,
  ) -> EFI_STATUS;
}

uefi_function! {
  #[version(2.11, "7.3.16")]
  /// Returns the first protocol instance that matches the given protocol.
  ///
  /// # Parameters
  ///
  /// * `Protocol`     - Provides the protocol to search for.
  /// * `Registration` - Optional registration key returned from
  ///                    `EFI_BOOT_SERVICES.RegisterProtocolNotify()`. If
  ///                    `Registration` is `NULL`, then it is ignored.
  /// * `Interface`    - On return, a pointer to the first interface that
  ///                    matches Protocol and Registration.
  ///
  /// # Description
  ///
  /// The `LocateProtocol()` function finds the first device handle that support
  /// Protocol, and returns a pointer to the protocol interface from that handle
  /// in `Interface`. If no protocol instances are found, then `Interface` is
  /// set to `NULL`.
  ///
  /// If `Registration` is `NULL`, and there are no handles in the handle
  /// database that support Protocol, then `EFI_NOT_FOUND` is returned.
  ///
  /// If `Registration` is not `NULL`, and there are no new handles for
  /// `Registration`, then `EFI_NOT_FOUND` is returned.
  ///
  /// # Errors
  ///
  /// * `EFI_SUCCESS`           - A protocol instance matching `Protocol` was
  ///                             found and returned in `Interface`.
  /// * `EFI_INVALID_PARAMETER` - `Interface` or `Protocol` is `NULL`.
  /// * `EFI_NOT_FOUND`         - No protocol instances were found that match
  ///                             `Protocol` and `Registration`.
  pub fn EFI_LOCATE_PROTOCOL for EFI_BOOT_SERVICES::LocateProtocol(
    #[in] Protocol: *const EFI_GUID ,
    #[in(optional)] Registration: *const VOID,
    #[out] Interface: *mut *const VOID,
  ) -> EFI_STATUS;
}

uefi_function! {
  #[version(2.11, "7.5.7")]
  /// Computes and returns a 32-bit CRC for a data buffer.
  ///
  /// # Parameters
  ///
  /// * `Data`     - A pointer to the buffer on which the 32-bit CRC is to be
  ///                computed.
  /// * `DataSize` - The number of bytes in the buffer `Data`.
  /// * `Crc32`    - The 32-bit CRC that was computed for the data buffer
  ///                specified by `Data` and `DataSize`.
  ///
  /// # Description
  ///
  /// This function computes the 32-bit CRC for the data buffer specified by
  /// `Data` and `DataSize`. If the 32-bit CRC is computed, then it is returned
  /// in `Crc32` and `EFI_SUCCESS` is returned.
  ///
  /// # Errors
  ///
  /// * EFI_SUCCESS           - The 32-bit CRC was computed for the data buffer
  ///                           and returned in `Crc32`.
  /// * EFI_INVALID_PARAMETER - `Data` is `NULL`, `Crc32` is `NULL` or
  ///                           `DataSize` is 0.
  pub fn EFI_CALCULATE_CRC32 for EFI_BOOT_SERVICES::CalculateCrc32(
    #[in] Data: *const VOID,
    #[in] DataSize: UINTN,
    #[out] Crc32: *const UINT32,
  ) -> EFI_STATUS;
}

uefi_struct! {
  #[version(2.11, "4.4.1")]
  /// Contains a table header and pointers to all of the boot services.
  ///
  /// UEFI uses the *EFI Boot Services Table*, which contains a table header and
  /// pointers to all of the boot services. Except for the table header, all
  /// elements in the *EFI Boot Services Tables* are prototypes of function
  /// pointers to functions as defined in [Chapter 7: Services - Boot
  /// Services](#). The function pointers in this table are not valid after the
  /// operating system has taken control of the platform with a call to
  /// `EFI_BOOT_SERVICES.ExitBootServices()`.
  pub struct EFI_BOOT_SERVICES {
    /// The table header for the EFI Boot Services Table.
    ///
    /// This header contains the `EFI_BOOT_SERVICES_SIGNATURE` and
    /// `EFI_BOOT_SERVICES_REVISION` values along with the size of the
    /// `EFI_BOOT_SERVICES` structure and a 32-bit CRC to verify that the
    /// contents of the *EFI Boot Services Table* are valid.
    Header: EFI_TABLE_HEADER,

    ////////////////////////// Task Priority Services //////////////////////////

    /// Raises the task priority level.
    RaiseTPL: #[todo], // EFI 1.0+

    /// Restores/lowers the task priority level.
    RestoreTPL: #[todo], // EFI 1.0+

    ///////////////////////////// Memory Services //////////////////////////////

    /// Allocates pages of a particular type.
    AllocatePages: #[todo], // EFI 1.0+

    /// Frees allocated pages.
    FreePages: #[todo], // EFI 1.0+

    /// Returns the current boot services memory map and memory map key.
    GetMemoryMap: #[todo], // EFI 1.0+

    /// Allocates a pool of a particular type.
    AllocatePool: #[function] EFI_ALLOCATE_POOL, // EFI 1.0+

    /// Frees allocated pool.
    FreePool: #[function] EFI_FREE_POOL, // EFI 1.0+

    ////////////////////////// Event & Timer Services //////////////////////////

    /// Creates a general-purpose event structure.
    CreateEvent: #[todo], // EFI 1.0+

    /// Sets an event to be signaled at a particular time.
    SetTimer: #[todo], // EFI 1.0+

    /// Stops execution until an event is signaled.
    WaitForEvent: #[function] EFI_WAIT_FOR_EVENT, // EFI 1.0+

    /// Signals an event.
    SignalEvent: #[todo], // EFI 1.0+

    /// Closes and frees an event structure.
    CloseEvent: #[todo], // EFI 1.0+

    /// Checks whether an event is in the signaled state.
    CheckEvent: #[todo], // EFI 1.0+

    //////////////////////// Protocol Handler Services /////////////////////////

    /// Installs a protocol interface on a device handle.
    InstallProtocolInterface: #[todo], // EFI 1.0+

    /// Reinstalls a protocol interface on a device handle.
    ReinstallProtocolInterface: #[todo], // EFI 1.0+

    /// Removes a protocol interface from a device handle.
    UninstallProtocolInterface: #[todo], // EFI 1.0+

    /// Queries a handle to determine if it supports a specified protocol.
    HandleProtocol: #[function] EFI_HANDLE_PROTOCOL, // EFI 1.0+

    /// Reserved. Must be `NULL`.
    Reserved: *const VOID, // EFI 1.0+

    /// Registers an event that is to be signaled whenever an interface is
    /// installed for a specified protocol.
    RegisterProtocolNotify: #[todo], // EFI 1.0+

    /// Returns an array of handles that support a specified protocol.
    LocateHandle: #[todo], // EFI 1.0+

    /// Locates all devices on a device path that support a specified protocol
    /// and returns the handle to the device that is closest to the path.
    LocateDevicePath: #[todo], // EFI 1.0+

    /// Adds, updates, or removes a configuration table from the EFI System Table.
    InstallConfigurationTable: #[todo], // EFI 1.0+

    ////////////////////////////// Image Services //////////////////////////////

    /// Loads an EFI image into memory.
    LoadImage: #[todo], // EFI 1.0+

    /// Transfers control to a loaded image’s entry point.
    StartImage: #[todo], // EFI 1.0+

    /// Exits the image’s entry point.
    Exit: #[todo], // EFI 1.0+

    /// Unloads an image.
    UnloadImage: #[todo], // EFI 1.0+

    /// Terminates boot services.
    ExitBootServices: #[todo], // EFI 1.0+

    ////////////////////////// Miscellaneous Services //////////////////////////

    /// Returns a monotonically increasing count for the platform.
    GetNextMonotonicCount: #[todo], // EFI 1.0+

    /// Stalls the processor.
    Stall: #[todo], // EFI 1.0+

    /// Resets and sets a watchdog timer used during boot services time.
    SetWatchdogTimer: #[todo], // EFI 1.0+

    ///////////////////////// Driver Support Services //////////////////////////

    /// Uses a set of precedence rules to find the best set of drivers to manage
    /// a controller.
    ConnectController: #[todo], // EFI 1.1

    /// Informs a set of drivers to stop managing a controller.
    DisconnectController: #[todo], // EFI 1.1+

    ///////////////////// Open and Close Protocol Services /////////////////////

    /// Adds elements to the list of agents consuming a protocol interface.
    OpenProtocol: #[todo], // EFI 1.1+

    /// Removes elements from the list of agents consuming a protocol interface.
    CloseProtocol: #[todo], // EFI 1.1+

    /// Retrieve the list of agents that are currently consuming a protocol
    /// interface.
    OpenProtocolInformation: #[todo], // EFI 1.1+

    ///////////////////////////// Library Services /////////////////////////////

    /// Retrieves the list of protocols installed on a handle. The return buffer
    /// is automatically allocated.
    ProtocolsPerHandle: #[todo], // EFI 1.1+

    /// Retrieves the list of handles from the handle database that meet the
    /// search criteria. The return buffer is automatically allocated.
    LocateHandleBuffer: #[function] EFI_LOCATE_HANDLE_BUFFER, // EFI 1.1+

    /// Finds the first handle in the handle database the supports the requested
    /// protocol.
    LocateProtocol: #[function] EFI_LOCATE_PROTOCOL, // EFI 1.1+

    /// Installs one or more protocol interfaces onto a handle.
    InstallMultipleProtocolInterfaces: #[todo], // EFI 1.1+

    /// Uninstalls one or more protocol interfaces from a handle.
    UninstallMultipleProtocolInterfaces: #[todo], // EFI 1.1+

    /////////////////////////// 32-bit CRC Services ////////////////////////////

    /// Computes and returns a 32-bit CRC for a data buffer.
    CalculateCrc32: #[function] EFI_CALCULATE_CRC32, // EFI 1.1+

    ////////////////////////// Miscellaneous Services //////////////////////////

    /// Copies the contents of one buffer to another buffer.
    CopyMem: #[todo], // EFI 1.1+

    /// Fills a buffer with a specified value.
    SetMem: #[todo], // EFI 1.1+

    /// Creates an event structure as part of an event group.
    CreateEventEx: #[todo], // EFI 2.0+
  }
}
