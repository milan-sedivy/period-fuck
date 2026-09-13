use proc_macro::TokenStream;
use proc_macro2::TokenTree;
use quote::{format_ident, quote};
use syn::{
    ItemFn, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

mod periodgen;

struct Period {
    instructions: Vec<Instruction>,
}

#[repr(usize)]
#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    MoveRight,              // .. ..=..
    MoveLeft,               // .. .. ..=..
    Increment,              // .. .. .. ..=..
    Decrement,              // .. .. .. .. ..=..
    Output,                 // {() .. };
    Input,                  // {.. ()};
    Loop(Vec<Instruction>), // { Instruction Instruction (...) };
    Noop,
}

impl Parse for Period {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut count: usize = 0;
        let mut maybe_io: bool = false;
        let mut instructions: Vec<Instruction> = Vec::new();

        while !input.is_empty() {
            if input.peek(syn::token::Brace) {
                let loop_content;
                syn::braced!(loop_content in input);
                if loop_content.peek(syn::token::Paren) {
                    instructions.push(parse_input_output(&loop_content)?);
                } else {
                    instructions.push(parse_loop(&loop_content)?);
                }
                continue;
            }
            if input.peek(syn::token::Paren) {
                let content;
                syn::parenthesized!(content in input);
                if !content.is_empty() {
                    return Err(content.error("Bad syntax, buy chocolate"));
                }
                maybe_io = true;
            }
            if input.peek(Token![..]) {
                input.parse::<Token![..]>()?;
                if input.peek(Token![=]) {
                    input.parse::<Token![=]>()?;
                    input.parse::<Token![..]>()?;
                    instructions.push(Instruction::from(count));
                    count = 0;
                    continue;
                }
                if maybe_io && input.is_empty() {
                    instructions.push(Instruction::Output);
                    maybe_io = false;
                    continue;
                }
                count += 1;
                continue;
            }
            if count == 1 && maybe_io && input.is_empty() {
                instructions.push(Instruction::Input);
                maybe_io = false;
                count = 0;
                continue;
            }
            if count == 0 && input.peek(Token![;]) {
                input.parse::<Token![;]>()?;
                if input.is_empty() {
                    break;
                } else {
                    continue;
                }
            }
            let _token: TokenTree = input.parse()?;
        }
        Ok(Self { instructions })
    }
}
impl From<usize> for Instruction {
    fn from(value: usize) -> Instruction {
        match value {
            1 => Instruction::MoveRight,
            2 => Instruction::MoveLeft,
            3 => Instruction::Increment,
            4 => Instruction::Decrement,
            5 => Instruction::Output,
            6 => Instruction::Input,
            _ => Instruction::Noop,
        }
    }
}

fn parse_loop(content: ParseStream) -> syn::Result<Instruction> {
    let inner: Period = content.parse()?;
    Ok(Instruction::Loop(inner.instructions))
}

fn parse_input_output(content: ParseStream) -> syn::Result<Instruction> {
    let inner: Period = content.parse()?;
    match inner.instructions.len() {
        1 => Ok(inner.instructions[0].clone()),
        _ => Err(content.error("Bad syntax, buy chocolate")),
    }
}

fn bail(e: syn::Error) -> proc_macro::TokenStream {
    let err = e.to_compile_error();
    let main_ident = syn::Ident::new("main", proc_macro2::Span::call_site());
    quote! { #err fn #main_ident() {} }.into()
}

#[proc_macro_attribute]
pub fn init_flow(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let function = parse_macro_input!(input as ItemFn);

    let stmts = &function.block.stmts;
    let body = quote! { #(#stmts)* };

    let period: Period = syn::parse2(body).expect("Failed to examine the period flow");

    let name = &function.sig.ident;

    match name.to_string().as_str() {
        "periods" => {
            return bail(syn::Error::new(
                name.span(),
                "periodFuck doesn't support parallel periods",
            ));
        }
        "period" => (),
        _ => {
            return bail(syn::Error::new(
                name.span(),
                "periodFuck can only initialize a flow within a period",
            ));
        }
    };

    let link_name = format!("bf_{name}");
    let mach_symbol = format!("_{link_name}");
    let extern_ident = format_ident!("{}", link_name);

    let x86_text = periodgen::x86_64(&period.instructions, &mach_symbol);
    let arm_text = periodgen::arm64(&period.instructions, &mach_symbol);

    quote! {
        #[cfg(target_arch = "x86_64")]
        ::core::arch::global_asm!(#x86_text);

        #[cfg(target_arch = "aarch64")]
        ::core::arch::global_asm!(#arm_text);

        unsafe extern "C" {
            fn #extern_ident(tape: *mut u8);
        }

        fn #name() -> impl std::fmt::Debug {
            let mut period = [0u8; 30_000];
            unsafe { #extern_ident(period.as_mut_ptr()) }
            period
        }

        fn main() {
            #name();
        }
    }
    .into()
}
