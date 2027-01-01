//! Form field (rust-ui `field`, shadcn classes): label row, control, hint.

use leptos::prelude::*;

use super::cn;
use super::label::Label;

#[component]
pub fn Field(
  #[prop(into)] label: String,
  /// Id of the labelled control.
  #[prop(into)]
  html_for: String,
  #[prop(into, optional)] hint: Option<String>,
  #[prop(into, optional)] class: String,
  /// Shown at the end of the label row (a button, the current value).
  #[prop(into, optional)]
  action: ViewFn,
  children: Children,
) -> impl IntoView {
  view! {
    <div data-slot="field" class=cn("flex min-w-0 flex-col gap-1.5", &class)>
      <div class="flex min-h-6 items-center justify-between gap-2">
        <Label html_for>{label}</Label>
        {action.run()}
      </div>
      {children()}
      {hint.map(|h| view! { <p class="text-xs/relaxed text-muted-foreground">{h}</p> })}
    </div>
  }
}
