use std::sync::Arc;
use std::time::Duration;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::{Request, Response};
use hyper::http::response::Parts;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor};
use once_cell::sync::Lazy;
use crate::model::AppContext;
use crate::model::route_rule::RouteRule;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

static INCOMING_CLIENT: Lazy<Client<HttpConnector, Incoming>> = Lazy::new(|| {
    Client::builder(TokioExecutor::new())
        .pool_max_idle_per_host(5)
        .pool_idle_timeout(Duration::from_secs(30))
        .build_http()
});
static FULL_BYTE_CLIENT: Lazy<Client<HttpConnector, Full<Bytes>>> = Lazy::new(|| {
    Client::builder(TokioExecutor::new())
        .pool_max_idle_per_host(5)
        .pool_idle_timeout(Duration::from_secs(30))
        .build_http()
});

pub async fn proxy(req: Request<Incoming>, app_context: Arc<AppContext>) -> Result<Response<Incoming>> {
    let original_path = req.uri().path();
    let original_host = req.uri().host().unwrap_or("");
    let original_port = req.uri().port_u16().unwrap_or(80);

    let rules = app_context.rules.load();
    let matched_rule = rules.iter().find(|rule| {
        let path_matched = original_path.starts_with(&rule.origin_url_pattern);
        let host_matched = rule.match_host(original_host, original_port);
        path_matched || host_matched
    });
    let uri = req.uri().to_string();

    let res = match matched_rule {
        Some(rule) => {
            if rule.open {
                let n_req = build_front_request(rule, req).await?;
                let n_uri = n_req.uri().to_string();
                tracing::info!(rule = %rule.name, path = uri, target = %n_uri, "matched rule");
                do_request_full_byte(n_req).await?
            } else {
                tracing::debug!(path = %req.uri(), "matched rule but front skip");
                do_request_incoming(req).await?
            }
        },
        None => {
            tracing::debug!(path = %req.uri(), "not match rule");
            do_request_incoming(req).await?
        }
    };
    Ok(res)
}

async fn build_front_request(rule: &RouteRule, mut req: Request<Incoming>) -> Result<Request<Full<Bytes>>> {
    let host = &rule.forward_host;
    let port = &rule.forward_port;
    let full_path = get_path_with_query(&req);
    let uri = format!("http://{}:{}{}", host, port, full_path.strip_prefix(rule.origin_url_pattern.as_str()).unwrap_or(full_path.as_str()));
    let body_bytes = req.body_mut().collect().await?.to_bytes();
    let mut n_req = Request::builder()
        .method(req.method())
        .uri(uri.clone())
        .body(Full::new(body_bytes))
        // .body(*req.body())
        .unwrap();
    let new_headers = n_req.headers_mut();
    for (k, v) in req.headers() {
        if k == hyper::header::HOST {
            new_headers.insert(k, format!("{}:{}", host, port).parse().unwrap());
        } else {
            new_headers.insert(k, v.clone());
        }
    }
    Ok(n_req)
}

async fn do_request_incoming(req: Request<Incoming>) -> Result<Response<Incoming>> {
    Ok(INCOMING_CLIENT.request(req).await?)
}

async fn do_request_full_byte(req: Request<Full<Bytes>>) -> Result<Response<Incoming>> {
    Ok(FULL_BYTE_CLIENT.request(req).await?)
}

// async fn do_request<B>(mut req: Request<EitherBody>) -> Result<Response<Incoming>>
// where B: http_body::Body + Send + 'static,
//     B::Data: Into<hyper::body::Bytes> + Send,
//     B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,{
    // let host = req.uri().host().or_else(|| {
    //     req.headers().get(hyper::header::HOST).map(|h| h.to_str().unwrap_or(""))
    // }).unwrap_or("");
    // let port = req.uri().port_u16().unwrap_or(80);
    //
    // let addr = format!("{}:{}", host, port);
    // let stream = TcpStream::connect(addr).await?;
    // let io = TokioIo::new(stream);
    //
    // let (mut sender, conn) = hyper::client::conn::http1::handshake(io).await?;
    // tokio::task::spawn(async move {
    //     if let Err(err) = conn.await {
    //         println!("Connection failed: {:?}", err);
    //     }
    // });
    // let res = sender.send_request(req).await?;
    // Ok(res)
// }

fn print_request(req: &Request<Incoming>, body: &Bytes) {
    println!("{} {}", req.method(), req.uri());
    println!("Headers:");
    for (k, v) in req.headers().iter() {
        println!("  {}: {:?}", k, v);
    }

    println!("Body ({} bytes):", body.len());
    if let Ok(s) = std::str::from_utf8(body) {
        println!("{}", s);
    } else {
        println!("{:?}", body);
    }
}

fn print_response(parts: &Parts, body: &Bytes) {
    println!("=== Response ===");

    println!("Status: {}", parts.status);

    println!("Headers:");
    for (k, v) in parts.headers.iter() {
        println!("  {}: {:?}", k, v);
    }

    println!("Body ({} bytes):", body.len());
    if let Ok(s) = std::str::from_utf8(body) {
        println!("{}", s);
    } else {
        println!("{:?}", body);
    }

    println!("=========================");
}

fn get_path_with_query(req: &Request<Incoming>) -> String {
    match req.uri().query() {
        None => {
            req.uri().path().to_string()
        }
        Some(query) => {
            format!("{}?{}", req.uri().path(), query)
        }
    }
}