//! Slider: a native range input styled like shadcn's (`slider` utility in
//! style/tailwind.css).

use leptos::prelude::*;

#[component]
pub fn Slider(value: RwSignal<u32>, min: u32, max: u32, #[prop(into)] id: String) -> impl IntoView {
  let fill = move || {
    let percent = (value.get().saturating_sub(min)) * 100 / (max - min).max(1);
    format!("{percent}%")
  };
  view! {
    <input
      type="range"
      data-slot="slider"
      id=id
      min=min
      max=max
      class="slider"
      style:--fill=fill
      prop:value=move || value.get().to_string()
      on:input=move |ev| {
        if let Ok(n) = event_target_value(&ev).parse() {
          value.set(n);
        }
      }
    />
  }
}
