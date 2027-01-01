//! Badge (rust-ui `badge`, shadcn-svelte classes).

use leptos::prelude::*;

use super::cn;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
  #[default]
  Default,
  Secondary,
  Destructive,
  Outline,
  Ghost,
}

const BASE: &str = "h-5 gap-1 rounded-md border border-transparent px-2 py-0.5 text-xs font-medium transition-all has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&>svg]:size-3! group/badge inline-flex w-fit shrink-0 items-center justify-center overflow-hidden whitespace-nowrap focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 [&>svg]:pointer-events-none";

pub fn badge_class(variant: BadgeVariant, extra: &str) -> String {
  let v = match variant {
    BadgeVariant::Default => "bg-primary text-primary-foreground [a]:hover:bg-primary/80",
    BadgeVariant::Secondary => "bg-secondary text-secondary-foreground [a]:hover:bg-secondary/80",
    BadgeVariant::Destructive => {
      "bg-destructive/10 [a]:hover:bg-destructive/20 text-destructive dark:bg-destructive/20"
    }
    BadgeVariant::Outline => {
      "border-border text-foreground [a]:hover:bg-muted [a]:hover:text-muted-foreground"
    }
    BadgeVariant::Ghost => "hover:bg-muted hover:text-muted-foreground dark:hover:bg-muted/50",
  };
  cn(&format!("{BASE} {v}"), extra)
}

#[component]
pub fn Badge(
  #[prop(optional)] variant: BadgeVariant,
  #[prop(into, optional)] class: String,
  children: Children,
) -> impl IntoView {
  view! {
    <span data-slot="badge" class=badge_class(variant, &class)>
      {children()}
    </span>
  }
}
