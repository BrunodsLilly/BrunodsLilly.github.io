//! A local preview. It builds the site again for every page that is opened, so
//! an edit shows on reload, and serves the same files that will be published.

use std::{
    io,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use axum::{
    Router,
    extract::{Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use ports::driving::{AppError, BuildSite};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

/// Serves the site on this computer only, until the program is stopped. `ready`
/// gets the address once it answers.
pub fn serve(
    build: Arc<dyn BuildSite>,
    folder: PathBuf,
    port: u16,
    ready: impl FnOnce(SocketAddr),
) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
        ready(listener.local_addr()?);
        axum::serve(listener, router(build, folder)).await
    })
}

/// One build at a time: two would write to the same folder.
type Build = Arc<Mutex<Arc<dyn BuildSite>>>;

pub fn router(build: Arc<dyn BuildSite>, folder: PathBuf) -> Router {
    let build: Build = Arc::new(Mutex::new(build));
    Router::new()
        .fallback_service(ServeDir::new(folder))
        .layer(middleware::from_fn_with_state(build, rebuild))
}

async fn rebuild(State(build): State<Build>, request: Request, next: Next) -> Response {
    let built = tokio::task::spawn_blocking(move || {
        let build = build.lock().unwrap_or_else(PoisonError::into_inner);
        build.build()
    });
    match built.await {
        Ok(Ok(_)) => next.run(request).await,
        Ok(Err(error)) => (status(&error), error.to_string()).into_response(),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response(),
    }
}

fn status(error: &AppError) -> StatusCode {
    match error {
        AppError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
        AppError::Unreadable(_) | AppError::Write(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use fakes::{FixedContent, MemoryWriter, PlainRenderer, content};
    use tower::ServiceExt;
    use usecases::Builder;

    use super::*;

    fn open(
        content: domain::Content,
        folder: &std::path::Path,
        path: &str,
    ) -> (StatusCode, String) {
        let build = Arc::new(Builder {
            source: Arc::new(FixedContent(content)),
            renderer: Arc::new(PlainRenderer),
            writer: Arc::new(MemoryWriter::default()),
        });
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let request = Request::get(path).body(Body::empty()).unwrap();
            let router = router(build, folder.to_owned());
            let response = router.oneshot(request).await.unwrap();
            let status = response.status();
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            (status, String::from_utf8(body.to_vec()).unwrap())
        })
    }

    #[test]
    fn it_serves_the_folder() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("about")).unwrap();
        std::fs::write(folder.path().join("about/index.html"), "hello").unwrap();
        let (status, body) = open(content(), folder.path(), "/about/");
        assert_eq!((status, &*body), (StatusCode::OK, "hello"));
        let (status, _) = open(content(), folder.path(), "/nothing/");
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn a_problem_in_the_content_is_shown_instead_of_the_page() {
        let folder = tempfile::tempdir().unwrap();
        let mut content = content();
        content.posts[0].draft = true;
        let (status, body) = open(content, folder.path(), "/");
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(body.contains("post first-post: is a draft"), "{body}");
    }
}
