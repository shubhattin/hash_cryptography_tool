//! Tooltip (rust-ui `tooltip`: pure CSS, shown on hover or keyboard focus),
//! styled like the shadcn-svelte tooltip.

use leptos::prelude::*;

use super::cn;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipSide {
  #[default]
  Top,
  Bottom,
}

#[component]
pub fn Tooltip(
  /// Tooltip text (reactive, e.g. "Copied!").
  #[prop(into)]
  content: Signal<String>,
  #[prop(optional)] side: TooltipSide,
  #[prop(into, optional)] class: String,
  children: Children,
) -> impl IntoView {
  let (bubble, arrow) = match side {
    TooltipSide::Top => ("bottom-full mb-2", "-bottom-1"),
    TooltipSide::Bottom => ("top-full mt-2", "-top-1"),
  };
  view! {
    <span class=cn("group/tooltip relative inline-flex", &class)>
      {children()}
      <span
        role="tooltip"
        data-slot="tooltip-content"
        class=format!(
          "pointer-events-none absolute left-1/2 z-50 inline-flex w-max max-w-xs -translate-x-1/2 items-center gap-1.5 rounded-md bg-foreground px-3 py-1.5 text-xs text-background opacity-0 transition-opacity duration-150 group-hover/tooltip:opacity-100 group-hover/tooltip:delay-300 group-has-[:focus-visible]/tooltip:opacity-100 {bubble}",
        )
      >
        {move || content.get()}
        <span class=format!(
          "absolute left-1/2 size-2.5 -translate-x-1/2 rotate-45 rounded-[2px] bg-foreground {arrow}",
        )></span>
      </span>
    </span>
  }
}
