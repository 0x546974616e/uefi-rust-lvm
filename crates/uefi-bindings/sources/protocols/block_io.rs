use crate::{BOOLEAN, EFI_LBA, EFI_STATUS, UINT32, UINT64, UINTN, VOID};

pub const EFI_BLOCK_IO_PROTOCOL_REVISION2: UINT64 = 0x00020001;
pub const EFI_BLOCK_IO_PROTOCOL_REVISION3: UINT64 = (2 << 16) | 31;

uefi_guid! {
  #[version(2.11, "13.9.1")]
  /// This protocol provides control over block devices.
  pub const EFI_BLOCK_IO_PROTOCOL_GUID =
    "964E5B21-6459-11D2-8E39-00A0C969723B";
}

uefi_struct! {
  #[version(2.11, "13.9.1")]
  /// read-only data related to `EFI_BLOCK_IO_MEDIA`.
  ///
  /// The following data values in `EFI_BLOCK_IO_MEDIA` are read-only and are
  /// updated by the code that produces the `EFI_BLOCK_IO_PROTOCOL` functions.
  pub struct EFI_BLOCK_IO_MEDIA {
    /// The current media ID. If the media changes, this value is changed.
    pub MediaId: UINT32,

    /// `TRUE` if the media is removable; otherwise, `FALSE`.
    RemovableMedia: BOOLEAN,

    /// `TRUE` if there is a media currently present in the device; otherwise,
    /// `FALSE`.
    ///
    /// This field shows the media present status as of the most recent
    /// `EFI_BLOCK_IO_PROTOCOL.ReadBlocks()` or `WriteBlocks()` call.
    pub MediaPresent: BOOLEAN,

    /// `TRUE` if LBA 0 is the first block of a partition; otherwise `FALSE`.
    ///
    /// `TRUE` if the `EFI_BLOCK_IO_PROTOCOL` was produced to abstract partition
    /// structures on the disk. `FALSE` if the BLOCK_IO protocol was produced
    /// to abstract the logical blocks on a hardware device.
    pub LogicalPartition: BOOLEAN,

    /// `TRUE` if the media is marked read-only otherwise, `FALSE`.
    ///
    /// This field shows the read-only status as of the most recent
    /// `EFI_BLOCK_IO_PROTOCOL.WriteBlocks()` call.
    ReadOnly: BOOLEAN,

    /// `TRUE` if the `WriteBlocks()` function caches write data.
    WriteCaching: BOOLEAN,

    /// The intrinsic block size of the device.
    ///
    /// If the media changes, then this field is updated. Returns the number of
    /// bytes per logical block. For ATA devices, this is reported in IDENTIFY
    /// DEVICE data words 117-118 (i.e., *Words per Logical Sector*) (see
    /// ATA8-ACS). For SCSI devices, this is reported in the READ CAPACITY (16)
    /// parameter data *Logical Block Length In Bytes* field (see SBC-3).
    pub BlockSize: UINT32,

    /// Supplies the alignment requirement for any buffer used in a data
    /// transfer.
    ///
    /// `IoAlign` values of `0` and `1` mean that the buffer can be placed
    /// anywhere in memory. Otherwise, `IoAlign` must be a power of `2`, and the
    /// requirement is that the start address of a buffer must be evenly
    /// divisible by `IoAlign` with no remainder.
    IoAlign: UINT32,

    /// The last LBA on the device.
    ///
    /// If the media changes, then this field is updated. For ATA devices, this
    /// is reported in IDENTIFY DEVICE data words 60-61 (i.e., Total number of
    /// user addressable logical sectors) (see ATA8-ACS) minus one. For SCSI
    /// devices, this is reported in the READ CAPACITY (16) parameter data
    /// *Returned Logical Block Address* field (see SBC-3) minus one.
    LastBlock: EFI_LBA,

    /// Returns the first LBA is aligned to a physical block boundary.
    ///
    /// Only present if [`EFI_BLOCK_IO_PROTOCOL::Revision`] is greater than or
    /// equal to [`EFI_BLOCK_IO_PROTOCOL_REVISION2`]. Returns the first LBA that
    /// is aligned to a physical block boundary (See [GPT overview](#)). Note
    /// that this field follows the SCSI definition, not the ATA definition. If
    /// `LogicalPartition` is `TRUE` this value will be zero.
    LowestAlignedLba: EFI_LBA,

    /// Returns the number of logical blocks per physical block.
    ///
    /// Only present if [`EFI_BLOCK_IO_PROTOCOL::Revision`] is greater than or
    /// equal to [`EFI_BLOCK_IO_PROTOCOL_REVISION2`]. Returns the number of
    /// logical blocks per physical block (See [GPT overview](#)) . Unlike the
    /// ATA and SCSI fields that provide the information for this field, this
    /// field does not contain an exponential value. A value of `0` means there
    /// is either one logical block per physical block, or there are more than
    /// one physical block per logical block. If `LogicalPartition` is `TRUE`
    /// this value will be zero.
    LogicalBlocksPerPhysicalBlock: UINT32,

    /// Returns the optimal transfer length granularity as a number of logical
    /// blocks.
    ///
    /// Only present if [`EFI_BLOCK_IO_PROTOCOL::Revision`] is greater than or
    /// equal to `EFI_BLOCK_IO_PROTOCOL_REVISION3`. Returns the optimal transfer
    /// length granularity as a number of logical blocks (See [GPT overview](#)).
    /// A value of `0` means there is no reported optimal transfer length
    /// granularity. If `LogicalPartition` is `TRUE` this value will be zero.
    OptimalTransferLengthGranularity: UINT32,
  }
}

