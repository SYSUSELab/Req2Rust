extern crate proc_macro;
use proc_macro::TokenStream;

#[proc_macro_derive(EnumSerde)]
pub fn enum_serde_derive(item: TokenStream) -> TokenStream {
    let input = item.to_string();
    let repr_type = extract_repr_type(&input).expect("EnumSerde derive: failed to locate #[repr(...)] attribute");
    let enum_name = extract_enum_name(&input).expect("EnumSerde derive: failed to parse enum name");
    let size_lit = type_to_size(&repr_type);

    let expanded = format!(
        "unsafe impl ::bitsery::traits::EnumFundamental for {0} {{
            type Underlying = {1};
            fn to_underlying(self) -> {1} {{
                unsafe {{ ::std::mem::transmute_copy(&self) }}
            }}
            fn from_underlying(u: {1}) -> Self {{
                unsafe {{ ::std::mem::transmute_copy(&u) }}
            }}
        }}
        impl ::bitsery::traits::HasSize<{2}> for {0} {{}}
        ",
        enum_name, repr_type, size_lit
    );

    expanded.parse().unwrap_or_else(|e| {
        panic!("EnumSerde derive: internal error generating impl: {}", e);
    })
}

fn extract_repr_type(input: &str) -> Option<String> {
    let start = input.find("#[repr(")? + "#[repr(".len();
    let end = input[start..].find(')')? + start;
    let inner = &input[start..end];
    // take the first alphanumeric/underscore word
    let word = inner.split(|c: char| !c.is_alphanumeric() && c != '_')
                     .find(|s| !s.is_empty())?;
    Some(word.to_string())
}

fn extract_enum_name(input: &str) -> Option<String> {
    let start = input.find("enum ")? + "enum ".len();
    let segment = &input[start..];
    let name = segment.split(|c: char| !c.is_alphanumeric() && c != '_')
                       .find(|s| !s.is_empty())?;
    Some(name.to_string())
}

fn type_to_size(ty: &str) -> usize {
    match ty {
        "u8" | "i8" => 1,
        "u16" | "i16" => 2,
        "u32" | "i32" | "f32" => 4,
        "u64" | "i64" | "f64" => 8,
        other => panic!("EnumSerde: unsupported underlying type '{}'", other),
    }
}
