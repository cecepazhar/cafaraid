//! Browser bindings. Every function takes and returns JSON text or bytes.

#![forbid(unsafe_code)]

use faraid_core::json;
use wasm_bindgen::prelude::*;

fn galat(e: impl ToString) -> JsError {
    JsError::new(&e.to_string())
}

#[wasm_bindgen]
pub fn hitung(kasus: &str, profil: &str) -> Result<String, JsError> {
    json::hitung(kasus, profil).map_err(galat)
}

#[wasm_bindgen]
pub fn bandingkan(kasus: &str) -> Result<String, JsError> {
    json::bandingkan(kasus).map_err(galat)
}

#[wasm_bindgen]
pub fn pertanyaan_berikutnya(kasus: &str) -> Result<String, JsError> {
    json::pertanyaan_berikutnya(kasus).map_err(galat)
}

#[wasm_bindgen]
pub fn pertanyaan(kasus: &str, id: &str) -> Result<String, JsError> {
    json::pertanyaan(kasus, id).map_err(galat)
}

#[wasm_bindgen]
pub fn rencana(kasus: &str) -> Result<String, JsError> {
    json::rencana(kasus).map_err(galat)
}

#[wasm_bindgen]
pub fn ringkasan_harta(kasus: &str, profil: &str) -> Result<String, JsError> {
    json::ringkasan_harta(kasus, profil).map_err(galat)
}

#[wasm_bindgen]
pub fn kasus_baru() -> Result<String, JsError> {
    json::kasus_baru().map_err(galat)
}

#[wasm_bindgen]
pub fn aturan() -> Result<String, JsError> {
    json::aturan().map_err(galat)
}

#[wasm_bindgen]
pub fn menampilkan_draf() -> bool {
    faraid_core::menampilkan_draf()
}

/// `acak` holds 40 bytes from `crypto.getRandomValues`.
#[wasm_bindgen]
pub fn enkripsi_cadangan(cadangan: &str, sandi: &str, acak: &[u8]) -> Result<Vec<u8>, JsError> {
    let isi = serde_json::from_str(cadangan).map_err(galat)?;
    faraid_berkas::enkripsi(&isi, sandi, acak).map_err(galat)
}

#[wasm_bindgen]
pub fn dekripsi_cadangan(berkas: &[u8], sandi: &str) -> Result<String, JsError> {
    let isi = faraid_berkas::dekripsi(berkas, sandi).map_err(galat)?;
    serde_json::to_string(&isi).map_err(galat)
}
