//! The HTML shell, the root component and the routes.
//!
//! Every route is rendered to a static file at build time (`SsrMode::Static`)
//! and hydrated in the browser. There is no server in production.

use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags, Title, provide_meta_context};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::static_routes::StaticRoute;
use leptos_router::{SsrMode, path};

use crate::components::theme::{THEME_SCRIPT, provide_theme};
use crate::pages::encrypt::EncryptPage;
use crate::pages::hashes::HashesPage;
use crate::pages::not_found::NotFound;
use crate::pages::pass_hash::PassHashPage;

pub fn shell(options: LeptosOptions) -> impl IntoView {
  view! {
    <!DOCTYPE html>
    <html lang="en">
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        // Theme class before first paint (no flash of the wrong theme).
        <script inner_html=THEME_SCRIPT></script>
        <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
        <link rel="alternate icon" href="/favicon.ico" />
        // `/pkg/hash_tool_rs.css`, or its content-hashed name in production.
        <HashedStylesheet options=options.clone() id="leptos" />
        <AutoReload options=options.clone() />
        <HydrationScripts options />
        <MetaTags />
      </head>
      <body class="bg-background font-sans text-foreground antialiased">
        <App />
      </body>
    </html>
  }
}

#[component]
pub fn App() -> impl IntoView {
  provide_meta_context();
  provide_theme();
  let page = || SsrMode::Static(StaticRoute::new());

  view! {
    <Title formatter=|title| format!("{title} · Hash Tool") />
    <Router>
      <Routes fallback=NotFound>
        <Route path=path!("/") view=HashesPage ssr=page() />
        <Route path=path!("/pass_hash") view=PassHashPage ssr=page() />
        <Route path=path!("/encrypt") view=EncryptPage ssr=page() />
        <Route path=path!("/404") view=NotFound ssr=page() />
      </Routes>
    </Router>
  }
}
