use thiserror::Error;

/// Errors returned by the Most Korabli mod fetcher.
#[derive(Debug, Error)]
pub enum FetchError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("XML deserialization failed: {0}")]
    Xml(#[from] quick_xml::DeError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("no available remote cache configuration found in most_configuration.xml")]
    NoAvailableCache,

    #[error("mod version '{0}' not found in .Configurations")]
    VersionNotFound(String),

    #[error("mod '{0}' not found in configuration")]
    ModNotFound(String),
}

pub type Result<T> = std::result::Result<T, FetchError>;