uefi_function! {
  #[version(2.11, "13.9.3")]
  /// Reads the requested number of blocks from the device.
  ///
  /// # Parameters
  ///
  /// * `This`       - Indicates a pointer to the calling context.
  /// * `MediaId`    - The media ID that the read request is for.
  /// * `LBA`        - The starting logical block address to read from on the
  ///                  device.
  /// * `BufferSize` - The size of the `Buffer` in bytes. This must be a
  ///                  multiple of the intrinsic block size of the device.
  /// * `Buffer`     - A pointer to the destination buffer for the data. The
  ///                  caller is responsible for either having implicit or
  ///                  explicit ownership of the buffer.
  ///
  /// # Description
  ///
  /// The `ReadBlocks()` function reads the requested number of blocks from the
  /// device. All the blocks are read, or an error is returned.
  ///
  /// If there is no media in the device, the function returns `EFI_NO_MEDIA`.
  /// If the `MediaId` is not the ID for the current media in the device, the
  /// function returns `EFI_MEDIA_CHANGED`. The function must return
  /// `EFI_NO_MEDIA` or `EFI_MEDIA_CHANGED` even if `LBA`, `BufferSize`, or
  /// `Buffer` are invalid so the caller can probe for changes in media state.
  ///
  /// # Errors
  ///
  /// * `EFI_SUCCESS`           - The data was read correctly from the device.
  /// * `EFI_DEVICE_ERROR`      - The device reported an error while attempting
  ///                             to perform the read operation.
  /// * `EFI_NO_MEDIA`          - There is no media in the device.
  /// * `EFI_MEDIA_CHANGED`     - The MediaId is not for the current media.
  /// * `EFI_BAD_BUFFER_SIZE`   - The `BufferSize` parameter is not a multiple
  ///                             of the intrinsic block size of the device.
  /// * `EFI_INVALID_PARAMETER` - The read request contains LBAs that are not
  ///                             valid, or the buffer is not on proper alignment.
  pub fn EFI_BLOCK_READ for EFI_BLOCK_IO_PROTOCOL::ReadBlocks(
    &This,
    #[in] MediaId: UINT32,
    #[in] LBA: EFI_LBA,
    #[in] BufferSize: UINTN,
    #[out] Buffer: *mut VOID,
  ) -> EFI_STATUS;
}

uefi_struct! {
  #[version(2.11, "13.9.1")]
  /// This protocol provides control over block devices.
  ///
  /// The `LogicalPartition` is `TRUE` if the device handle is for a partition.
  /// For media that have only one partition, the value will always be `TRUE`.
  /// For media that have multiple partitions, this value is `FALSE` for the
  /// handle that accesses the entire device. The firmware is responsible for
  /// adding device handles for each partition on such media.
  ///
  /// The firmware is responsible for adding an `EFI_DISK_IO_PROTOCOL` interface
  /// to every `EFI_BLOCK_IO_PROTOCOL` interface in the system. The
  /// `EFI_DISK_IO_PROTOCOL` interface allows byte-level access to devices.
  pub struct EFI_BLOCK_IO_PROTOCOL {
    /// The revision to which the block IO interface adheres.
    ///
    /// All future revisions must be backwards compatible. If a future version
    /// is not backwards compatible it is not the same GUID.
    pub Revision: UINT64,

    /// A pointer to the [`EFI_BLOCK_IO_MEDIA`] data for this device.
    pub Media: #[pointer] pub EFI_BLOCK_IO_MEDIA,

    /// Resets the block device hardware.
    Reset: #[todo],

    /// Reads the requested number of blocks from the device.
    ReadBlocks: #[function] EFI_BLOCK_READ,

    /// Writes the requested number of blocks to the device.
    WriteBlocks: #[todo],

    /// Flushes any cache blocks.
    ///
    /// This function is optional and only needs to be supported on block
    /// devices that cache writes.
    FlushBlocks: #[todo],
  }
}
