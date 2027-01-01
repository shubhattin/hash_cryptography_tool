//! `clx!` from rust-ui's `leptos_ui` crate (MIT, © Max Wells,
//! https://github.com/rust-ui/leptos-ui), vendored because that crate turns
//! on Leptos' `nightly` feature.
//!
//! `clx! {CardTitle, div, "text-base font-medium"}` defines a component that
//! renders `<div class="…">children</div>`, merging an optional `class` prop
//! over the base classes with `tw_merge`.

macro_rules! clx {
  ($name:ident, $element:ident, $base_class:expr) => {
    #[leptos::component]
    pub fn $name(
      #[prop(into, optional)] class: String,
      children: leptos::prelude::Children,
    ) -> impl leptos::IntoView {
      use leptos::prelude::*;
      let merged = $crate::components::ui::cn($base_class, &class);
      view! {
        <$element class=merged data-slot=stringify!($name)>
          {children()}
        </$element>
      }
    }
  };
}
