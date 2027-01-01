//! System / Light / Dark theme, stored in `localStorage`. [`THEME_SCRIPT`]
//! applies it in `<head>` before first paint.

use leptos::prelude::*;

const STORAGE_KEY: &str = "hash-tool-theme";

/// Inline `<head>` script: sets the `dark` class before the page paints.
pub const THEME_SCRIPT: &str = r#"(function(){try{var m=localStorage.getItem('hash-tool-theme')||'system';var d=m==='dark'||(m!=='light'&&matchMedia('(prefers-color-scheme: dark)').matches);var e=document.documentElement;e.classList.toggle('dark',d);e.style.colorScheme=d?'dark':'light'}catch(_){}})()"#;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
  #[default]
  System,
  Light,
  Dark,
}

impl ThemeMode {
  fn as_str(self) -> &'static str {
    match self {
      Self::System => "system",
      Self::Light => "light",
      Self::Dark => "dark",
    }
  }

  #[cfg(feature = "hydrate")]
  fn parse(s: &str) -> Self {
    match s {
      "light" => Self::Light,
      "dark" => Self::Dark,
      _ => Self::System,
    }
  }
}

/// The current theme choice (System until hydrated; the server can't know).
#[derive(Clone, Copy)]
pub struct Theme(pub RwSignal<ThemeMode>);

impl Theme {
  pub fn set(&self, mode: ThemeMode) {
    self.0.set(mode);
    #[cfg(feature = "hydrate")]
    {
      if let Ok(Some(storage)) = window().local_storage() {
        let _ = storage.set_item(STORAGE_KEY, mode.as_str());
      }
      apply(mode);
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (STORAGE_KEY, mode.as_str());
  }
}

#[cfg(feature = "hydrate")]
fn system_prefers_dark() -> bool {
  window()
    .match_media("(prefers-color-scheme: dark)")
    .ok()
    .flatten()
    .is_some_and(|m| m.matches())
}

#[cfg(feature = "hydrate")]
fn apply(mode: ThemeMode) {
  let dark = match mode {
    ThemeMode::Dark => true,
    ThemeMode::Light => false,
    ThemeMode::System => system_prefers_dark(),
  };
  if let Some(root) = document().document_element() {
    let _ = root.class_list().toggle_with_force("dark", dark);
    let _ = root.set_attribute(
      "style",
      if dark {
        "color-scheme: dark"
      } else {
        "color-scheme: light"
      },
    );
  }
}

pub fn provide_theme() {
  let mode = RwSignal::new(ThemeMode::System);
  provide_context(Theme(mode));
  #[cfg(feature = "hydrate")]
  {
    // Read the stored choice after hydration, so SSR and the first client
    // render agree.
    Effect::new(move |_| {
      let stored = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten());
      mode.set(stored.as_deref().map(ThemeMode::parse).unwrap_or_default());
    });
    // Follow OS changes while on System.
    if let Ok(Some(query)) = window().match_media("(prefers-color-scheme: dark)") {
      use leptos::wasm_bindgen::JsCast;
      use leptos::wasm_bindgen::closure::Closure;
      let on_change = Closure::<dyn Fn()>::new(move || {
        if mode.get_untracked() == ThemeMode::System {
          apply(ThemeMode::System);
        }
      });
      let _ = query.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
      on_change.forget();
    }
  }
}

pub fn use_theme() -> Theme {
  expect_context::<Theme>()
}
