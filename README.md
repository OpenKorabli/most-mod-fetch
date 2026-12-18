# most-mod-fetch

Direct mod list and file fetcher for **Lesta Most Korabli** and **Lesta Most Tanki**, bypassing the `Korabli.Most.exe` / `Tanki.Most.exe` desktop applications.

> **Disclaimer**: Unofficial tool. It reads publicly accessible XML manifests and mod archives from Lesta's official CDN (`mods.lesta.ru` / `dl-*-mods-s3.lesta.ru`).

## Features

- Supports both **Most Korabli** (`--game korabli`) and **Most Tanki** (`--game tanki`), or any custom `most_configuration.xml` URL.
- Automatically resolves the active `.Cache` base URL and latest game version.
- Parses `.Configuration` and `.Localizations` into a unified `ModCatalog`.
- Automatically inherits parent category `<Paths>` dependencies (e.g. shared `.mkmod.zip` / `.mtmod.zip` libraries).
- Streams mod archives, dependencies, and optional `.patch` files directly to disk.
- Provides both an async Rust library (`most_mod_fetch`) and a CLI binary (`most-mod-fetch`).

## Installation

### As a library

```toml
[dependencies]
most-mod-fetch = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

### As a CLI tool

```bash
cargo install most-mod-fetch
```

## Library Quickstart

```rust,no_run
use most_mod_fetch::{MostGame, MostModClient};
use std::path::Path;

#[tokio::main]
async fn main() -> most_mod_fetch::Result<()> {
    let client = MostModClient::for_game(MostGame::Korabli);

    // Fetch the latest game version's mod catalog (.Configuration + .Localizations)
    let catalog = client.fetch_catalog(None).await?;
    println!("Loaded {} (version {})", catalog.cache_url, catalog.version);

    // Flatten leaf mods and search by name or ID
    for m in catalog.flatten_mods(true).iter().take(5) {
        println!("{} - {}", m.id, m.display_name("ru-RU"));
    }

    // Download a mod along with its ancestor dependencies
    if let Some(entry) = catalog.find_mod("CHD_BADoBEST_Smart_Horizon") {
        let files = client
            .download_mod(&catalog, &entry, Path::new("./downloads"), false)
            .await?;
        for (path, bytes) in files {
            println!("Saved {} ({} bytes)", path.display(), bytes);
        }
    }

    Ok(())
}
```

## CLI Usage

```bash
# List available game versions
most-mod-fetch --game korabli versions
most-mod-fetch --game tanki versions

# List or search mods for the latest version
most-mod-fetch --game korabli list --search "Horizon"
most-mod-fetch --game tanki list --search "Screaming"

# Inspect a mod's metadata, dependencies, preview URL, and file URLs
most-mod-fetch --game korabli info CHD_BADoBEST_Smart_Horizon
most-mod-fetch --game tanki info HU_DI_AN_Screaming_sun

# Download a mod and its ancestor dependencies
most-mod-fetch --game korabli download CHD_BADoBEST_Smart_Horizon --out ./downloads --include-patches
most-mod-fetch --game tanki download HU_DI_AN_Screaming_sun --out ./downloads

# Machine-readable JSON output with category & ID filters
most-mod-fetch --game korabli list \
  --category UI --category Port --category HudLib --category Other \
  --exclude-category Port/PM_Modified_Ports \
  --exclude-path-contains OT_Localization \
  --exclude-id HL_Banner \
  --json

most-mod-fetch --game korabli versions --json
most-mod-fetch --game korabli info CHD_BADoBEST_Smart_Horizon --json
```

## How It Works

1. Fetches `most_configuration.xml`:
   - Korabli: `https://mods.lesta.ru/mk-most-config/most_configuration.xml`
   - Tanki: `https://mods.lesta.ru/mt-most-config/most_configuration.xml`
2. Extracts the active `<Cache Url="..."/>`.
3. Fetches `<cache_url>/.Configurations` to discover available game versions.
4. Fetches `<cache_url>/<version>/.Configuration` and `<cache_url>/<version>/.Localizations`.
5. Resolves mod archives at `<cache_url>/<version>/<path>` and preview images at `<cache_url>/Shared/<preview>`.

## License

Licensed under the [MIT License](LICENSE).
