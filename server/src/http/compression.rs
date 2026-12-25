use axum::http::{header, Extensions, HeaderMap, StatusCode, Version};
use tower_http::compression::predicate::{And, Predicate, SizeAbove};
use tower_http::compression::CompressionLayer;
use tower_http::CompressionLevel;

const MIN_COMPRESSED_BYTES: u64 = 1024;
const COMPRESSED_TYPES: [&str; 2] = ["application/json", "image/svg+xml"];

type IsCompressible = fn(StatusCode, Version, &HeaderMap, &Extensions) -> bool;

fn is_compressible(_: StatusCode, _: Version, headers: &HeaderMap, _: &Extensions) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|content_type| COMPRESSED_TYPES.iter().any(|compressed| content_type.starts_with(compressed)))
}

pub fn text_responses() -> CompressionLayer<And<SizeAbove, IsCompressible>> {
    CompressionLayer::new()
        .quality(CompressionLevel::Fastest)
        .compress_when(SizeAbove::new(MIN_COMPRESSED_BYTES).and(is_compressible as IsCompressible))
}
