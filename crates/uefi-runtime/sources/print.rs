use {
  crate::{globals::SYSTEM_TABLE, output::BufferedOutput},
  ::core::sync::atomic::Ordering,
  uefi_bindings::protocols::text_output::EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL,
};

#[macro_export]
macro_rules! print {
  ($($ARGUMENT:tt)*) => {{
    $crate::print::_print(core::format_args!($($ARGUMENT)*), false);
  }};
}

#[macro_export]
macro_rules! eprint {
  ($($ARGUMENT:tt)*) => {{
    $crate::print::_eprint(core::format_args!($($ARGUMENT)*), false);
  }};
}

#[macro_export]
macro_rules! println {
  () => {{ $crate::print!("\n"); }};
  ($($ARGUMENT:tt)*) => {{
    $crate::print::_print(core::format_args!($($ARGUMENT)*), true);
  }};
}

#[macro_export]
macro_rules! eprintln {
  () => {{ $crate::eprint!("\n"); }};
  ($($ARGUMENT:tt)*) => {{
    $crate::print::_eprint(core::format_args!($($ARGUMENT)*), true);
  }};
}

pub fn _print(arguments: ::core::fmt::Arguments<'_>, newline: bool) {
  print(|table| table.ConOut, arguments, newline);
}

pub fn _eprint(arguments: ::core::fmt::Arguments<'_>, newline: bool) {
  print(|table| table.StdErr, arguments, newline);
}

fn print(
  output_protocol: impl FnOnce(
    &uefi_bindings::tables::system::EFI_SYSTEM_TABLE,
  ) -> *const EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL,
  arguments: core::fmt::Arguments<'_>,
  // NOTE: core::format_args_nl!() is unstable.
  newline: bool,
) {
  use ::core::fmt::Write;
  let pointer = SYSTEM_TABLE.load(Ordering::Acquire);
  if let Some(system_table) = unsafe { pointer.as_ref() } {
    if let Some(console) = unsafe { output_protocol(system_table).as_ref() } {
      let mut output = BufferedOutput::new(console);
      let _result = output
        .write_fmt(arguments)
        .and_then(|_| if newline { output.write_char('\n') } else { Ok(()) })
        .and_then(|_| output.flush());
    }
  }
}
