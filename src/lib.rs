//! Direct mod list and file fetcher for **Lesta Most Korabli** and **Lesta Most Tanki**.
//!
//! Bypasses the `Korabli.Most.exe` / `Tanki.Most.exe` desktop applications by reading the public
//! XML manifests and mod archives hosted on Lesta's CDN:
//!
//! 1. `most_configuration.xml` (`mk-most-config` or `mt-most-config`) → `<Cache Url="..."/>`
//! 2. `<cache_url>/.Configurations` → available game versions
//! 3. `<cache_url>/<version>/.Configuration` → hierarchical mod tree, dependencies & file paths
//! 4. `<cache_url>/<version>/.Localizations` → localized names, authors, descriptions & previews
//! 5. `<cache_url>/<version>/<path>` → direct `.zip` / `.mkmod.zip` / `.mtmod.zip` / `.patch` downloads
//!
//! # Quickstart
//!
//! ```no_run
//! use most_mod_fetch::{MostGame, MostModClient};
//! use std::path::Path;
//!
//! # async fn run() -> most_mod_fetch::Result<()> {
//! let client = MostModClient::for_game(MostGame::Korabli);
//! let catalog = client.fetch_catalog(None).await?;
//!
//! if let Some(entry) = catalog.find_mod("CHD_BADoBEST_Smart_Horizon") {
//!     println!("{} ({})", entry.display_name("ru-RU"), entry.id);
//!     client
//!         .download_mod(&catalog, &entry, Path::new("./downloads"), false)
//!         .await?;
//! }
//! # Ok(())
//! # }
//! ```

pub mod client;
pub mod error;
pub mod model;

pub use client::{
    MostGame, MostModClient, DEFAULT_CONFIG_URL, KORABLI_CONFIG_URL, TANKI_CONFIG_URL,
};
pub use error::{FetchError, Result};
pub use model::{
    CacheVersionEntry, LocalizationEntry, ModCatalog, ModEntry, ModFilter, ModJsonView,
    MostConfigRoot,
};
