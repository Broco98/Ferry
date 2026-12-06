pub mod clock;
pub mod config;
pub mod content;
pub mod error;
mod models;
mod repositories;
mod routes;
mod services;
mod storage;
mod templates;
#[doc(hidden)]
pub mod test_support;

use std::sync::Arc;

use axum::Router;
use sqlx::migrate::Migrator;

pub use config::Config;
pub use models::BlogProfile;

pub static MIGRATOR: Migrator = sqlx::migrate!();

pub async fn app(config: Config) -> anyhow::Result<Router> {
    MIGRATOR.run(&config.pool).await?;
    let profile = BlogProfile {
        name: config.blog_name,
        description: config.blog_description,
    };
    let blog = services::blogs::prepare(
        &config.pool,
        config.clock.as_ref(),
        &profile,
        &config.owner_password,
    )
    .await?;
    let state = routes::AppState {
        pool: config.pool,
        clock: config.clock,
        blog,
        secure_cookies: config.public_url.scheme() == "https",
        login_attempts: Default::default(),
        storage: storage::Storage::on_disk(config.media_dir),
        link_previews: Arc::new(services::link_previews::LinkPreviewer::new(
            &config.link_preview,
        )?),
    };
    Ok(routes::router(state, &config.admin_dir))
}
