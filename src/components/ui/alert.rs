//! Inline alert (rust-ui `alert`, shadcn classes): an icon, a title and an
//! optional detail line.

use icondata_core::Icon as IconData;
use leptos::prelude::*;

use super::cn;
use super::icon::{Icon, LuCircleCheck, LuCircleX, LuTriangleAlert};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertVariant {
  Success,
  Destructive,
  /// Something went wrong before there was a yes/no answer.
  Warning,
}

#[component]
pub fn Alert(
  variant: AlertVariant,
  #[prop(into)] title: String,
  #[prop(into, optional)] detail: Option<String>,
  #[prop(into, optional)] class: String,
) -> impl IntoView {
  let (tone, icon): (_, IconData) = match variant {
    AlertVariant::Success => (
      "border-success/30 bg-success/10 text-success",
      LuCircleCheck,
    ),
    AlertVariant::Destructive => (
      "border-destructive/30 bg-destructive/10 text-destructive",
      LuCircleX,
    ),
    AlertVariant::Warning => (
      "border-destructive/30 bg-destructive/10 text-destructive",
      LuTriangleAlert,
    ),
  };
  let class = cn(
    &format!(
      "flex w-full items-start gap-2 rounded-md border px-3 py-2 text-sm animate-in fade-in-0 duration-200 {tone}"
    ),
    &class,
  );
  view! {
    <div data-slot="alert" class=class>
      <Icon icon class="mt-0.5 size-4 shrink-0" />
      <div class="min-w-0">
        <p class="font-medium">{title}</p>
        {detail.map(|d| view! { <p class="text-foreground/80">{d}</p> })}
      </div>
    </div>
  }
}
