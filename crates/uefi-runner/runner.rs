use std::{
  env,
  ffi::{OsStr, OsString},
  fs, io,
  path::{Path, PathBuf},
  process::{Command, ExitCode, ExitStatus, Stdio},
};

fn is_uefi_extension(string: &OsStr) -> bool {
  string.eq_ignore_ascii_case("efi")
}

fn is_stdio(string: OsString) -> bool {
  string.eq_ignore_ascii_case("stdio")
}

struct Arguments {
  efi_binary: PathBuf,
  use_serial_stdio: bool,
}

impl Arguments {
  fn parse() -> io::Result<Self> {
    let mut arguments = env::args_os().skip(1);
    let Some(efi_binary) = arguments.next().map(PathBuf::from) else {
      return Err(io::Error::other("Missing EFI binary argument"));
    };

    if !efi_binary.extension().is_some_and(is_uefi_extension) {
      return Err(io::Error::other(format!(
        "Expected an EFI binary, got: {}",
        efi_binary.display(),
      )));
    }

    // Check if the serial port should be redirected to the host terminal.
    let use_serial_stdio = arguments.next().is_some_and(is_stdio);

    if arguments.next().is_some() {
      // NOTE: Pour l'instant on s'attend qu'à ça.
      return Err(io::Error::other("Unexpected extra arguments"));
    }

    Ok(Arguments {
      efi_binary,
      use_serial_stdio,
    })
  }
}

fn prepare_esp_directory(efi_binary: &Path) -> io::Result<PathBuf> {
  let esp_directory = Path::new(env!("OUT_DIR")).join("ESP");
  let boot_directory = esp_directory.join("EFI/BOOT");
  let bootx64 = boot_directory.join("BOOTx64.EFI");

  fs::create_dir_all(boot_directory)?;
  if let Err(error) = fs::copy(efi_binary, &bootx64) {
    return Err(io::Error::new(
      error.kind(),
      format!(
        "Failed to copy {} to {}: {error}",
        efi_binary.display(),
        bootx64.display(),
      ),
    ));
  }

  Ok(esp_directory)
}

fn find_disk_images() -> io::Result<Vec<PathBuf>> {
  let mut images = Vec::new();

  if let Some(path) = option_env!("IMAGE") {
    for image in fs::read_dir(path)? {
      images.push(image?.path());
    }
  }

  Ok(images)
}

fn run_qemu(esp_directory: &Path, stdio: bool) -> io::Result<ExitStatus> {
  // TODO: Escape comma with `,,` in QEMU path.
  // TODO(?): QEMU `-blockdev` ? `-device` ?

  let mut arguments: Vec<String> = vec![
    // Set the name of the guest.
    "-name".into(),
    "UEFI".into(),
    // The recommended way to use OVMF is with a pflash parameter.
    // (The following is not recommended `-bios /usr/share/ovmf/OVMF.fd`.)
    // TODO(?): OVMF image can be splitted into CODE and VARS section.
    "-drive".into(),
    format!(
      "if=pflash,format=raw,unit=0,file={},readonly=on",
      Path::new(env!("OVMF")).display()
    ),
    // QEMU can emulate a virtual drive with a FAT filesystem.
    // https://en.wikibooks.org/wiki/QEMU/Devices/Storage#Virtual_FAT_filesystem_(VVFAT)
    "-drive".into(),
    format!(
      "file=fat:rw:{},media=disk,format=raw",
      esp_directory.display()
    ),
    // Prevent recent versions of QEMU from attempting a PXE (network)
    // boot when no boot disk is found.
    "-net".into(),
    "none".into(),
    // Don't create default devices. Normally, QEMU sets the default devices
    // like serial port, parallel port, virtual console, monitor device, VGA
    // adapter, floppy  and  CD-ROM  drive and others.
    "-nodefaults".into(),
  ];

  for image in find_disk_images()? {
    arguments.extend([
      "-drive".into(),
      format!(
        // "file={},format=raw,media=disk",
        "file={},format=raw,if=virtio",
        image.display(),
      ),
    ])
  }

  if stdio {
    arguments.extend([
      "-display".into(),
      "none".into(),
      // Connects the VM's serial port to the host terminal, allowing input
      // and output between them.
      "-serial".into(),
      "stdio".into(),
    ])
  } else {
    arguments.extend([
      // Add a standard VGA card to emulate.
      "-vga".into(),
      "std".into(),
      // Ensure that the mouse cursor is visible when interacting with the
      // virtual machine.
      "-display".into(),
      "default,show-cursor=on".into(),
    ]);
  }

  Command::new(env!("QEMU"))
    .stdout(Stdio::inherit())
    .stderr(Stdio::inherit())
    .args(arguments)
    .status()
}

fn run() -> io::Result<ExitStatus> {
  let arguments = Arguments::parse()?;
  let esp_directory = prepare_esp_directory(&arguments.efi_binary)?;
  run_qemu(&esp_directory, arguments.use_serial_stdio)
}

fn main() -> ExitCode {
  match run() {
    Ok(status) if status.success() => ExitCode::SUCCESS,
    Ok(status) => {
      eprintln!("QEMU exited with: {status}");
      ExitCode::FAILURE
    }
    Err(error) => {
      eprintln!("Error: {error}");
      ExitCode::FAILURE
    }
  }
}
