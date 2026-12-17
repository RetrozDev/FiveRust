//! NUI Callback procedural macro

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, AttributeArgs, NestedMeta, Lit, Meta};

/// NUI callback attribute macro
/// 
/// Usage:
/// ```rust
/// #[nui("myCallback")]
/// async fn my_callback(ctx: NuiContext, data: MyData) -> Result<MyResponse> {
///     Ok(MyResponse { success: true })
/// }
/// 
/// #[nui("myCallback", ui = "my_ui")]
/// async fn my_ui_callback(ctx: NuiContext, data: MyData) -> Result<MyResponse> {
///     Ok(MyResponse { success: true })
/// }
/// ```
pub fn nui_macro(attr: TokenStream, item: TokenStream) -> TokenStream {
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
    let mut ui = None;
    
    for arg in args {
        match arg {
            NestedMeta::Lit(Lit::Str(s)) => {
                name = Some(s.value());
            }
            NestedMeta::Meta(Meta::NameValue(nv)) => {
                let key = nv.path.get_ident().map(|i| i.to_string()).unwrap_or_default();
                if let Lit::Str(s) = nv.lit {
                    match key.as_str() {
                        "ui" => {
                            ui = Some(s.value());
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    
    let callback_name = name.unwrap_or_else(|| fn_name.to_string());
    
    let registration = quote! {
        #[allow(non_upper_case_globals)]
        static #fn_name: ::fiverust_sdk::nui::NuiRegistration = 
            ::fiverust_sdk::nui::NuiRegistration::new(
                #callback_name,
                #ui,
                |ctx, data| Box::pin(#fn_name(ctx, data)),
            );
    };
    
    let expanded = quote! {
        #(#fn_attrs)*
        #fn_vis #fn_async fn #fn_name(#fn_inputs) #fn_output #fn_block
        
        #registration
    };
    
    TokenStream::from(expanded)
}