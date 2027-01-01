//! Renders every route to static HTML in `target/site`, then serves it for
//! local development (`cargo leptos watch`). With `--ssg-only` it stops after
//! rendering; `scripts/build.sh` uses that for the production build.

#![recursion_limit = "256"]

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
  use hash_tool_rs::app::shell;
  use leptos::prelude::*;
  use leptos_axum::{LeptosRoutes, generate_route_list_with_ssg};

  let options = get_configuration(Some("Cargo.toml"))?.leptos_options;
  let addr = options.site_addr;

  // The full shell, not just `App`: the files need the hydration scripts.
  let (routes, static_files) = generate_route_list_with_ssg({
    let options = options.clone();
    move || shell(options.clone())
  });
  static_files.generate(&options).await;
  if std::env::args().any(|arg| arg == "--ssg-only") {
    return Ok(());
  }

  let app = axum::Router::new()
    .leptos_routes(&options, routes, {
      let options = options.clone();
      move || shell(options.clone())
    })
    .fallback(leptos_axum::file_and_error_handler(shell))
    .with_state(options);
  let listener = tokio::net::TcpListener::bind(&addr).await?;
  eprintln!("listening on http://{addr}");
  axum::serve(listener, app).await?;
  Ok(())
}

#[cfg(not(feature = "ssr"))]
fn main() {}
