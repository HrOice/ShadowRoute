mod service;
mod model;
mod repo;
mod env;

use std::io::Error;
use std::net::SocketAddr;
use std::sync::Arc;
use arc_swap::ArcSwap;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{EnvFilter, FmtSubscriber};
use service::http_service::proxy;
use crate::model::AppContext;
use crate::repo::rule_repo::{JsonFileRuleRepo, RuleRepo};
use crate::service::rule_service::RuleService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let app = init_app()?;

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    init_tracing();

    let listener = TcpListener::bind(addr).await?;

    loop {
        let (tcp, _) = listener.accept().await?;
        // Use an adapter to access something implementing `tokio::io` traits as if they implement
        // `hyper::rt` IO traits.
        let io = TokioIo::new(tcp);
        let context_for_thread = Arc::clone(&app);
        // Spawn a tokio task to serve multiple connections concurrently
        tokio::task::spawn(async move {
            // Finally, we bind the incoming connection to our `hello` service
            if let Err(err) = http1::Builder::new()
                // `service_fn` converts our function in a `Service`
                .serve_connection(io, service_fn(|req| {
                    proxy(req, context_for_thread.clone())
                }))
                .await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}

fn init_app() -> Result<Arc<AppContext>, Error> {
    let mut env_pool = env::EnvPool::new("env.json");
    env_pool.load_all()?;

    let env_pool = Arc::new(env_pool);

    let repo = JsonFileRuleRepo::new();
    let rule_service = RuleService::new(repo);
    let rules = rule_service.parse_env(env_pool.clone());
    let app = Arc::new(AppContext {
        env_pool: ArcSwap::from(env_pool),
        rule_service: Arc::new(rule_service),
        rules: ArcSwap::from(Arc::new(rules)),
    });

    Ok(app)
}
pub fn init_tracing() {
    // Subscriber 配置
    let subscriber = FmtSubscriber::builder()
        .with_env_filter(EnvFilter::new("info"))
        .with_thread_ids(true)
        .with_thread_names(true)
        .finish();

    tracing::subscriber::set_global_default(subscriber).unwrap();
    info!("Proxy server started on port {}", 8080);
}