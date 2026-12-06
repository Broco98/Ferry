use std::{path::PathBuf, sync::Arc};

use sqlx::PgPool;
use url::Url;

use crate::clock::Clock;

pub struct Config {
    pub pool: PgPool,
    pub clock: Arc<dyn Clock>,
    pub owner_password: String,
    pub blog_name: String,
    pub blog_description: String,
    pub blog_tagline: String,
    pub threads_url: String,
    pub github_url: String,
    pub public_url: Url,
    pub media_dir: PathBuf,
    pub admin_dir: PathBuf,
    pub link_preview: LinkPreviewConfig,
}

#[derive(Debug, Clone, Default)]
pub struct LinkPreviewConfig {
    pub allowed_private_literal_addrs: Vec<std::net::SocketAddr>,
}
