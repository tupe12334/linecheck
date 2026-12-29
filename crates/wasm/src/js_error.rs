use linecheck::ConfigError;
use wasm_bindgen::JsValue;

/// A JS `Error` whose `message` is the full text, with `code`, `problem` and `fix` fields.
pub fn js_error(e: &ConfigError) -> JsValue {
    let err = js_sys::Error::new(&e.to_string());
    let m = e.message();
    for (key, value) in [
        ("code", JsValue::from(m.code)),
        ("problem", m.problem.map_or(JsValue::NULL, JsValue::from)),
        ("fix", JsValue::from(m.fix)),
    ] {
        // Setting a field on a fresh Error object cannot fail.
        let _ = js_sys::Reflect::set(&err, &key.into(), &value);
    }
    err.into()
}
