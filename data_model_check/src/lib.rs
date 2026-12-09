// schema_check_macro/src/lib.rs
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Attribute, Data, DeriveInput, Fields, LitStr};

#[proc_macro_derive(CheckSchema, attributes(table))]
pub fn derive_check_schema(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;

    // Get table name
    let table_name = input
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("table"))
        .expect("#[table(\"...\")] missing for #[derive(CheckSchema)]")
        .parse_args::<LitStr>()
        .expect("#[table(\"...\")] expects string input")
        .value();

    // Extract SQL columns
    let columns: Vec<String> = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => fields
                .named
                .iter()
                .filter_map(|f| {
                    if has_sqlx_skip(&f.attrs) {
                        return None;
                    }
                    let col_name = get_sqlx_rename(&f.attrs)
                        .unwrap_or_else(|| f.ident.as_ref().unwrap().to_string());
                    Some(col_name)
                })
                .collect(),
            _ => panic!("CheckSchema only support named fields"),
        },
        _ => panic!("CheckSchema only applies on structs"),
    };

    // Build SQL request
    let query = format!("SELECT {} FROM {} LIMIT 0", columns.join(", "), table_name);
    let test_fn_name = format_ident!(
        "__check_schema_{}_{}",
        table_name.replace('.', "_"),
        struct_name.to_string().to_lowercase()
    );

    // Generate unit test
    let expanded = quote! {
        #[cfg(test)]
        #[::sqlx::test(migrations = "./migrations")]
        async fn #test_fn_name(pool: ::sqlx::PgPool) -> ::sqlx::Result<()> {
            let _ = ::sqlx::query_as!(#struct_name, #query)
                .fetch_optional(&pool)
                .await?;
            Ok(())
        }
    };

    TokenStream::from(expanded)
}

fn has_sqlx_skip(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("sqlx")
            && attr
                .parse_args::<syn::Ident>()
                .map(|ident| ident == "skip")
                .unwrap_or(false)
    })
}

fn get_sqlx_rename(attrs: &[Attribute]) -> Option<String> {
    for attr in attrs {
        if attr.path().is_ident("sqlx") {
            let mut renamed = None;
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename") {
                    let value: LitStr = meta.value()?.parse()?;
                    renamed = Some(value.value());
                }
                Ok(())
            });
            if renamed.is_some() {
                return renamed;
            }
        }
    }
    None
}
