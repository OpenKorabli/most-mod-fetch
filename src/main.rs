use clap::{Args, Parser, Subcommand, ValueEnum};
use most_mod_fetch::{FetchError, ModFilter, ModJsonView, MostGame, MostModClient};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum GameArg {
    Korabli,
    Tanki,
}

impl GameArg {
    fn as_str(self) -> &'static str {
        match self {
            GameArg::Korabli => "korabli",
            GameArg::Tanki => "tanki",
        }
    }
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

#[derive(Args, Clone, Default)]
struct FilterArgs {
    /// Keep mods whose category_path starts with <PREFIX> (repeatable)
    #[arg(long = "category")]
    categories: Vec<String>,

    /// Exclude mods whose category_path starts with <PREFIX> (repeatable)
    #[arg(long = "exclude-category")]
    exclude_categories: Vec<String>,

    /// Exclude specific mod IDs (repeatable)
    #[arg(long = "exclude-id")]
    exclude_ids: Vec<String>,

    /// Exclude mods whose own_paths contain <SUBSTR> (repeatable)
    #[arg(long = "exclude-path-contains")]
    exclude_path_contains: Vec<String>,
}

impl From<FilterArgs> for ModFilter {
    fn from(f: FilterArgs) -> Self {
        Self {
            categories: f.categories,
            exclude_categories: f.exclude_categories,
            exclude_ids: f.exclude_ids,
            exclude_path_contains: f.exclude_path_contains,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// List available game versions in the remote .Cache
    Versions {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },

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

        #[command(flatten)]
        filter: FilterArgs,

        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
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

        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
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

#[derive(Serialize)]
struct VersionsJson<'a> {
    cache_url: &'a str,
    versions: Vec<most_mod_fetch::CacheVersionEntry>,
}

#[derive(Serialize)]
struct ListJson<'a> {
    version: &'a str,
    cache_url: &'a str,
    mods: Vec<ModJsonView>,
}

#[derive(Serialize)]
struct InfoJson<'a> {
    version: &'a str,
    cache_url: &'a str,
    preview_url: Option<String>,
    patch_urls: Vec<String>,
    #[serde(flatten)]
    entry: ModJsonView,
}

#[tokio::main]
async fn main() -> Result<(), FetchError> {
    let cli = Cli::parse();
    let game_label = if cli.config_url.is_some() {
        "custom"
    } else {
        cli.game.as_str()
    };
    let client = match cli.config_url {
        Some(url) => MostModClient::with_config_url(url),
        None => MostModClient::for_game(cli.game.into()),
    };

    match cli.command {
        Commands::Versions { json } => {
            let cache_url = client.resolve_cache_url().await?;
            let versions = client.fetch_versions(&cache_url).await?;
            if json {
                let payload = VersionsJson {
                    cache_url: &cache_url,
                    versions,
                };
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
                );
            } else {
                println!("Cache URL: {}", cache_url);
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
                        v.transactions
                            .map(|t| t.to_string())
                            .unwrap_or_else(|| "-".into()),
                        release
                    );
                }
            }
        }
        Commands::List {
            version,
            search,
            lang,
            include_groups,
            filter,
            json,
        } => {
            let catalog = client.fetch_catalog(version.as_deref()).await?;
            let mod_filter: ModFilter = filter.into();
            let mods = catalog.flatten_mods(!include_groups);
            let needle = search.as_deref().map(|s| s.to_lowercase());

            let filtered: Vec<_> = mods
                .into_iter()
                .filter(|m| mod_filter.matches(m))
                .filter(|m| {
                    if let Some(ref q) = needle {
                        let hay_id = m.id.to_lowercase();
                        let hay_name = m.display_name(&lang).to_lowercase();
                        hay_id.contains(q) || hay_name.contains(q)
                    } else {
                        true
                    }
                })
                .collect();

            if json {
                let payload = ListJson {
                    version: &catalog.version,
                    cache_url: &catalog.cache_url,
                    mods: filtered
                        .iter()
                        .map(|m| catalog.to_json_view(m, &lang))
                        .collect(),
                };
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
                );
            } else {
                for m in &filtered {
                    let name = m.display_name(&lang);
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
                }
                eprintln!(
                    "Version: {} | Matched: {} mods",
                    catalog.version,
                    filtered.len()
                );
            }
        }
        Commands::Info {
            id,
            version,
            lang,
            json,
        } => {
            let catalog = client.fetch_catalog(version.as_deref()).await?;
            let entry = catalog
                .find_mod(&id)
                .ok_or_else(|| FetchError::ModNotFound(id.clone()))?;

            if json {
                let payload = InfoJson {
                    version: &catalog.version,
                    cache_url: &catalog.cache_url,
                    preview_url: entry
                        .preview_path(&lang)
                        .map(|p| catalog.resolve_preview_url(p)),
                    patch_urls: entry
                        .patches
                        .iter()
                        .map(|p| catalog.resolve_file_url(p))
                        .collect(),
                    entry: catalog.to_json_view(&entry, &lang),
                };
                println!(
                    "{}",
                    serde_json::to_string_pretty(&payload)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
                );
            } else {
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
