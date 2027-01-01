//! Native select (rust-ui / shadcn `native-select`): the browser's own list
//! behind an input-like trigger, so keyboards and phones get what they expect.

use leptos::prelude::*;

use super::cn;
use super::icon::{Icon, LuChevronDown};
use super::input::INPUT_CLASS;

#[component]
pub fn NativeSelect(
  value: RwSignal<u32>,
  /// `(value, text)` pairs.
  options: Vec<(u32, String)>,
  #[prop(into)] id: String,
) -> impl IntoView {
  view! {
    <div class="relative">
      <select
        id=id
        data-slot="native-select"
        class=cn(INPUT_CLASS, "cursor-pointer appearance-none pr-8 *:bg-popover *:text-popover-foreground")
        on:change=move |ev| {
          if let Ok(n) = event_target_value(&ev).parse() {
            value.set(n);
          }
        }
      >
        {options
          .into_iter()
          .map(|(v, text)| {
            view! {
              <option value=v.to_string() selected=move || value.get() == v>
                {text}
              </option>
            }
          })
          .collect_view()}
      </select>
      <Icon
        icon=LuChevronDown
        class="pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-muted-foreground"
      />
    </div>
  }
}
