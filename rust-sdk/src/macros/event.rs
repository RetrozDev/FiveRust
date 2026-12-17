//! Event procedural macro

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, AttributeArgs, NestedMeta, Lit, Meta};

/// Event handler attribute macro
/// 
/// Usage:
/// ```rust
/// #[event("onPlayerSpawn")]
/// async fn on_player_spawn(player: Player) {
///     println!("Player {} spawned!", player.name());
/// }
/// 
/// #[event("onPlayerDeath", net = true)]
/// async fn on_player_death(player: Player, killer: Option<Player>) {
///     // Handle death
/// }
/// ```
pub fn event_macro(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as AttributeArgs);
    let input_fn = parse_macro_input!(item as ItemFn);
    
    let fn_name = &input_fn.sig.ident;
    let fn_vis = &input_fn.vis;
    let fn_async = &input_fn.sig.asyncness;
    let fn_inputs = &input_fn.sig.inputs;
    let fn_output = &input_fn.sig.output;
    let fn_block = &input_fn.block;
    let fn_attrs = &input_fn.attrs;
    
    // Parse attributes
    let mut name = None;
    let mut net = false;
    let mut priority = 0;
    
    for arg in args {
        match arg {
            NestedMeta::Lit(Lit::Str(s)) => {
                name = Some(s.value());
            }
            NestedMeta::Meta(Meta::NameValue(nv)) => {
                let key = nv.path.get_ident().map(|i| i.to_string()).unwrap_or_default();
                match key.as_str() {
                    "net" => {
                        if let Lit::Bool(b) = &nv.lit {
                            net = b.value;
                        }
                    }
                    "priority" => {
                        if let Lit::Int(i) = &nv.lit {
                            priority = i.base10_parse().unwrap_or(0);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    
    let event_name = name.unwrap_or_else(|| fn_name.to_string());
    
    let registration = quote! {
        #[allow(non_upper_case_globals)]
        static #fn_name: ::fiverust_sdk::event::EventRegistration = 
            ::fiverust_sdk::event::EventRegistration::new(
                #event_name,
                #net,
                #priority,
                |args| Box::pin(#fn_name(args)),
            );
    };
    
    let expanded = quote! {
        #(#fn_attrs)*
        #fn_vis #fn_async fn #fn_name(#fn_inputs) #fn_output #fn_block
        
        #registration
    };
    
    TokenStream::from(expanded)
}