use axum::http::{Extensions, HeaderMap, StatusCode, Version, header};
use tower_http::compression::{
    CompressionLayer,
    predicate::{DefaultPredicate, Predicate, SizeAbove},
};

pub fn with_response_compression<S>(router: axum::Router<S>) -> axum::Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let layer = CompressionLayer::new().no_deflate();
    #[cfg(not(feature = "compression-br"))]
    let layer = layer.no_br();
    router.layer(
        layer.compress_when(
            DefaultPredicate::new()
                .and(SizeAbove::new(1024))
                .and(headers_allow_compression),
        ),
    )
}

fn headers_allow_compression(
    _: StatusCode,
    _: Version,
    headers: &HeaderMap,
    _: &Extensions,
) -> bool {
    if [
        header::CONTENT_TYPE,
        header::CONTENT_DISPOSITION,
        header::CACHE_CONTROL,
    ]
    .iter()
    .any(|name| {
        headers
            .get_all(name)
            .iter()
            .any(|value| value.to_str().is_err())
    }) {
        return false;
    }
    let media_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::trim);
    if media_type.is_some_and(|value| {
        value.eq_ignore_ascii_case("application/zip")
            || value.eq_ignore_ascii_case("application/octet-stream")
    }) {
        return false;
    }
    if headers
        .get_all(header::CONTENT_DISPOSITION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .any(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|token| token.trim().eq_ignore_ascii_case("attachment"))
        })
    {
        return false;
    }
    !headers
        .get_all(header::CACHE_CONTROL)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|directive| {
            directive
                .split('=')
                .next()
                .is_some_and(|token| token.trim().eq_ignore_ascii_case("no-transform"))
        })
}
