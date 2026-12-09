use serde::Deserialize;
use std::cell::Cell;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[derive(Deserialize)]
struct Square {
    input: i64,
    result: i64,
}

thread_local! {
    static TOGGLE: Cell<bool> = const { Cell::new(true) };
}

fn heading() -> web_sys::Element {
    web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("theOne")
        .expect("#theOne missing")
}

async fn fetch_square(n: i64) -> Result<Square, JsValue> {
    let window = web_sys::window().unwrap();
    let resp: web_sys::Response =
        JsFuture::from(window.fetch_with_str(&format!("/api/square/{n}")))
            .await?
            .dyn_into()?;
    let text = JsFuture::from(resp.text()?)
        .await?
        .as_string()
        .unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Called from the button: alternates between asking the Rust server and showing other text.
#[wasm_bindgen]
pub async fn change(n: i64) -> Result<(), JsValue> {
    let toggle = TOGGLE.with(|t| t.replace(!t.get()));
    let text = if toggle {
        let sq = fetch_square(n).await?;
        format!("square ({}) = {} (from Rust server)", sq.input, sq.result)
    } else {
        "some other text (from Rust wasm)".to_string()
    };
    heading().set_inner_html(&text);
    web_sys::console::log_1(&format!("toggle: {toggle}").into());
    Ok(())
}

#[wasm_bindgen(start)]
pub fn start() {
    web_sys::console::log_1(&"hello from wasm".into());
}
