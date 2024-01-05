use wasm_bindgen::JsValue;

pub type Result<T> = std::result::Result<T, JsValue>;

pub trait Warn {
    fn warn(self) -> Self;
}

impl<T> Warn for Result<T> {
    fn warn(self) -> Self {
        match &self {
            Err(val) => gloo_console::warn!(format!("{:?}", val.clone())),
            Ok(_) => {},
        }
        self
    }
}