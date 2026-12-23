//! Entitlement for the paid CAFaraid features. Reads only the signed licence token.

use crate::error::{CafError, ProError};

#[cfg(feature = "mod-pro")]
pub fn wajib_pro() -> Result<(), CafError> {
    const KODE_PRODUK: &str = "CAFARAID";
    let kini = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| CafError::Pro(ProError::FeatureLocked))?
        .as_secs();
    crate::billing::gate::require_pro(&crate::pro::get_pro_public_keys(), KODE_PRODUK, kini)
        .map(|_| ())
}

#[cfg(not(feature = "mod-pro"))]
pub fn wajib_pro() -> Result<(), CafError> {
    Err(CafError::Pro(ProError::FeatureLocked))
}

pub fn berhak() -> bool {
    wajib_pro().is_ok()
}
