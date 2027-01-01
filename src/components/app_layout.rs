//! Page frame: sticky header (brand, tools, theme menu), heading and footer.

use leptos::prelude::*;
use leptos_meta::{Meta, Title};
use leptos_router::components::A;

use crate::components::theme::{ThemeMode, use_theme};
use crate::components::ui::dropdown_menu::{DropdownMenu, DropdownMenuRadioItem};
use crate::components::ui::icon::{Icon, LuHash, LuMonitor, LuMoon, LuShieldCheck, LuSun};

const SOURCE_URL: &str = "https://github.com/shubhattin/hash_cryptography_tool";

#[component]
pub fn AppLayout(
  title: &'static str,
  /// Also the page's meta description.
  subtitle: &'static str,
  children: Children,
) -> impl IntoView {
  view! {
    <Title text=title />
    <Meta name="description" content=subtitle />
    <div class="flex min-h-svh flex-col">
      {AppHeader().into_any()}
      <main class="mx-auto w-full max-w-5xl flex-1 px-4 py-8 sm:py-10">
        <div class="mb-6 space-y-1.5">
          <h1 class="text-2xl font-semibold tracking-tight">{title}</h1>
          <p class="max-w-2xl text-sm text-pretty text-muted-foreground">{subtitle}</p>
        </div>
        {children()}
      </main>
      {AppFooter().into_any()}
    </div>
  }
  // Type-erased: fully typed page trees hit rustc's depth limit in release builds.
  .into_any()
}

#[component]
fn AppHeader() -> impl IntoView {
  view! {
    <header class="sticky top-0 z-30 border-b bg-background/80 backdrop-blur">
      <div class="mx-auto flex h-14 w-full max-w-5xl items-center justify-between gap-2 px-4">
        <a href="/" aria-label="Hash Tool" class="flex items-center gap-2 rounded-lg font-semibold tracking-tight">
          <span class="grid size-7 shrink-0 place-items-center rounded-lg bg-primary text-primary-foreground shadow-sm">
            <Icon icon=LuHash class="size-4" />
          </span>
          <span class="max-sm:hidden">"Hash Tool"</span>
        </a>
        <div class="flex items-center gap-1">
          <nav aria-label="Tools" class="flex items-center gap-0.5">
            <NavLink href="/" label="Hashes" />
            <NavLink href="/pass_hash" label="Passwords" />
            <NavLink href="/encrypt" label="Encrypt" />
          </nav>
          <ThemeMenu />
        </div>
      </div>
    </header>
  }
}

#[component]
fn NavLink(href: &'static str, label: &'static str) -> impl IntoView {
  view! {
    <A
      href=href
      exact=true
      attr:class="inline-flex h-8 items-center rounded-md border border-transparent px-3 text-sm font-medium text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 aria-[current=page]:bg-secondary aria-[current=page]:text-secondary-foreground"
    >
      {label}
    </A>
  }
}

#[component]
fn ThemeMenu() -> impl IntoView {
  let theme = use_theme();
  let item = move |mode: ThemeMode, icon, label: &'static str| {
    view! {
      <DropdownMenuRadioItem
        selected=Signal::derive(move || theme.0.get() == mode)
        on_select=move |()| theme.set(mode)
      >
        <Icon icon=icon />
        {label}
      </DropdownMenuRadioItem>
    }
  };
  view! {
    <DropdownMenu
      label="Theme"
      trigger=|| {
        view! {
          <Icon icon=LuSun class="dark:hidden" />
          <Icon icon=LuMoon class="hidden dark:block" />
        }
      }
    >
      {item(ThemeMode::System, LuMonitor, "System")}
      {item(ThemeMode::Light, LuSun, "Light")}
      {item(ThemeMode::Dark, LuMoon, "Dark")}
    </DropdownMenu>
  }
}

#[component]
fn AppFooter() -> impl IntoView {
  view! {
    <footer class="border-t">
      <div class="mx-auto flex w-full max-w-5xl flex-wrap items-center justify-between gap-x-6 gap-y-2 px-4 py-5 text-sm text-muted-foreground">
        <p class="flex items-center gap-2">
          <Icon icon=LuShieldCheck class="size-4 shrink-0 text-success" />
          "Everything runs in your browser. Nothing you type is sent anywhere."
        </p>
        <a
          href=SOURCE_URL
          target="_blank"
          rel="noopener noreferrer"
          class="underline-offset-4 hover:text-foreground hover:underline"
        >
          "Source on GitHub"
        </a>
      </div>
    </footer>
  }
}
