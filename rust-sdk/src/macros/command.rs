//! Command procedural macro

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, AttributeArgs, NestedMeta, Lit, Meta};

/// Command attribute macro
/// 
/// Usage:
/// ```rust
/// #[command("mycommand")]
/// async fn my_command(ctx: CommandContext) -> Result<()> {
///     ctx.reply("Hello!")?;
///     Ok(())
/// }
/// 
/// #[command("mycommand", aliases = ["mc", "cmd"], admin = true)]
/// async fn admin_command(ctx: CommandContext) -> Result<()> {
///     Ok(())
/// }
/// ```
pub fn command_macro(attr: TokenStream, item: TokenStream) -> TokenStream {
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
    let mut aliases = Vec::new();
    let mut admin = false;
    let mut description = None;
    let mut usage = None;
    
    for arg in args {
        match arg {
            NestedMeta::Lit(Lit::Str(s)) => {
                name = Some(s.value());
            }
            NestedMeta::Meta(Meta::NameValue(nv)) => {
                let key = nv.path.get_ident().map(|i| i.to_string()).unwrap_or_default();
                if let Lit::Str(s) = nv.lit {
                    match key.as_str() {
                        "aliases" => {
                            // Parse array-like string: ["a", "b"]
                            let val = s.value();
                            if val.starts_with('[') && val.ends_with(']') {
                                let inner = &val[1..val.len()-1];
                                for part in inner.split(',') {
                                    let trimmed = part.trim().trim_matches('"').trim_matches('\'');
                                    if !trimmed.is_empty() {
                                        aliases.push(trimmed.to_string());
                                    }
                                }
                            }
                        }
                        "admin" => {
                            if let Lit::Bool(b) = &nv.lit {
                                admin = b.value;
                            }
                        }
                        "description" => {
                            description = Some(s.value());
                        }
                        "usage" => {
                            usage = Some(s.value());
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    
    let command_name = name.unwrap_or_else(|| fn_name.to_string());
    
    // Generate registration code
    let registration = quote! {
        #[allow(non_upper_case_globals)]
        static #fn_name: ::fiverust_sdk::command::CommandRegistration = 
            ::fiverust_sdk::command::CommandRegistration::new(
                #command_name,
                #admin,
                #description,
                #usage,
                &[#(#aliases),*],
                |ctx| Box::pin(#fn_name(ctx)),
            );
    };
    
    // Generate the function with command context
    let expanded = quote! {
        #(#fn_attrs)*
        #fn_vis #fn_async fn #fn_name(#fn_inputs) #fn_output #fn_block
        
        #registration
    };
    
    TokenStream::from(expanded)
}