//! Presets allow configuring an endpoint quickly with a chosen set of defaults.
//!
//! # Example
//!
//! ```no_run
//! # #[cfg(with_crypto_provider)]
//! # {
//! # async fn wrapper() -> n0_error::Result {
//! use iroh::{Endpoint, RelayMode, Watcher, endpoint::presets};
//!
//! let endpoint = Endpoint::builder(presets::N0).bind().await?;
//! # let _ = endpoint;
//! # Ok(())
//! # }
//! # }
//! ```

use crate::endpoint::Builder;

/// A reusable bundle of endpoint [`Builder`] configuration.
pub trait Preset {
    /// Applies the configuration to the passed in [`Builder`].
    fn apply(self, builder: Builder) -> Builder;
}

/// An empty preset that doesn't set anything on the builder.
///
/// This doesn't set mandatory builder options, so using this in
/// `Endpoint::bind(presets::Empty)` will always fail.
///
/// However, it can be useful, if you want control over all mandatory options
/// yourself, by using `Endpoint::builder(presets::Empty)`.
///
/// If you prefer a minimal version that is guaranteed to work, see the
/// [`Minimal`] preset.
#[derive(Debug, Copy, Clone, Default)]
pub struct Empty;

impl Preset for Empty {
    fn apply(self, builder: Builder) -> Builder {
        builder
    }
}

/// A preset that is almost empty, besides setting mandatory options.
///
/// At the moment the only mandatory option to set on the endpoint builder is
/// [`Builder::crypto_provider`]. This preset makes a choice for that based on
/// the current set of enabled features in iroh, which is why it's only available
/// with the `tls-ring` or `tls-aws-lc-rs` feature flag.
///
/// It uses [aws-lc-rs], or [ring] with the `tls-ring-ml-kem` feature, for the
/// post-quantum hybrid key exchange `X25519MLKEM768`: peer connections negotiate only
/// that group ([`crate::tls::pq_only_provider`]), while infrastructure connections
/// (relays, DNS, pkarr) prefer it and fall back to X25519
/// ([`crate::tls::pq_preferred_provider`]). With `tls-ring` alone, which has no
/// ML-KEM, [`Builder::bind`] fails with
/// [`BindError::PostQuantumUnavailable`](crate::endpoint::BindError::PostQuantumUnavailable)
/// instead of negotiating X25519.
///
/// [ring]: rustls::crypto::ring::default_provider
/// [aws-lc-rs]: rustls::crypto::aws_lc_rs::default_provider
#[cfg(with_crypto_provider)]
#[derive(Debug, Copy, Clone, Default)]
pub struct Minimal;

#[cfg(with_crypto_provider)]
impl Preset for Minimal {
    fn apply(self, mut builder: Builder) -> Builder {
        use std::sync::Arc;

        // Both providers offer the hybrid with aws-lc-rs, or with ring when
        // `tls-ring-ml-kem` adds ML-KEM to it.
        #[cfg(any(feature = "tls-aws-lc-rs", feature = "tls-ring-ml-kem"))]
        {
            builder = builder
                .crypto_provider(Arc::new(crate::tls::pq_only_provider()))
                .infrastructure_crypto_provider(Arc::new(crate::tls::pq_preferred_provider()));
        }

        #[cfg(all(
            feature = "tls-ring",
            not(feature = "tls-ring-ml-kem"),
            not(feature = "tls-aws-lc-rs")
        ))]
        {
            // Plain ring cannot offer the hybrid. Keep the provider so the endpoint is
            // complete, but refuse to bind rather than quietly use X25519.
            builder = builder.crypto_provider(Arc::new(rustls::crypto::ring::default_provider()));
            builder.post_quantum_unavailable = true;
        }

        builder
    }
}

/// Configures the endpoint to use the n0 defaults
///
/// Currently this consists of
/// - the DNS Address Lookup service.
/// - the default relay servers provided by Number 0.
/// - setting the peer and infrastructure [`rustls::crypto::CryptoProvider`]s, see [`Minimal`].
///
/// Due to the last point, this preset is only available with the `tls-ring` or
/// `tls-aws-lc-rs` feature enabled.
/// If you want to set your own crypto provider, we recommend copying the
/// implementation of this preset into your own and setting the appropriate crypto
/// provider there.
///
/// The default address lookup service publishes to and resolves from the
/// n0.computer dns server `iroh.link`.
///
/// This is equivalent to adding a [`crate::address_lookup::PkarrPublisher`],
/// a [`crate::address_lookup::PkarrResolver`], and (outside browsers) a
/// [`crate::address_lookup::DnsAddressLookup`], all configured to use the
/// n0.computer dns server.
///
/// This will by default use [`N0_DNS_PKARR_RELAY_PROD`].
/// When in tests, or when the `test-utils` feature is enabled, this will use the
/// [`N0_DNS_PKARR_RELAY_STAGING`].
///
/// [ring]: rustls::crypto::ring::default_provider
/// [aws-lc-rs]: rustls::crypto::aws_lc_rs::default_provider
/// [`N0_DNS_PKARR_RELAY_PROD`]: crate::address_lookup::N0_DNS_PKARR_RELAY_PROD
/// [`N0_DNS_PKARR_RELAY_STAGING`]: crate::address_lookup::N0_DNS_PKARR_RELAY_STAGING
#[cfg(with_crypto_provider)]
#[derive(Debug, Copy, Clone, Default)]
pub struct N0;

