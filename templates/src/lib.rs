#[derive(askama::Template)]
#[cfg_attr(feature = "reload", derive(serde::Serialize, serde::Deserialize))]
#[template(ext = "html", source = "<p>Yes! {{ year }} {{ enterprise|upper }}</p>")]
pub struct Example {
    pub year: u16,
    pub enterprise: String,
}

#[cfg(feature = "reload")]
pub trait HotTemplate:
    askama::Template + serde::ser::Serialize + serde::de::DeserializeOwned
{
    fn id() -> &'static str;
}

/// Macro that takes a list of struct types implementing askama::Template
/// Turns that into two things: first an implementation of HotTemplate for each type to get a string name for
/// the template. And second a function that maps those string types back to render calls for each function.
macro_rules! register_templates {
    ( $( $template_type:ty ),* $(,)? ) => {
        $(
            #[cfg(feature = "reload")]
            impl HotTemplate for $template_type {
                fn id() -> &'static str {
                    stringify!($template_type)
                }
            }
        )*

        #[cfg(feature = "reload")]
        pub fn handle_hot_render_internal(name: &str, data: serde_json::Value) -> Result<String, askama::Error> {
            use askama::Template;

            match name {
                $(
                    stringify!($template_type) => {
                        let deserialized: $template_type = serde_json::from_value(data).unwrap();
                        deserialized.render()
                    }
                ),*
                ,
                _ => return Err(askama::Error::Custom(format!("Unknown template: {}", name).into())),
            }
        }
    };
}

register_templates!(Example);

#[cfg(feature = "reload")]
#[unsafe(no_mangle)]
pub fn handle_hot_render(name: &str, data: serde_json::Value) -> Result<String, askama::Error> {
    handle_hot_render_internal(name, data)
}
