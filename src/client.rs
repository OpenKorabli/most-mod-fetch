use crate::error::{FetchError, Result};
use crate::model::{
    CacheConfigurations, CacheVersionEntry, LocalizationsConfig, ModCatalog, ModConfiguration,
    ModEntry, MostConfigRoot,
};
use futures_util::StreamExt;
use reqwest::Client;
use std::path::{Path, PathBuf};
use tokio::io::AsyncWriteExt;

/// Bootstrap configuration URL for Most Korabli.
pub const KORABLI_CONFIG_URL: &str =
    "https://mods.lesta.ru/mk-most-config/most_configuration.xml";

/// Bootstrap configuration URL for Most Tanki.
pub const TANKI_CONFIG_URL: &str =
    "https://mods.lesta.ru/mt-most-config/most_configuration.xml";

/// Default URL for Most Korabli's bootstrap configuration XML.
pub const DEFAULT_CONFIG_URL: &str = KORABLI_CONFIG_URL;

/// Supported Lesta Most games.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MostGame {
    Korabli,
    Tanki,
}

impl MostGame {
    /// Returns the bootstrap `most_configuration.xml` URL for this game.
    pub const fn config_url(self) -> &'static str {
        match self {
            MostGame::Korabli => KORABLI_CONFIG_URL,
            MostGame::Tanki => TANKI_CONFIG_URL,
        }
    }
}

/// Async client that fetches Most mod metadata and files directly from Lesta's S3/CDN.
#[derive(Debug, Clone)]
pub struct MostModClient {
    http: Client,
    config_url: String,
}

impl Default for MostModClient {
    fn default() -> Self {
        Self::new()
    }
}

impl MostModClient {
    /// Creates a new client using [`DEFAULT_CONFIG_URL`] (Most Korabli).
    pub fn new() -> Self {
        Self::for_game(MostGame::Korabli)
    }

    /// Creates a new client configured for the given [`MostGame`].
    pub fn for_game(game: MostGame) -> Self {
        Self::with_config_url(game.config_url())
    }

    /// Creates a new client with a custom `most_configuration.xml` URL.
    pub fn with_config_url(config_url: impl Into<String>) -> Self {
        let http = Client::builder()
            .user_agent("most-mod-fetch/0.1")
            .build()
            .expect("failed to build reqwest client");
        Self {
            http,
            config_url: config_url.into(),
        }
    }

    /// Fetches and parses `most_configuration.xml`.
    pub async fn fetch_most_config(&self) -> Result<MostConfigRoot> {
        let xml = self
            .http
            .get(&self.config_url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        Ok(quick_xml::de::from_str(&xml)?)
    }

    /// Resolves the active remote `.Cache` base URL from `most_configuration.xml`.
    pub async fn resolve_cache_url(&self) -> Result<String> {
        let root = self.fetch_most_config().await?;
        root.configurations
            .items
            .into_iter()
            .find(|c| c.is_remote_available())
            .and_then(|c| c.cache.map(|cache| cache.url))
            .ok_or(FetchError::NoAvailableCache)
    }

    /// Fetches `<cache_url>/.Configurations` listing available game versions.
    pub async fn fetch_versions(&self, cache_url: &str) -> Result<Vec<CacheVersionEntry>> {
        let url = format!("{}/.Configurations", cache_url.trim_end_matches('/'));
        let xml = self
            .http
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        let parsed: CacheConfigurations = quick_xml::de::from_str(&xml)?;
        Ok(parsed.entries)
    }

    /// Picks the latest non-`Shared` game version from `.Configurations`.
    pub fn latest_game_version<'a>(entries: &'a [CacheVersionEntry]) -> Option<&'a str> {
        entries
            .iter()
            .filter(|e| !e.version.eq_ignore_ascii_case("Shared"))
            .last()
            .map(|e| e.version.as_str())
    }

    /// Fetches `<cache_url>/<version>/.Configuration` and `.Localizations` into a [`ModCatalog`].
    /// If `version` is `None`, automatically selects the latest non-`Shared` version.
    pub async fn fetch_catalog(&self, version: Option<&str>) -> Result<ModCatalog> {
        let cache_url = self.resolve_cache_url().await?;
        let versions = self.fetch_versions(&cache_url).await?;

        let selected_version = match version {
            Some(v) => {
                if !versions.iter().any(|e| e.version == v) {
                    return Err(FetchError::VersionNotFound(v.to_string()));
                }
                v.to_string()
            }
            None => Self::latest_game_version(&versions)
                .ok_or_else(|| FetchError::VersionNotFound("latest".to_string()))?
                .to_string(),
        };

        let base = cache_url.trim_end_matches('/');
        let config_url = format!("{}/{}/.Configuration", base, selected_version);
        let loc_url = format!("{}/{}/.Localizations", base, selected_version);

        let (config_xml, loc_xml) = tokio::try_join!(
            self.fetch_text(&config_url),
            self.fetch_text(&loc_url),
        )?;

        let configuration: ModConfiguration = quick_xml::de::from_str(&config_xml)?;
        let localizations: LocalizationsConfig = quick_xml::de::from_str(&loc_xml)?;

        Ok(ModCatalog {
            version: selected_version,
            cache_url,
            configuration,
            localizations,
        })
    }

    async fn fetch_text(&self, url: &str) -> Result<String> {
        Ok(self
            .http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?)
    }

    /// Sends an HTTP `HEAD` request and returns `Content-Length` if provided by the server.
    pub async fn head_content_length(&self, url: &str) -> Result<Option<u64>> {
        let resp = self.http.head(url).send().await?.error_for_status()?;
        Ok(resp.content_length())
    }

    /// Downloads a remote URL into memory as a `Vec<u8>`.
    pub async fn download_bytes(&self, url: &str) -> Result<Vec<u8>> {
        let bytes = self
            .http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        Ok(bytes.to_vec())
    }

    /// Streams a remote URL to `dest_path`, creating parent directories as needed.
    /// Returns the number of bytes written.
    pub async fn download_to_file(&self, url: &str, dest_path: &Path) -> Result<u64> {
        if let Some(parent) = dest_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let resp = self.http.get(url).send().await?.error_for_status()?;
        let mut file = tokio::fs::File::create(dest_path).await?;
        let mut stream = resp.bytes_stream();
        let mut written: u64 = 0;

        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            file.write_all(&bytes).await?;
            written += bytes.len() as u64;
        }
        file.flush().await?;
        Ok(written)
    }

    /// Downloads all files for a [`ModEntry`] (including ancestor dependency paths and optionally patches)
    /// into `out_dir`, preserving their relative archive paths.
    pub async fn download_mod(
        &self,
        catalog: &ModCatalog,
        entry: &ModEntry,
        out_dir: &Path,
        include_patches: bool,
    ) -> Result<Vec<(PathBuf, u64)>> {
        let mut rel_paths: Vec<&str> = entry.all_paths();
        if include_patches {
            for p in &entry.patches {
                rel_paths.push(p.as_str());
            }
        }

        let mut downloaded = Vec::with_capacity(rel_paths.len());
        for rel in rel_paths {
            let normalized = rel.replace('\\', "/");
            let dest = out_dir.join(&normalized);
            let url = catalog.resolve_file_url(&normalized);
            let size = self.download_to_file(&url, &dest).await?;
            downloaded.push((dest, size));
        }
        Ok(downloaded)
    }
}
