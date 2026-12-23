//! Feature-level Pro access guards.

use super::state::{EffectiveState, EffectiveTier, compute_effective_state};
use super::store;
use super::token::verify_and_parse_token;
use crate::error::{CafError, ProError};

/// The plan this device may use right now, computed offline from the signed token.
pub fn effective_state(
    public_keys: &[(String, String)],
    product_code: &str,
    now_unix: u64,
) -> Result<EffectiveState, CafError> {
    let device_id = store::get_device_id()?.unwrap_or_else(|| "default_dev".to_string());
    let token = store::get_cached_token()?
        .and_then(|t| verify_and_parse_token(&t, public_keys, product_code, &device_id).ok());
    Ok(compute_effective_state(
        token.as_ref(),
        store::get_last_verified_at()?,
        store::get_max_seen_time()?,
        now_unix,
    ))
}

/// Checks if the current cached billing state grants access to a Pro feature.
/// Returns Ok(EffectiveState) if Pro or ProGrace, otherwise returns Err(ProError::FeatureLocked).
pub fn require_pro(
    public_keys: &[(String, String)],
    product_code: &str,
    now_unix: u64,
) -> Result<EffectiveState, CafError> {
    let effective = effective_state(public_keys, product_code, now_unix)?;

    if effective.is_pro
        && (effective.tier == EffectiveTier::Pro || effective.tier == EffectiveTier::ProGrace)
    {
        Ok(effective)
    } else {
        Err(CafError::Pro(ProError::FeatureLocked))
    }
}
