use std::{env, fs, io, path::PathBuf};

fn token(name: &str) -> io::Result<String> {
    env::var(name)
        .map_err(|_| io::Error::other(format!("Set {name} before starting the local server")))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let host = token("EBBSTREET_HOST_TOKEN")?;
    let planner = token("EBBSTREET_PLANNER_TOKEN")?;
    let path = env::var_os("EBBSTREET_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("saves/coop.sqlite3"));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let router = ebbstreet_server::app(&path, &host, &planner)?;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 8787)).await?;
    eprintln!("Bellwether Cut listening on http://127.0.0.1:8787");
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
}