#[cfg(with_crypto_provider)]
impl Preset for N0 {
    fn apply(self, mut builder: Builder) -> Builder {
        use crate::{
            address_lookup::{PkarrPublisher, PkarrResolver},
            endpoint::default_relay_mode,
        };

        builder = Minimal.apply(builder);

        builder = builder.address_lookup(PkarrPublisher::n0_dns());

        // Resolve using HTTPS requests to our DNS server's /pkarr path.
        builder = builder.address_lookup(PkarrResolver::n0_dns());

        // Additionally resolve using DNS queries outside browsers.
        #[cfg(not(wasm_browser))]
        {
            builder = builder.address_lookup(crate::address_lookup::DnsAddressLookup::n0_dns());
        }

        builder = builder.relay_mode(default_relay_mode());

        builder
    }
}

/// Configures the endpoint to use the n0 defaults, but with relay mode disabled.
///
/// Currently this consists of
/// - setting `RelayMode::Disabled`
/// - the DNS Address Lookup service, that publishes IP addresses rather than
///   relay urls.
/// - setting the peer and infrastructure [`rustls::crypto::CryptoProvider`]s, see [`Minimal`].
///
/// Due to the last point, this preset is only available with the `tls-ring` or
/// `tls-aws-lc-rs` feature enabled.
/// If you want to set your own crypto provider, we recommend copying the
/// implementation of this preset into your own and setting the appropriate crypto
/// provider there.
///
/// The default address lookup service publishes to and resolves from the
/// n0.computer dns server `iroh.link`.
///
/// This is equivalent to adding a [`crate::address_lookup::PkarrPublisher`],
/// a [`crate::address_lookup::PkarrResolver`], and (outside browsers) a
/// [`crate::address_lookup::DnsAddressLookup`], all configured to use the
/// n0.computer dns server.
///
/// This will by default use [`N0_DNS_PKARR_RELAY_PROD`].
/// When in tests, or when the `test-utils` feature is enabled, this will use the
/// [`N0_DNS_PKARR_RELAY_STAGING`].
///
/// [ring]: rustls::crypto::ring::default_provider
/// [aws-lc-rs]: rustls::crypto::aws_lc_rs::default_provider
/// [`N0_DNS_PKARR_RELAY_PROD`]: crate::address_lookup::N0_DNS_PKARR_RELAY_PROD
/// [`N0_DNS_PKARR_RELAY_STAGING`]: crate::address_lookup::N0_DNS_PKARR_RELAY_STAGING
#[cfg(with_crypto_provider)]
#[derive(Debug, Copy, Clone, Default)]
pub struct N0DisableRelay;

#[cfg(with_crypto_provider)]
impl Preset for N0DisableRelay {
    fn apply(self, builder: Builder) -> Builder {
        use crate::RelayMode;

        N0.apply(builder).relay_mode(RelayMode::Disabled)
    }
}

#[cfg(all(
    test,
    feature = "tls-ring",
    not(feature = "tls-ring-ml-kem"),
    not(feature = "tls-aws-lc-rs")
))]
mod tests {
    use crate::endpoint::{BindError, Endpoint, presets};

    /// Ring without `tls-ring-ml-kem` has no ML-KEM, so a preset must refuse to bind rather
    /// than negotiate X25519.
    #[tokio::test]
    async fn presets_refuse_to_bind_without_post_quantum_support() {
        let err = Endpoint::bind(presets::Minimal)
            .await
            .expect_err("ring cannot satisfy the post-quantum peer policy");
        assert!(
            matches!(err, BindError::PostQuantumUnavailable { .. }),
            "{err:?}"
        );
    }

    /// The documented escape hatch: an explicit provider after a preset overrides the preset's.
    #[tokio::test]
    async fn explicit_provider_after_a_preset_binds() {
        let ep = Endpoint::builder(presets::Minimal)
            .crypto_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
            .bind()
            .await
            .expect("an explicit provider replaces the preset's");
        ep.close().await;
    }
}
