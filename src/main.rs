use clap::{Parser, Subcommand, ValueEnum};
use most_mod_fetch::{FetchError, MostGame, MostModClient};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum GameArg {
    Korabli,
    Tanki,
}

impl From<GameArg> for MostGame {
    fn from(value: GameArg) -> Self {
        match value {
            GameArg::Korabli => MostGame::Korabli,
            GameArg::Tanki => MostGame::Tanki,
        }
    }
}

#[derive(Parser)]
#[command(
    name = "most-mod-fetch",
    version,
    about = "Fetch Most Korabli & Most Tanki mod list and files directly"
)]
struct Cli {
    /// Target game (korabli or tanki)
    #[arg(short, long, value_enum, default_value_t = GameArg::Korabli, global = true)]
    game: GameArg,

    /// Optional custom most_configuration.xml URL (overrides --game)
    #[arg(long, global = true)]
    config_url: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List available game versions in the remote .Cache
    Versions,

    /// List or search mods for a game version
    List {
        /// Game version (e.g. 26.12.0.0). Defaults to latest.
        #[arg(long)]
        version: Option<String>,

        /// Filter by substring in mod ID or localized name (case-insensitive)
        #[arg(long)]
        search: Option<String>,

        /// Preferred localization language (e.g. ru-RU, be-BY)
        #[arg(long, default_value = "ru-RU")]
        lang: String,

        /// Include category/group nodes as well as leaf mods
        #[arg(long)]
        include_groups: bool,
    },

    /// Show detailed info and direct download URLs for a mod ID
    Info {
        /// Mod ID (e.g. CHD_BADoBEST_Smart_Horizon)
        id: String,

        /// Game version (e.g. 26.12.0.0). Defaults to latest.
        #[arg(long)]
        version: Option<String>,

        /// Preferred localization language
        #[arg(long, default_value = "ru-RU")]
        lang: String,
    },

    /// Download a mod (and its ancestor dependencies) to a directory
    Download {
        /// Mod ID (e.g. CHD_BADoBEST_Smart_Horizon)
        id: String,

        /// Output directory
        #[arg(short, long, default_value = "./downloads")]
        out: PathBuf,

        /// Game version (e.g. 26.12.0.0). Defaults to latest.
        #[arg(long)]
        version: Option<String>,

        /// Also download .patch files if present
        #[arg(long)]
        include_patches: bool,
    },
}

#[tokio::main]
async fn main() -> Result<(), FetchError> {
    let cli = Cli::parse();
    let client = match cli.config_url {
        Some(url) => MostModClient::with_config_url(url),
        None => MostModClient::for_game(cli.game.into()),
    };

    match cli.command {
        Commands::Versions => {
            let cache_url = client.resolve_cache_url().await?;
            println!("Cache URL: {}", cache_url);
            let versions = client.fetch_versions(&cache_url).await?;
            for v in versions {
                let release = v
                    .releases
                    .as_ref()
                    .and_then(|r| r.items.first())
                    .and_then(|r| r.date.as_deref())
                    .unwrap_or("-");
                println!(
                    "  {:<12} transactions={:<5} release={}",
                    v.version,
                    v.transactions.map(|t| t.to_string()).unwrap_or_else(|| "-".into()),
                    release
                );
            }
        }
        Commands::List {
            version,
            search,
            lang,
            include_groups,
        } => {
            let catalog = client.fetch_catalog(version.as_deref()).await?;
            let mods = catalog.flatten_mods(!include_groups);
            let needle = search.as_deref().map(|s| s.to_lowercase());

            let mut count = 0usize;
            for m in &mods {
                let name = m.display_name(&lang);
                if let Some(ref q) = needle {
                    let hay_id = m.id.to_lowercase();
                    let hay_name = name.to_lowercase();
                    if !hay_id.contains(q) && !hay_name.contains(q) {
                        continue;
                    }
                }
                let cat = if m.category_path.is_empty() {
                    "-".to_string()
                } else {
                    m.category_path.join(" / ")
                };
                println!(
                    "{} | {} | {} | files={}",
                    m.id,
                    name,
                    cat,
                    m.all_paths().len()
                );
                count += 1;
            }
            eprintln!("Version: {} | Matched: {} mods", catalog.version, count);
        }
        Commands::Info { id, version, lang } => {
            let catalog = client.fetch_catalog(version.as_deref()).await?;
            let entry = catalog
                .find_mod(&id)
                .ok_or_else(|| FetchError::ModNotFound(id.clone()))?;

            println!("ID:       {}", entry.id);
            println!("Name:     {}", entry.display_name(&lang));
            println!("Version:  {}", catalog.version);
            println!("Category: {}", entry.category_path.join(" / "));
            if let Some(author) = &entry.author {
                println!("Author:   {}", author);
            }
            if let Some(preview) = entry.preview_path(&lang) {
                println!("Preview:  {}", catalog.resolve_preview_url(preview));
            }
            println!("Files:");
            for p in entry.all_paths() {
                println!("  {} -> {}", p, catalog.resolve_file_url(p));
            }
            if !entry.patches.is_empty() {
                println!("Patches:");
                for p in &entry.patches {
                    println!("  {} -> {}", p, catalog.resolve_file_url(p));
                }
            }
        }
        Commands::Download {
            id,
            out,
            version,
            include_patches,
        } => {
            let catalog = client.fetch_catalog(version.as_deref()).await?;
            let entry = catalog
                .find_mod(&id)
                .ok_or_else(|| FetchError::ModNotFound(id.clone()))?;

            println!(
                "Downloading '{}' (version {}) to {}...",
                entry.id,
                catalog.version,
                out.display()
            );
            let files = client
                .download_mod(&catalog, &entry, &out, include_patches)
                .await?;
            for (path, size) in files {
                println!("  saved {} ({} bytes)", path.display(), size);
            }
        }
    }

    Ok(())
}
