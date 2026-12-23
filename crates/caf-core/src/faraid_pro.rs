//! Paid CAFaraid plans. Reads only the signed licence token, and works offline.
//!
//! One-time purchase (`lifetime`) is Keluarga. A dated subscription is Profesional.
//! Losing a plan locks the paid documents, never a saved case or a backup.

use crate::error::{CafError, ProError};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Paket {
    Gratis,
    Keluarga,
    Profesional,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Peringatan {
    /// Expired, still inside the grace period.
    MasaTenggang,
    Berakhir,
    /// Too long offline, or the clock went back.
    PerluDaring,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StatusPaket {
    pub paket: Paket,
    pub peringatan: Option<Peringatan>,
    pub berlaku_sampai: Option<String>,
    pub email: Option<String>,
    /// False when no account server is configured, so the UI offers no sign-in.
    pub layanan_ada: bool,
    #[ts(type = "number")]
    pub batas_kasus_gratis: i64,
}

#[cfg(feature = "mod-pro")]
mod lisensi {
    use super::*;
    use crate::billing::gate::{effective_state, require_pro};
    use crate::billing::state::{EffectiveState, EffectiveTier};

    const KODE_PRODUK: &str = "CAFARAID";

    fn kini() -> Result<u64, CafError> {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .map_err(|_| CafError::Pro(ProError::FeatureLocked))
    }

    fn dari(s: &EffectiveState) -> Paket {
        match (s.is_pro, s.billing_type.as_str()) {
            (false, _) => Paket::Gratis,
            (true, "lifetime") => Paket::Keluarga,
            (true, _) => Paket::Profesional,
        }
    }

    pub fn paket() -> Result<Paket, CafError> {
        require_pro(&crate::pro::get_pro_public_keys(), KODE_PRODUK, kini()?).map(|s| dari(&s))
    }

    pub fn status() -> Result<StatusPaket, CafError> {
        let s = effective_state(&crate::pro::get_pro_public_keys(), KODE_PRODUK, kini()?)?;
        let peringatan = match s.tier {
            EffectiveTier::ProGrace => Some(Peringatan::MasaTenggang),
            EffectiveTier::FreeNeedsOnlineCheck => Some(Peringatan::PerluDaring),
            EffectiveTier::Free if s.warning.is_some() => Some(Peringatan::Berakhir),
            _ => None,
        };
        Ok(StatusPaket {
            paket: dari(&s),
            peringatan,
            berlaku_sampai: s.expires_at,
            email: crate::billing::store::get_account_info()?.map(|(_, email, _)| email),
            layanan_ada: crate::pro::gcc_base_url().is_some(),
            batas_kasus_gratis: crate::kasus::batas_gratis(),
        })
    }
}

#[cfg(not(feature = "mod-pro"))]
mod lisensi {
    use super::*;
    pub fn paket() -> Result<Paket, CafError> {
        Err(CafError::Pro(ProError::FeatureLocked))
    }
    pub fn status() -> Result<StatusPaket, CafError> {
        Ok(StatusPaket {
            paket: Paket::Gratis,
            peringatan: None,
            berlaku_sampai: None,
            email: None,
            layanan_ada: false,
            batas_kasus_gratis: crate::kasus::batas_gratis(),
        })
    }
}

pub use lisensi::status;

/// Passes when the active plan is at least `minimal`.
pub fn wajib(minimal: Paket) -> Result<Paket, CafError> {
    let p = lisensi::paket()?;
    if p >= minimal {
        Ok(p)
    } else {
        Err(CafError::Pro(ProError::FeatureLocked))
    }
}

pub fn berhak() -> bool {
    wajib(Paket::Keluarga).is_ok()
}
