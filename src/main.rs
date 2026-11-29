use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    ferry::cli::run(ferry::cli::Cli::parse()).await
}
