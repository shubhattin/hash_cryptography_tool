//! Button (rust-ui `button`, shadcn-svelte "rhea" classes).
//!
//! Extra attributes and events pass through: `<Button attr:aria-label="Edit"
//! on:click=…>`. [`ButtonLink`] renders the same look as an `<a>`.

use leptos::prelude::*;

use super::cn;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
  #[default]
  Default,
  Outline,
  Secondary,
  Ghost,
  Destructive,
  Link,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
  #[default]
  Default,
  Xs,
  Sm,
  Lg,
  Icon,
  IconXs,
  IconSm,
  IconLg,
}

const BASE: &str = "focus-visible:border-ring focus-visible:ring-ring/30 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:aria-invalid:border-destructive/50 rounded-md border border-transparent bg-clip-padding text-sm font-medium focus-visible:ring-3 aria-invalid:ring-3 active:not-aria-[haspopup]:translate-y-px [&_svg:not([class*='size-'])]:size-4 group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-none select-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 cursor-pointer";

impl ButtonVariant {
  fn class(self) -> &'static str {
    match self {
      Self::Default => "bg-primary text-primary-foreground hover:bg-primary/80",
      Self::Outline => {
        "border-border bg-background dark:bg-transparent hover:bg-muted hover:text-foreground dark:hover:bg-input/30 aria-expanded:bg-muted aria-expanded:text-foreground"
      }
      Self::Secondary => {
        "bg-secondary text-secondary-foreground hover:bg-[color-mix(in_oklch,var(--secondary),var(--foreground)_5%)] aria-expanded:bg-secondary aria-expanded:text-secondary-foreground"
      }
      Self::Ghost => {
        "hover:bg-muted hover:text-foreground dark:hover:bg-muted/50 aria-expanded:bg-muted aria-expanded:text-foreground"
      }
      Self::Destructive => {
        "bg-destructive/10 hover:bg-destructive/20 focus-visible:ring-destructive/20 dark:focus-visible:ring-destructive/40 dark:bg-destructive/20 text-destructive focus-visible:border-destructive/40 dark:hover:bg-destructive/30"
      }
      Self::Link => "text-primary underline-offset-4 hover:underline",
    }
  }
}

impl ButtonSize {
  fn class(self) -> &'static str {
    match self {
      Self::Default => {
        "h-8 gap-1.5 px-3 has-data-[icon=inline-end]:pr-2.5 has-data-[icon=inline-start]:pl-2.5"
      }
      Self::Xs => {
        "h-6 gap-1 px-2.5 text-xs has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2 [&_svg:not([class*='size-'])]:size-3"
      }
      Self::Sm => {
        "h-7 gap-1 px-3 has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2"
      }
      Self::Lg => {
        "h-9 gap-1.5 px-4 has-data-[icon=inline-end]:pr-3 has-data-[icon=inline-start]:pl-3"
      }
      Self::Icon => "size-8",
      Self::IconXs => "size-6 [&_svg:not([class*='size-'])]:size-3",
      Self::IconSm => "size-7",
      Self::IconLg => "size-9",
    }
  }
}

/// Classes of a button with this variant and size (for non-button elements
/// that should look like one).
pub fn button_class(variant: ButtonVariant, size: ButtonSize, extra: &str) -> String {
  cn(
    &format!("{BASE} {} {}", variant.class(), size.class()),
    extra,
  )
}

#[component]
pub fn Button(
  #[prop(optional)] variant: ButtonVariant,
  #[prop(optional)] size: ButtonSize,
  #[prop(into, optional)] class: Signal<String>,
  #[prop(into, optional)] disabled: Signal<bool>,
  /// `button` (default) or `submit`.
  #[prop(optional)]
  submit: bool,
  children: Children,
) -> impl IntoView {
  let class = move || button_class(variant, size, &class.get());
  view! {
    <button
      type=if submit { "submit" } else { "button" }
      data-slot="button"
      class=class
      disabled=move || disabled.get()
    >
      {children()}
    </button>
  }
}

#[component]
pub fn ButtonLink(
  #[prop(into)] href: String,
  #[prop(optional)] variant: ButtonVariant,
  #[prop(optional)] size: ButtonSize,
  #[prop(into, optional)] class: String,
  children: Children,
) -> impl IntoView {
  let class = button_class(variant, size, &class);
  view! {
    <a href=href data-slot="button" class=class>
      {children()}
    </a>
  }
}
