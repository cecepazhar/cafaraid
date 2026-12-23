//! JSON in, JSON out. The app and the browser both call these, so their output is byte-identical.

use crate::harta::{HasilHarta, hitung_harta};
use crate::model::{Kasus, Pertanyaan, Profil};
use crate::telusur::Telusur;
use serde::Serialize;
use serde::de::DeserializeOwned;

fn baca<T: DeserializeOwned>(teks: &str) -> Result<T, String> {
    serde_json::from_str(teks).map_err(|e| format!("Data tidak sah: {e}"))
}

fn tulis<T: Serialize>(nilai: &T) -> Result<String, String> {
    serde_json::to_string(nilai).map_err(|e| e.to_string())
}

fn baca_nama<T: DeserializeOwned>(nama: &str) -> Result<T, String> {
    serde_json::from_value(serde_json::Value::String(nama.into()))
        .map_err(|_| format!("Nama tidak dikenal: {nama}"))
}

pub fn hitung(kasus: &str, profil: &str) -> Result<String, String> {
    tulis(&crate::hitung(
        &baca::<Kasus>(kasus)?,
        baca_nama::<Profil>(profil)?,
    ))
}

pub fn bandingkan(kasus: &str) -> Result<String, String> {
    tulis(&crate::bandingkan(&baca::<Kasus>(kasus)?))
}

/// `null` when nothing is left to ask.
pub fn pertanyaan_berikutnya(kasus: &str) -> Result<String, String> {
    tulis(&crate::pertanyaan_berikutnya(&baca::<Kasus>(kasus)?))
}

pub fn pertanyaan(kasus: &str, id: &str) -> Result<String, String> {
    tulis(&crate::tanya::pertanyaan(
        &baca::<Kasus>(kasus)?,
        baca_nama::<Pertanyaan>(id)?,
    ))
}

pub fn rencana(kasus: &str) -> Result<String, String> {
    tulis(&crate::tanya::rencana(&baca::<Kasus>(kasus)?))
}

pub fn kasus_baru() -> Result<String, String> {
    tulis(&Kasus::default())
}

pub fn aturan() -> Result<String, String> {
    tulis(&crate::aturan::ATURAN)
}

/// Estate summary while the user is still typing, for the one-third limit on the will screen.
/// `null` when it cannot be shown: draft rules hidden, invalid input, or debts above the estate.
pub fn ringkasan_harta(kasus: &str, profil: &str) -> Result<String, String> {
    let kasus = baca::<Kasus>(kasus)?;
    let profil = baca_nama::<Profil>(profil)?;
    let boleh = crate::menampilkan_draf()
        || crate::aturan::ATURAN
            .iter()
            .filter(|a| a.id.starts_with("E-"))
            .all(|a| crate::aturan::status(a.id, profil) == crate::StatusReview::Disetujui);
    let ringkasan = match hitung_harta(&kasus.harta, profil, &mut Telusur::default()) {
        Ok(HasilHarta::Siap(r)) if boleh => Some(r),
        _ => None,
    };
    tulis(&ringkasan)
}
