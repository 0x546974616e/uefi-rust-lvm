
# UEFI

[LVM](https://wiki.archlinux.org/title/LVM) parser in UEFI with Rust (*WIP*).

![Example](Example.png)

## Disk images

### Prepare image

```sh
dd if=/dev/zero of=/tmp/disk1.img bs=512 count=64000
dd if=/dev/zero of=/tmp/disk2.img bs=512 count=64000

losetup --partscan /dev/loop1 /tmp/disk1.img
losetup --partscan /dev/loop2 /tmp/disk2.img
```

### MBR partitioning

```txt
/tmp/disk1.img (MBR)
└── /dev/loop1
    ├── loop1p1 (test-1)
    ├── loop1p2 (test-2)
    └── loop1p3 (test-3)
```

```sh
sfdisk -T
# 83 Linux
# 8E Linux LVM

sfdisk /dev/loop1 <<EOF
label: dos
sector-size: 512
unit: sectors

1: size=12000, type=83, name=test-1
2: size=12000, type=8E, name=test-2
3: size=12000, type=8E, name=test-3
EOF
```

### GPT partitioning

```txt
/tmp/disk2.img (GPT)
└── /dev/loop2
    ├── loop2p1 (test-4)
    ├── loop2p2 (test-5)
    └── loop2p3 (test-6)
```

```sh
sfdisk -T -X gpt
# 0FC63DAF-8483-4772-8E79-3D69D8477DE4 Linux filesystem
# E6D6D379-F507-44C2-A23C-238F2A3DF928 Linux LVM

sfdisk /dev/loop2 <<EOF
label: gpt
sector-size: 512
unit: sectors

1: size=12000, type=E6D6D379-F507-44C2-A23C-238F2A3DF928, name=test-4
2: size=12000, type=E6D6D379-F507-44C2-A23C-238F2A3DF928, name=test-5
3: size=12000, type=E6D6D379-F507-44C2-A23C-238F2A3DF928, name=test-6
EOF
```

### LVM

```txt
┌─────────────────────────────┬─────────────────────────────┐
│        disk1 (loop1)        │        disk2 (loop2)        │
├─────────┬─────────┬─────────┼─────────┬─────────┬─────────┤
│ loop1p1 │ loop1p2 │ loop1p3 │ loop2p1 │ loop2p2 │ loop2p3 │
└─────────┼─────────┴─────────┴─────────┼─────────┴─────────┤
          │             VG1             │        VG2        │
          ├──────────────┬──────────────┼─────────┬─────────┤
          │      LV1     │     LV2      │   LV3   │   LV4   │
          └──────────────┴──────────────┴─────────┴─────────┘
```

```sh
pvcreate /dev/loop1p2
pvcreate /dev/loop1p3
pvcreate /dev/loop2p1
pvcreate /dev/loop2p2
pvcreate /dev/loop2p3

vgcreate test-vg-1 /dev/loop1p2 /dev/loop1p3 /dev/loop2p1
vgcreate test-vg-2 /dev/loop2p2 /dev/loop2p3

lvcreate -l 50%FREE -n test-lv-1 test-vg-1
lvcreate -l 50%FREE -n test-lv-2 test-vg-1

lvcreate -L 4M -n test-lv-3 test-vg-2
lvcreate -L 4M -n test-lv-4 test-vg-2
```

## UEFI

In UEFI, **Device** and **Medium** refer to two different concepts:

- **Device**: The physical or virtual hardware that UEFI can detect and
  communicate with to access storage (e.g., DVD drive).
- **Medium**: The actual storage media connected to or inserted into a device,
  containing data that can be read or written (e.g., DVD disc).

**Key distinction**: The device provides access to storage, while the medium
stores the data.

## Nightly rustfmt

```sh
rustup toolchain install nightly
rustup component add rustfmt --toolchain nightly
```

(Or `rustup toolchain install nightly --component rustfmt`.)

```sh
cargo +nightly fmt
```

The project uses `nightly` for code formatting.

## References

- https://docs.rs/uefi/latest/uefi/
- https://docs.rs/uefi-raw/latest/uefi_raw/
- https://rust-osdev.github.io/uefi-rs/
- https://github.com/rust-lang/rust/issues/100499
- https://docs.rs/r-efi/latest/r_efi/

## TODO

- BitLocker ?
- `impl const`
- https://doc.rust-lang.org/alloc/alloc/fn.handle_alloc_error.html
- https://doc.rust-lang.org/unstable-book/language-features/lang-items.html
- https://doc.rust-lang.org/nightly/core/attribute.no_std.html
- `-Z build-std-features=compiler-builtins-mem` ?

  ```ini
  [unstable]
  build-std-features = ["compiler-builtins-mem"]
  build-std = ["core", "compiler_builtins"]

  [build]
  target = "x86_64-unknown-uefi"
  ```
