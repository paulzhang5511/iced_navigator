//! iced_navigator_macros — 过程宏 crate
//!
//! 提供 `#[derive(Route)]` 和 `#[derive(Page)]` 过程宏。

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

/// 为枚举自动实现 Route trait。
///
/// 用法:
/// ```ignore
/// use iced_navigator::Route;
///
/// #[derive(Route, Clone, Debug, PartialEq, Eq, Hash)]
/// enum AppRoute {
///     Home,
///     User,
/// }
/// ```
///
/// 注意: 枚举必须同时派生 `Clone + Debug + PartialEq + Eq + Hash`，
/// 因为 Route trait 要求这些 trait bound。
#[proc_macro_derive(Route)]
pub fn derive_route(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    // 验证输入是枚举
    let _enum_data = match &input.data {
        syn::Data::Enum(data) => data,
        _ => {
            return syn::Error::new(name.span(), "#[derive(Route)] 只能用于枚举类型")
                .to_compile_error()
                .into();
        }
    };

    let expanded = quote! {
        impl ::iced_navigator::Route for #name {}
    };

    TokenStream::from(expanded)
}

/// 为结构体自动实现 Page trait。
///
/// 用法:
/// ```ignore
/// use iced_navigator::Page;
///
/// #[derive(Page)]
/// #[page(message = HomeMessage)]
/// struct HomePage;
/// ```
///
/// 注意: 必须通过 `#[page(message = ...)]` 属性指定 Message 类型。
#[allow(clippy::collapsible_if, clippy::single_match)]
#[proc_macro_derive(Page, attributes(page))]
pub fn derive_page(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    // 验证输入是结构体
    let _struct_data = match &input.data {
        syn::Data::Struct(data) => data,
        _ => {
            return syn::Error::new(name.span(), "#[derive(Page)] 只能用于结构体类型")
                .to_compile_error()
                .into();
        }
    };

    // 从 #[page(message = ...)] 属性中提取 Message 类型
    let mut message_type = None;

    for attr in &input.attrs {
        if attr.path().is_ident("page") {
            if let Err(e) = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("message") {
                    let value = meta.value()?;
                    let s: syn::LitStr = value.parse()?;
                    let ty: syn::Type = s.parse()?;
                    message_type = Some(ty);
                    Ok(())
                } else {
                    Err(meta.error("不支持的属性，仅支持 `message`"))
                }
            }) {
                return e.to_compile_error().into();
            }
        }
    }

    let msg_type = match message_type {
        Some(ty) => ty,
        None => {
            return syn::Error::new(
                name.span(),
                "#[derive(Page)] 需要指定 `#[page(message = YourMessageType)]` 属性",
            )
            .to_compile_error()
            .into();
        }
    };

    let expanded = quote! {
        impl ::iced_navigator::Page for #name {
            type Message = #msg_type;

            fn update(
                &mut self,
                message: Self::Message,
            ) -> ::iced::Task<Self::Message> {
                ::iced::Task::none()
            }

            fn view(&self) -> ::iced::Element<'_, Self::Message> {
                ::iced::widget::text("").into()
            }
        }
    };

    TokenStream::from(expanded)
}
