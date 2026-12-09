use serde::Deserialize;
use std::cell::Cell;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};

#[derive(Deserialize)]
struct Square {
    input: i64,
    result: i64,
}

thread_local! {
    static TOGGLE: Cell<bool> = const { Cell::new(true) };
}

fn document() -> web_sys::Document {
    web_sys::window()
        .expect("no window")
        .document()
        .expect("no document")
}

async fn fetch_square(n: i64) -> Result<Square, JsValue> {
    let window = web_sys::window().expect("no window");
    let resp: web_sys::Response =
        JsFuture::from(window.fetch_with_str(&format!("/api/square/{n}")))
            .await?
            .dyn_into()?;
    if !resp.ok() {
        return Err(format!("API error: HTTP {}", resp.status()).into());
    }
    let text = JsFuture::from(resp.text()?)
        .await?
        .as_string()
        .unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Alternates between asking the Rust server and showing text made here in wasm.
async fn change(n: i64) -> Result<(), JsValue> {
    let toggle = TOGGLE.with(|t| t.replace(!t.get()));
    let text = if toggle {
        let sq = fetch_square(n).await?;
        format!("square ({}) = {} (from Rust server)", sq.input, sq.result)
    } else {
        "some other text (from Rust wasm)".to_string()
    };
    document()
        .get_element_by_id("theOne")
        .ok_or("#theOne missing")?
        .set_inner_html(&text);
    web_sys::console::log_1(&format!("toggle: {toggle}").into());
    Ok(())
}

fn main() {
    web_sys::console::log_1(&"hello from wasm".into());
    let on_click = Closure::<dyn Fn()>::new(|| {
        spawn_local(async {
            if let Err(e) = change(15).await {
                web_sys::console::error_1(&e);
            }
        });
    });
    document()
        .get_element_by_id("btn")
        .expect("#btn missing")
        .add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())
        .expect("addEventListener failed");
    on_click.forget(); // keep the handler alive for the page's lifetime
}
