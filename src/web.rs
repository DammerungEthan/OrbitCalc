//! What differs in the browser: the canvas to draw on, the orbit carried in the
//! address and the browser's language.

use eframe::wasm_bindgen::{JsCast, JsValue};
use orbitcalc::models::{OrbitInput, read_code};

use crate::app::OrbitApp;

/// Identifiers shared with `web/index.html`.
const CANVAS: &str = "orbitcalc";
const LOADING: &str = "loading";

pub fn start() {
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let canvas = document
            .get_element_by_id(CANVAS)
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok());
        let Some(canvas) = canvas else {
            return;
        };
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(OrbitApp::new(cc)))),
            )
            .await;
        if let Some(loading) = document.get_element_by_id(LOADING) {
            match result {
                Ok(()) => loading.remove(),
                Err(_) => loading.set_text_content(Some(
                    "OrbitCalc could not start: it needs WebGL. / No se pudo iniciar: \
                     necesita WebGL.",
                )),
            }
        }
    });
}

/// The orbit written after `#` in the address, if it is a valid code.
pub fn address_orbit() -> Option<OrbitInput> {
    let hash = web_sys::window()?.location().hash().ok()?;
    read_code(hash.strip_prefix('#')?).ok()
}

/// Puts the orbit code in the address without adding to the history.
pub fn set_address(code: &str) {
    let Some(history) = web_sys::window().and_then(|w| w.history().ok()) else {
        return;
    };
    // Failing only leaves the old address, which is harmless.
    let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("#{code}")));
}

pub fn language() -> Option<String> {
    web_sys::window()?.navigator().language()
}
