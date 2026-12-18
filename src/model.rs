use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Root of `https://mods.lesta.ru/mk-most-config/most_configuration.xml`.
#[derive(Debug, Clone, Deserialize)]
pub struct MostConfigRoot {
    #[serde(rename = "Configurations")]
    pub configurations: MostConfigurations,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MostConfigurations {
    #[serde(rename = "Configuration", default)]
    pub items: Vec<MostAppConfiguration>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MostAppConfiguration {
    #[serde(rename = "@Version")]
    pub version: String,
    #[serde(rename = "@Available", default)]
    pub available: Option<String>,
    #[serde(rename = "Setup")]
    pub setup: Option<MostSetup>,
    #[serde(rename = "Cache")]
    pub cache: Option<MostCache>,
}

impl MostAppConfiguration {
    /// Returns true if this configuration is marked available and points to an HTTP(S) cache URL.
    pub fn is_remote_available(&self) -> bool {
        let avail = self
            .available
            .as_deref()
            .is_some_and(|v| v.eq_ignore_ascii_case("true"));
        let has_http_cache = self
            .cache
            .as_ref()
            .is_some_and(|c| c.url.starts_with("http://") || c.url.starts_with("https://"));
        avail && has_http_cache && !self.version.eq_ignore_ascii_case("LocalTest")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct MostSetup {
    #[serde(rename = "@Version")]
    pub version: Option<String>,
    #[serde(rename = "@Url")]
    pub url: Option<String>,
    #[serde(rename = "@Size")]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MostCache {
    #[serde(rename = "@Url")]
    pub url: String,
}

/// Root of `<cache_url>/.Configurations`.
#[derive(Debug, Clone, Deserialize)]
pub struct CacheConfigurations {
    #[serde(rename = "Configuration", default)]
    pub entries: Vec<CacheVersionEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CacheVersionEntry {
    #[serde(rename = "@Version")]
    pub version: String,
    #[serde(rename = "@Transactions")]
    pub transactions: Option<u32>,
    #[serde(rename = "Releases")]
    pub releases: Option<Releases>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Releases {
    #[serde(rename = "Release", default)]
    pub items: Vec<ReleaseInfo>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReleaseInfo {
    #[serde(rename = "@Realm")]
    pub realm: Option<String>,
    #[serde(rename = "$text")]
    pub date: Option<String>,
}

/// Root of `<cache_url>/<version>/.Configuration`.
#[derive(Debug, Clone, Deserialize)]
pub struct ModConfiguration {
    #[serde(rename = "@Version")]
    pub version: String,
    #[serde(rename = "HashCodeRules")]
    pub hash_code_rules: Option<HashCodeRules>,
    #[serde(rename = "Conflicts")]
    pub conflicts: Option<Conflicts>,
    #[serde(rename = "Items")]
    pub items: Option<ModItems>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HashCodeRules {
    #[serde(rename = "File", default)]
    pub files: Vec<HashCodeFile>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HashCodeFile {
    #[serde(rename = "@Name")]
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Conflicts {
    #[serde(rename = "Conflict", default)]
    pub items: Vec<ConflictRule>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConflictRule {
    #[serde(rename = "@Names")]
    pub names: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModItems {
    #[serde(rename = "Item", default)]
    pub items: Vec<ModItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModItem {
    #[serde(rename = "@Name")]
    pub name: String,
    #[serde(rename = "@Kind")]
    pub kind: Option<String>,
    #[serde(rename = "@Enabled")]
    pub enabled: Option<String>,
    #[serde(rename = "Paths")]
    pub paths: Option<ModPaths>,
    #[serde(rename = "Patches")]
    pub patches: Option<ModPatches>,
    #[serde(rename = "Items")]
    pub items: Option<ModItems>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModPaths {
    #[serde(rename = "Path", default)]
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModPatches {
    #[serde(rename = "Patch", default)]
    pub patches: Vec<String>,
}

/// Root of `<cache_url>/<version>/.Localizations`.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationsConfig {
    #[serde(rename = "@Version")]
    pub version: String,
    #[serde(rename = "Items")]
    pub items: Option<LocalizedItems>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalizedItems {
    #[serde(rename = "Item", default)]
    pub items: Vec<LocalizedItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalizedItem {
    #[serde(rename = "@Name")]
    pub name: String,
    #[serde(rename = "@Author")]
    pub author: Option<String>,
    #[serde(rename = "@Preview")]
    pub preview: Option<String>,
    #[serde(rename = "@Movie")]
    pub movie: Option<String>,
    #[serde(rename = "@Url")]
    pub url: Option<String>,
    #[serde(rename = "Localizations")]
    pub localizations: Option<LocalizationEntries>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationEntries {
    #[serde(rename = "Localization", default)]
    pub entries: Vec<LocalizationEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LocalizationEntry {
    #[serde(rename = "@Language")]
    pub language: String,
    #[serde(rename = "@Name")]
    pub name: Option<String>,
    #[serde(rename = "@Description")]
    pub description: Option<String>,
    #[serde(rename = "@Attention")]
    pub attention: Option<String>,
    #[serde(rename = "@Preview")]
    pub preview: Option<String>,
}

/// Flattened, resolved mod entry combining `.Configuration` tree data and `.Localizations`.
#[derive(Debug, Clone)]
pub struct ModEntry {
    /// Internal mod identifier (e.g. `CHD_BADoBEST_Smart_Horizon`).
    pub id: String,
    /// Hierarchy of parent category IDs from root to direct parent.
    pub category_path: Vec<String>,
    /// True if this node has no child `<Items>`.
    pub is_leaf: bool,
    /// Selection kind (`AND`, `OR`, etc.) if specified.
    pub kind: Option<String>,
    /// Paths declared directly on this node.
    pub own_paths: Vec<String>,
    /// Dependency paths inherited from ancestor categories.
    pub dependency_paths: Vec<String>,
    /// Patch files declared on this node.
    pub patches: Vec<String>,
    /// Author from `.Localizations`.
    pub author: Option<String>,
    /// Relative preview image path (hosted under `<cache_url>/Shared/<preview>`).
    pub preview: Option<String>,
    /// Movie filename from `.Localizations`.
    pub movie: Option<String>,
    /// External URL from `.Localizations`.
    pub url: Option<String>,
    /// Localized display names/descriptions keyed by language tag (e.g. `ru-RU`, `be-BY`).
    pub localizations: Vec<LocalizationEntry>,
}

impl ModEntry {
    /// Returns the localized display name for `lang` (falling back to `ru-RU`, first entry, or `id`).
    pub fn display_name(&self, lang: &str) -> &str {
        self.localizations
            .iter()
            .find(|l| l.language.eq_ignore_ascii_case(lang))
            .or_else(|| {
                self.localizations
                    .iter()
                    .find(|l| l.language.eq_ignore_ascii_case("ru-RU"))
            })
            .or_else(|| self.localizations.first())
            .and_then(|l| l.name.as_deref())
            .unwrap_or(&self.id)
    }

    /// Returns the preview image relative path, checking the item-level `preview` first
    /// (Most Korabli) and falling back to the localization-level `preview` (Most Tanki).
    pub fn preview_path(&self, lang: &str) -> Option<&str> {
        self.preview.as_deref().or_else(|| {
            self.localizations
                .iter()
                .find(|l| l.language.eq_ignore_ascii_case(lang))
                .or_else(|| {
                    self.localizations
                        .iter()
                        .find(|l| l.language.eq_ignore_ascii_case("ru-RU"))
                })
                .or_else(|| self.localizations.first())
                .and_then(|l| l.preview.as_deref())
        })
    }

    /// Returns all required download paths (ancestor dependencies + own paths), deduplicated in order.
    pub fn all_paths(&self) -> Vec<&str> {
        let mut out = Vec::with_capacity(self.dependency_paths.len() + self.own_paths.len());
        for p in self.dependency_paths.iter().chain(self.own_paths.iter()) {
            if !out.contains(&p.as_str()) {
                out.push(p.as_str());
            }
        }
        out
    }
}

/// Combined catalog for a specific game version.
#[derive(Debug, Clone)]
pub struct ModCatalog {
    pub version: String,
    pub cache_url: String,
    pub configuration: ModConfiguration,
    pub localizations: LocalizationsConfig,
}

impl ModCatalog {
    /// Builds a lookup map of item ID -> `&LocalizedItem`.
    pub fn localization_map(&self) -> HashMap<&str, &LocalizedItem> {
        let mut map = HashMap::new();
        if let Some(items) = &self.localizations.items {
            for item in &items.items {
                map.insert(item.name.as_str(), item);
            }
        }
        map
    }

    /// Flattens the `<Items>` tree into a list of `ModEntry` items.
    /// If `leaves_only` is true, only leaf mods (or items with own paths) are returned.
    pub fn flatten_mods(&self, leaves_only: bool) -> Vec<ModEntry> {
        let loc_map = self.localization_map();
        let mut out = Vec::new();
        if let Some(root_items) = &self.configuration.items {
            let mut cat_path = Vec::new();
            let mut dep_paths = Vec::new();
            for item in &root_items.items {
                collect_mods(item, &loc_map, &mut cat_path, &mut dep_paths, leaves_only, &mut out);
            }
        }
        out
    }

    /// Finds a mod by its exact internal ID (case-sensitive).
    pub fn find_mod(&self, id: &str) -> Option<ModEntry> {
        self.flatten_mods(false).into_iter().find(|m| m.id == id)
    }

    /// Resolves a mod file or patch relative path to its full HTTPS URL.
    pub fn resolve_file_url(&self, relative_path: &str) -> String {
        let base = self.cache_url.trim_end_matches('/');
        let rel = relative_path.replace('\\', "/");
        let rel = rel.trim_start_matches('/');
        format!("{}/{}/{}", base, self.version, rel)
    }

    /// Resolves a preview image path from `.Localizations` to its full HTTPS URL under `Shared/`.
    pub fn resolve_preview_url(&self, preview_path: &str) -> String {
        let base = self.cache_url.trim_end_matches('/');
        let rel = preview_path.replace('\\', "/");
        let rel = rel.trim_start_matches('/');
        format!("{}/Shared/{}", base, rel)
    }

    /// Converts a [`ModEntry`] into its machine-readable JSON representation.
    pub fn to_json_view(&self, entry: &ModEntry, lang: &str) -> ModJsonView {
        ModJsonView {
            id: entry.id.clone(),
            name: entry.display_name(lang).to_string(),
            category_path: entry.category_path.clone(),
            is_leaf: entry.is_leaf,
            own_paths: entry.own_paths.clone(),
            dependency_paths: entry.dependency_paths.clone(),
            own_urls: entry
                .own_paths
                .iter()
                .map(|p| self.resolve_file_url(p))
                .collect(),
            dependency_urls: entry
                .dependency_paths
                .iter()
                .map(|p| self.resolve_file_url(p))
                .collect(),
            patches: entry.patches.clone(),
            author: entry.author.clone(),
            url: entry.url.clone(),
        }
    }
}

/// Filter criteria for `list` and `extract-mo`.
#[derive(Debug, Clone, Default)]
pub struct ModFilter {
    /// Keep mods whose `category_path` starts with any of these slash-separated prefixes. Empty = all.
    pub categories: Vec<String>,
    /// Exclude mods whose `category_path` starts with any of these slash-separated prefixes.
    pub exclude_categories: Vec<String>,
    /// Exclude mods whose `id` matches any entry.
    pub exclude_ids: Vec<String>,
    /// Exclude mods whose `own_paths` contain any of these substrings.
    pub exclude_path_contains: Vec<String>,
}

impl ModFilter {
    /// Returns `true` if `entry` satisfies all include and exclude rules.
    pub fn matches(&self, entry: &ModEntry) -> bool {
        if !self.categories.is_empty()
            && !self
                .categories
                .iter()
                .any(|prefix| category_starts_with(&entry.category_path, prefix))
        {
            return false;
        }

        if self
            .exclude_categories
            .iter()
            .any(|prefix| category_starts_with(&entry.category_path, prefix))
        {
            return false;
        }

        if self.exclude_ids.iter().any(|id| id == &entry.id) {
            return false;
        }

        if !self.exclude_path_contains.is_empty() {
            for path in &entry.own_paths {
                let normalized = path.replace('\\', "/");
                if self
                    .exclude_path_contains
                    .iter()
                    .any(|sub| normalized.contains(sub.as_str()))
                {
                    return false;
                }
            }
        }

        true
    }
}

fn category_starts_with(category_path: &[String], prefix: &str) -> bool {
    let parts: Vec<&str> = prefix
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return true;
    }
    if category_path.len() < parts.len() {
        return false;
    }
    category_path
        .iter()
        .zip(parts.iter())
        .all(|(seg, p)| seg == p)
}

/// Machine-readable JSON representation of a mod entry (used by `list --json`).
#[derive(Debug, Clone, Serialize)]
pub struct ModJsonView {
    pub id: String,
    pub name: String,
    pub category_path: Vec<String>,
    pub is_leaf: bool,
    pub own_paths: Vec<String>,
    pub dependency_paths: Vec<String>,
    pub own_urls: Vec<String>,
    pub dependency_urls: Vec<String>,
    pub patches: Vec<String>,
    pub author: Option<String>,
    pub url: Option<String>,
}

fn collect_mods(
    item: &ModItem,
    loc_map: &HashMap<&str, &LocalizedItem>,
    cat_path: &mut Vec<String>,
    dep_paths: &mut Vec<String>,
    leaves_only: bool,
    out: &mut Vec<ModEntry>,
) {
    let children = item
        .items
        .as_ref()
        .map(|i| i.items.as_slice())
        .unwrap_or(&[]);
    let is_leaf = children.is_empty();

    let own_paths = item
        .paths
        .as_ref()
        .map(|p| p.paths.clone())
        .unwrap_or_default();
    let patches = item
        .patches
        .as_ref()
        .map(|p| p.patches.clone())
        .unwrap_or_default();

    if !leaves_only || is_leaf {
        let loc = loc_map.get(item.name.as_str()).copied();
        out.push(ModEntry {
            id: item.name.clone(),
            category_path: cat_path.clone(),
            is_leaf,
            kind: item.kind.clone(),
            own_paths: own_paths.clone(),
            dependency_paths: dep_paths.clone(),
            patches,
            author: loc.and_then(|l| l.author.clone()),
            preview: loc.and_then(|l| l.preview.clone()),
            movie: loc.and_then(|l| l.movie.clone()),
            url: loc.and_then(|l| l.url.clone()),
            localizations: loc
                .and_then(|l| l.localizations.as_ref())
                .map(|l| l.entries.clone())
                .unwrap_or_default(),
        });
    }

    if !is_leaf {
        let prev_dep_len = dep_paths.len();
        dep_paths.extend(own_paths);
        cat_path.push(item.name.clone());
        for child in children {
            collect_mods(child, loc_map, cat_path, dep_paths, leaves_only, out);
        }
        cat_path.pop();
        dep_paths.truncate(prev_dep_len);
    }
}
