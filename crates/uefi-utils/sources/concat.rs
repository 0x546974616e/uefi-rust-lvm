// NOTE (2026-11-21): `concat_bytes!` is still nightly.
pub const fn concat_bytes<const N: usize>(a: &[u8], b: &[u8]) -> [u8; N] {
  let mut output = [0u8; N];

  let mut i = 0usize;
  while i < a.len() {
    output[i] = a[i];
    i += 1;
  }

  let mut j = 0usize;
  while j < b.len() {
    output[i + j] = b[j];
    j += 1;
  }

  output
}
