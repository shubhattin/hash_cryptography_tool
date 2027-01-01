//! Read-only result box: monospace, wraps anywhere, one click selects it all.

use leptos::prelude::*;

use crate::components::copy_button::CopyButton;
use crate::components::ui::cn;

#[component]
pub fn OutputBox(
  #[prop(into)] value: Signal<String>,
  /// Shown while there is no result yet.
  #[prop(into)]
  placeholder: String,
  #[prop(into, optional)] class: String,
) -> impl IntoView {
  let class = cn(
    "block min-h-8 w-full overflow-y-auto rounded-md bg-muted/70 px-3 py-2 font-mono text-xs/relaxed whitespace-pre-wrap text-foreground wrap-anywhere select-all data-empty:select-none data-empty:before:font-sans data-empty:before:text-muted-foreground data-empty:before:content-[attr(data-placeholder)]",
    &class,
  );
  view! {
    <output
      class=class
      data-placeholder=placeholder
      data-empty=move || value.read().is_empty().then_some("")
    >
      {move || value.get()}
    </output>
  }
}

/// Label, copy button and [`OutputBox`].
#[component]
pub fn OutputField(
  #[prop(into)] label: String,
  #[prop(into)] value: Signal<String>,
  #[prop(into)] placeholder: String,
  #[prop(into, optional)] class: String,
  /// More buttons, left of Copy.
  #[prop(into, optional)]
  actions: ViewFn,
) -> impl IntoView {
  let copy_label = format!("Copy {}", label.to_lowercase());
  view! {
    <div class="flex min-w-0 flex-col gap-1.5">
      <div class="flex min-h-7 items-center justify-between gap-2">
        <span class="text-sm leading-none font-medium">{label}</span>
        <div class="flex items-center gap-1">
          {actions.run()} <CopyButton text=value label=copy_label />
        </div>
      </div>
      <OutputBox value placeholder class />
    </div>
  }
}
