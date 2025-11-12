#[cfg(feature = "reload")]
#[hot_lib_reloader::hot_module(dylib = "templates")]
mod hot_templates {
    // Reads public no_mangle functions from lib.rs and  generates hot-reloadable
    // wrapper functions with the same signature inside this module.
    hot_functions_from_file!("templates/src/lib.rs");

    // Because we generate functions with the exact same signatures,
    // we need to import types used
    pub use templates::Example;

    pub use templates::HotTemplate;
}

use askama::Template;
#[cfg(feature = "reload")]
pub use hot_templates::*;

#[cfg(not(feature = "reload"))]
pub use templates::*;

#[cfg(feature = "reload")]

fn do_render<T: HotTemplate>(template: &T) -> Result<String, askama::Error> {
    let value = serde_json::to_value(&template).unwrap();
    handle_hot_render(T::id(), value)
}

#[cfg(not(feature = "reload"))]
fn do_render<T: Template>(template: &T) -> Result<String, askama::Error> {
    template.render()
}

#[tokio::main]
async fn main() {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        let _ = dbg!(do_render(&Example {
            year: 2024,
            enterprise: "Hot Askama".to_string(),
        }));
    }
}
