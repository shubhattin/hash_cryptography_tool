//! Small browser helpers. They compile on the server too (as no-ops), so
//! components can call them without `cfg`s.

/// Copy text to the clipboard; `false` when the browser refused.
pub async fn copy_to_clipboard(text: &str) -> bool {
  #[cfg(feature = "hydrate")]
  {
    let promise = leptos::prelude::window()
      .navigator()
      .clipboard()
      .write_text(text);
    wasm_bindgen_futures::JsFuture::from(promise).await.is_ok()
  }
  #[cfg(not(feature = "hydrate"))]
  {
    let _ = text;
    false
  }
}

/// Give the browser time to draw (e.g. a spinner) before blocking work starts.
pub async fn next_paint() {
  #[cfg(feature = "hydrate")]
  {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
      let _ = leptos::prelude::window()
        .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 40);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
  }
}

/// Monotonic clock in milliseconds.
pub fn now_ms() -> f64 {
  #[cfg(feature = "hydrate")]
  {
    leptos::prelude::window()
      .performance()
      .map_or(0.0, |p| p.now())
  }
  #[cfg(not(feature = "hydrate"))]
  {
    0.0
  }
}

#[cfg(feature = "hydrate")]
pub fn focus(el: &web_sys::Element) {
  use leptos::wasm_bindgen::JsCast;
  if let Some(el) = el.dyn_ref::<web_sys::HtmlElement>() {
    let _ = el.focus();
  }
}

pub fn focus_id(id: &str) {
  #[cfg(feature = "hydrate")]
  if let Some(el) = leptos::prelude::document().get_element_by_id(id) {
    focus(&el);
  }
  #[cfg(not(feature = "hydrate"))]
  let _ = id;
}

/// `84 ms` / `1.3 s`.
pub fn format_ms(ms: f64) -> String {
  if ms < 1.0 {
    "under 1 ms".to_owned()
  } else if ms < 1000.0 {
    format!("{ms:.0} ms")
  } else {
    format!("{:.1} s", ms / 1000.0)
  }
}

#[cfg(test)]
mod tests {
  use super::format_ms;

  #[test]
  fn durations() {
    assert_eq!(format_ms(0.4), "under 1 ms");
    assert_eq!(format_ms(83.6), "84 ms");
    assert_eq!(format_ms(1342.0), "1.3 s");
  }
}
