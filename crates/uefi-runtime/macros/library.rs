use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

#[proc_macro_attribute]
pub fn efi_entry(arguments: TokenStream, input: TokenStream) -> TokenStream {
  if !arguments.is_empty() {
    panic!("Entry attribute accepts no arguments");
  }

  let invoke: TokenStream = "::uefi_runtime::efi_main!".parse().unwrap();
  let arguments = TokenTree::Group(Group::new(Delimiter::Brace, input));
  invoke.into_iter().chain(Some(arguments)).collect()
}
