#![allow(clippy::collapsible_if)]
use {
  crate::{globals::get_system_table, output::BufferedOutput},
  uefi_bindings::EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL,
};

#[macro_export]
macro_rules! print {
  ($($ARGUMENT:tt)*) => {{
    $crate::print::_print(core::format_args!($($ARGUMENT)*));
  }};
}

#[macro_export]
macro_rules! println {
  () => {{
    $crate::print!("\n");
  }};

  ($($ARGUMENT:tt)*) => {{
    $crate::print::_println(core::format_args!($($ARGUMENT)*));
  }};
}

#[macro_export]
macro_rules! eprint {
  ($($ARGUMENT:tt)*) => {{
    $crate::print::_eprint(core::format_args!($($ARGUMENT)*));
  }};
}

#[macro_export]
macro_rules! eprintln {
  () => {{
    $crate::eprint!("\n");
  }};

  ($($ARGUMENT:tt)*) => {{
    $crate::print::_eprintln(core::format_args!($($ARGUMENT)*));
  }};
}

pub fn _print(arguments: core::fmt::Arguments<'_>) {
  print(|table| table.ConOut, arguments, false);
}

pub fn _println(arguments: core::fmt::Arguments<'_>) {
  print(|table| table.ConOut, arguments, true);
}

pub fn _eprint(arguments: core::fmt::Arguments<'_>) {
  print(|table| table.StdErr, arguments, false);
}

pub fn _eprintln(arguments: core::fmt::Arguments<'_>) {
  print(|table| table.StdErr, arguments, true);
}

fn print(
  output_protocol: impl FnOnce(
    &uefi_bindings::EFI_SYSTEM_TABLE,
  ) -> *const EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL,
  arguments: core::fmt::Arguments<'_>,
  // NOTE: core::format_args_nl!() is unstable.
  newline: bool,
) {
  use core::fmt::Write;
  let system_table = unsafe { get_system_table() };
  if let Some(console) = unsafe { output_protocol(system_table).as_ref() } {
    let mut output = BufferedOutput::new(console);
    let _result = output
      .write_fmt(arguments)
      .and_then(|_| if newline { output.write_char('\n') } else { Ok(()) })
      .and_then(|_| output.flush());
  }
}
