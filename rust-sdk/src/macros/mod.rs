//! Procedural macros for FiveRust SDK

pub mod command;
pub mod event;
pub mod nui;

use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn command(attr: TokenStream, item: TokenStream) -> TokenStream {
    command::command_macro(attr, item)
}

#[proc_macro_attribute]
pub fn event(attr: TokenStream, item: TokenStream) -> TokenStream {
    event::event_macro(attr, item)
}

#[proc_macro_attribute]
pub fn nui(attr: TokenStream, item: TokenStream) -> TokenStream {
    nui::nui_macro(attr, item)
}