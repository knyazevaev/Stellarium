//! Axiom-derived ad-blocking foundation.
//!
//! The domain resolver is shared with Brave's `adblock` engine. Request
//! interception is intentionally not enabled until the WebView2 integration
//! and locally bundled filter-list licensing are in place.
pub mod domain;

/// Install the resolver before constructing any adblock engine.
pub fn initialize() {
    domain::install();
}
