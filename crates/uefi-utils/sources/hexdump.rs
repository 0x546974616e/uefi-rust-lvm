#[cfg(all(not(test), feature = "runtime"))]
// TODO: This dependency might cause issues in the future.
// NOTE: It does.
use uefi_runtime::prelude::{print, println};

#[cfg(any(test, feature = "runtime"))]
pub fn hexdump(buffer: &[u8]) {
  const CHUNK: usize = 16;
  println!("[{} bytes]", buffer.len());
  for (index, chunk) in buffer.chunks(CHUNK).enumerate() {
    print!("{:08X}: ", index * CHUNK);

    for byte in chunk {
      print!("{byte:02X} ");
    }

    if chunk.len() < CHUNK && index > 0 {
      let missing = CHUNK.saturating_sub(chunk.len()) * 3;
      print!("{:>missing$}", "");
    }

    print!("| ");
    for byte in chunk {
      print!(
        "{}",
        // Est-ce qu'on affiche l'ASCII étendu (128..=255) ?
        if byte.is_ascii_graphic() { *byte as char } else { '.' },
      );
    }

    println!()
  }
}
