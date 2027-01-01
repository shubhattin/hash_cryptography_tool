//! `/pass_hash`: hash and verify passwords. One tab per algorithm, each with
//! its parameters on top and the shared [`forms`] below.

mod argon2;
mod bcrypt;
mod forms;
mod salted_sha;
mod scrypt;

use leptos::prelude::*;

use crate::components::app_layout::AppLayout;
use crate::components::secret_input::provide_hide_secrets;
use crate::components::ui::tabs::{TabKey, TabsContent, TabsList};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Algorithm {
  Argon2,
  Bcrypt,
  Scrypt,
  SaltedSha,
}

impl TabKey for Algorithm {
  fn key(self) -> &'static str {
    match self {
      Self::Argon2 => "argon2",
      Self::Bcrypt => "bcrypt",
      Self::Scrypt => "scrypt",
      Self::SaltedSha => "salted-sha",
    }
  }
}

const TABS: &[(Algorithm, &str)] = &[
  (Algorithm::Argon2, "Argon2"),
  (Algorithm::Bcrypt, "bcrypt"),
  (Algorithm::Scrypt, "scrypt"),
  (Algorithm::SaltedSha, "Salted SHA"),
];

#[component]
pub fn PassHashPage() -> impl IntoView {
  provide_hide_secrets();
  let tab = RwSignal::new(Algorithm::Argon2);
  view! {
    <AppLayout
      title="Password hashing"
      subtitle="Hash a password the way a server would store it, or check one against a stored hash."
    >
      <TabsList value=tab tabs=TABS label="Algorithm" class="rise mb-5 sm:w-fit" />
      <TabsContent value=tab tab=Algorithm::Argon2>
        <argon2::Argon2Panel />
      </TabsContent>
      <TabsContent value=tab tab=Algorithm::Bcrypt>
        <bcrypt::BcryptPanel />
      </TabsContent>
      <TabsContent value=tab tab=Algorithm::Scrypt>
        <scrypt::ScryptPanel />
      </TabsContent>
      <TabsContent value=tab tab=Algorithm::SaltedSha>
        <salted_sha::SaltedShaPanel />
      </TabsContent>
    </AppLayout>
  }
}
