//! AI help from three sources: our gateway (credits), the user's own provider, or a model on this
//! computer. `faraid-ai` decides what may be sent and which answers are accepted. This module only
//! carries text, and every call needs the text the user has just seen.

use crate::db;
use crate::error::{CafError, DbError, HttpError, ValidationError};
use crate::http::{HttpClient, HttpRequest, HttpResponse};
use faraid_ai::jelaskan::Penjelasan;
use faraid_ai::{TUGAS_CERITA, TUGAS_JELASKAN, cerita::Terisi, samaran::samarkan};
use faraid_core::Kasus;
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;

const KUNCI_ATUR: &str = "faraid.ai";
/// The user's own provider key. Kept in the encrypted database and never sent to the interface.
const KUNCI_BYOK: &str = "faraid.ai.kunci";
const PRODUK: &str = "CAFARAID";
/// The gateway tries two models, 30 seconds each.
const BATAS_DETIK: u64 = 75;
const MAKS_BALASAN: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sumber {
    Gateway,
    Byok,
    Lokal,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Tujuan {
    pub alamat: String,
    pub model: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pengaturan {
    pub sumber: Option<Sumber>,
    /// The user stated they are 18 or older.
    pub dewasa: bool,
    pub byok: Tujuan,
    pub lokal: Tujuan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusAi {
    pub pengaturan: Pengaturan,
    pub gateway_ada: bool,
    pub kunci_ada: bool,
    /// What the user still has to do. `None` means ready.
    pub kurang: Option<String>,
}

/// Exactly what will be sent, and where, for the consent screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Siap {
    pub teks: String,
    pub kepada: String,
    pub kredit_tertinggi: Option<i64>,
    pub saldo: Option<i64>,
    /// Mask labels and the original names. Stays on this device.
    pub nama: Vec<(String, String)>,
}

fn galat_db(e: impl ToString) -> CafError {
    CafError::Db(DbError::Generic(e.to_string()))
}

fn pesan(e: impl ToString) -> CafError {
    CafError::Validation(ValidationError::Generic(e.to_string()))
}

fn baca(kunci: &str) -> Result<Option<String>, CafError> {
    db::open()?
        .query_row("SELECT value FROM app_kv WHERE key = ?1", [kunci], |r| {
            r.get(0)
        })
        .optional()
        .map_err(galat_db)
}

fn tulis(kunci: &str, isi: &str) -> Result<(), CafError> {
    db::open()?
        .execute(
            "INSERT OR REPLACE INTO app_kv (key, value) VALUES (?1, ?2)",
            [kunci, isi],
        )
        .map(|_| ())
        .map_err(galat_db)
}

fn pengaturan() -> Result<Pengaturan, CafError> {
    baca(KUNCI_ATUR)?.map_or_else(
        || Ok(Pengaturan::default()),
        |s| serde_json::from_str(&s).map_err(galat_db),
    )
}

/// `[endpoints] hosted_ai_url`. Debug builds also read `ai_url.txt` in the data folder, for tests.
fn gateway() -> Option<String> {
    let mut alamat = crate::generated::endpoints::HOSTED_AI_URL.to_string();
    if cfg!(debug_assertions)
        && let Some(s) = crate::paths::data_dir()
            .ok()
            .and_then(|d| std::fs::read_to_string(d.join("ai_url.txt")).ok())
    {
        alamat = s;
    }
    Some(alamat.trim().trim_end_matches('/').to_string()).filter(|s| !s.is_empty())
}

fn lokal(alamat: &str) -> bool {
    HttpClient::extract_host(alamat)
        .is_ok_and(|h| matches!(h.as_str(), "localhost" | "127.0.0.1" | "::1" | "[::1]"))
}

fn kurang(p: &Pengaturan, kunci_ada: bool) -> Result<Option<String>, CafError> {
    let lengkap = |t: &Tujuan| !t.alamat.is_empty() && !t.model.is_empty();
    let teks = match p.sumber {
        None => "Pilih sumber AI di Pengaturan.",
        Some(Sumber::Gateway) if gateway().is_none() => "Kredit AI belum tersedia.",
        Some(Sumber::Gateway) if crate::billing::store::get_cached_token()?.is_none() => {
            "Masuk ke akun Anda dulu di Pengaturan, bagian Paket."
        }
        Some(Sumber::Byok) if !lengkap(&p.byok) || !kunci_ada => {
            "Lengkapi alamat, model, dan kunci penyedia AI Anda di Pengaturan."
        }
        Some(Sumber::Lokal) if !lengkap(&p.lokal) => {
            "Lengkapi alamat dan model AI lokal di Pengaturan."
        }
        _ => return Ok(None),
    };
    Ok(Some(teks.to_owned()))
}

pub fn status() -> Result<StatusAi, CafError> {
    let pengaturan = pengaturan()?;
    let kunci_ada = baca(KUNCI_BYOK)?.is_some();
    Ok(StatusAi {
        kurang: kurang(&pengaturan, kunci_ada)?,
        pengaturan,
        gateway_ada: gateway().is_some(),
        kunci_ada,
    })
}

/// Saves the settings. `kunci`: `None` keeps the stored key, an empty text removes it.
pub fn atur(mut p: Pengaturan, kunci: Option<String>) -> Result<StatusAi, CafError> {
    for t in [&mut p.byok, &mut p.lokal] {
        t.alamat = t.alamat.trim().trim_end_matches('/').to_string();
        t.model = t.model.trim().to_string();
    }
    if !p.byok.alamat.is_empty() && !p.byok.alamat.starts_with("https://") {
        return Err(pesan("Alamat penyedia AI harus diawali https://"));
    }
    if !p.lokal.alamat.is_empty() && !lokal(&p.lokal.alamat) {
        return Err(pesan(
            "Alamat AI lokal harus di komputer ini, misalnya http://localhost:11434/v1",
        ));
    }
    // A key belongs to one address. It must never travel to another one.
    let pindah = pengaturan()?.byok.alamat != p.byok.alamat;
    let kunci = kunci.map(|k| k.trim().to_string());
    match kunci {
        Some(k) if !k.is_empty() => tulis(KUNCI_BYOK, &k)?,
        None if !pindah => {}
        _ => {
            db::open()?
                .execute("DELETE FROM app_kv WHERE key = ?1", [KUNCI_BYOK])
                .map_err(galat_db)?;
        }
    }
    tulis(KUNCI_ATUR, &serde_json::to_string(&p).map_err(galat_db)?)?;
    status()
}

struct Saluran {
    dasar: String,
    model: Option<String>,
    kepala: HashMap<String, String>,
    kepada: String,
}

fn saluran() -> Result<Saluran, CafError> {
    let s = status()?;
    if let Some(k) = s.kurang {
        return Err(pesan(k));
    }
    let p = s.pengaturan;
    let mut kepala = HashMap::from([("Content-Type".into(), "application/json".into())]);
    let (dasar, model, kepada) = match p.sumber {
        Some(Sumber::Gateway) => {
            let token = crate::billing::store::get_cached_token()?.unwrap_or_default();
            kepala.insert("Authorization".into(), format!("Bearer {token}"));
            kepala.insert("X-CA-Produk".into(), PRODUK.into());
            if p.dewasa {
                kepala.insert("X-CA-Dewasa".into(), "ya".into());
            }
            (
                gateway().unwrap_or_default(),
                None,
                "server AI CAFaraid".into(),
            )
        }
        Some(Sumber::Byok) => {
            let kunci = baca(KUNCI_BYOK)?.unwrap_or_default();
            kepala.insert("Authorization".into(), format!("Bearer {kunci}"));
            let host = HttpClient::extract_host(&p.byok.alamat)?;
            (p.byok.alamat, Some(p.byok.model), host)
        }
        _ => (
            p.lokal.alamat,
            Some(p.lokal.model),
            "model AI di komputer ini".into(),
        ),
    };
    Ok(Saluran {
        dasar,
        model,
        kepala,
        kepada,
    })
}

impl Saluran {
    fn kirim(&self, jalur: &str, badan: &Value) -> Result<HttpResponse, CafError> {
        HttpClient::default_client().send(HttpRequest {
            method: "POST".into(),
            url: format!("{}/{jalur}", self.dasar),
            headers: self.kepala.clone(),
            body: Some(badan.to_string().into_bytes()),
            timeout_secs: Some(BATAS_DETIK),
            max_response_bytes: Some(MAKS_BALASAN),
            // No redirect may carry the text or the key to another host.
            allowed_hosts: Some(vec![HttpClient::extract_host(&self.dasar)?]),
        })
    }

    fn badan(&self, tugas: &str, teks: &str) -> Value {
        match &self.model {
            // The gateway owns the instructions and knows the task by name.
            None => json!({"model": tugas, "messages": [{"role": "user", "content": teks}]}),
            Some(m) => json!({"model": m, "temperature": 0.2, "messages": [
                {"role": "system", "content": faraid_ai::prompt(tugas)},
                {"role": "user", "content": teks}]}),
        }
    }
}

fn teks_di<'a>(j: &'a Value, jalur: &str) -> Option<&'a str> {
    j.pointer(jalur)?.as_str()
}

fn angka_di(j: &Value, jalur: &str) -> Option<i64> {
    j.pointer(jalur)?.as_i64()
}

/// Turns an error answer into a sentence. The provider's own text is not repeated, because it may
/// quote the request.
fn tolakan(r: &HttpResponse, dari_gateway: bool) -> CafError {
    let g: Value = serde_json::from_slice(&r.body).unwrap_or_default();
    if dari_gateway && let Some(p) = teks_di(&g, "/error/pesan") {
        return pesan(
            match (angka_di(&g, "/error/butuh"), angka_di(&g, "/error/saldo")) {
                (Some(b), Some(s)) => format!("{p} Dibutuhkan paling banyak {b}, saldo Anda {s}."),
                _ => p.to_string(),
            },
        );
    }
    pesan(match r.status {
        401 | 403 => "Penyedia AI menolak kunci Anda. Periksa kuncinya di Pengaturan.".to_string(),
        404 => "Alamat atau nama model AI tidak ditemukan. Periksa di Pengaturan.".to_string(),
        429 => "Penyedia AI sedang membatasi permintaan. Coba lagi nanti.".to_string(),
        s => format!("Layanan AI gagal menjawab (status {s}). Coba lagi nanti."),
    })
}

fn siap(tugas: &str, teks: String, nama: Vec<(String, String)>) -> Result<Siap, CafError> {
    let s = saluran()?;
    let mut siap = Siap {
        teks,
        kepada: s.kepada.clone(),
        kredit_tertinggi: None,
        saldo: None,
        nama,
    };
    // Only the length matters for the estimate, so nothing readable leaves before consent.
    if s.model.is_none() {
        let badan = s.badan(tugas, &"x".repeat(siap.teks.len()));
        let r = s.kirim("perkiraan", &badan)?;
        if r.status != 200 {
            return Err(tolakan(&r, true));
        }
        let j: Value = r.json()?;
        siap.kredit_tertinggi = angka_di(&j, "/kredit_tertinggi");
        siap.saldo = angka_di(&j, "/saldo");
    }
    Ok(siap)
}

fn tanya<T>(
    tugas: &str,
    teks: &str,
    kunci: &str,
    periksa: impl Fn(&str) -> Result<T, faraid_ai::Galat>,
) -> Result<T, CafError> {
    let mut s = saluran()?;
    if !pengaturan()?.dewasa {
        return Err(pesan(
            "Fitur AI hanya untuk pengguna berusia 18 tahun ke atas.",
        ));
    }
    s.kepala.insert("Idempotency-Key".into(), kunci.to_string());
    let r = s.kirim("chat/completions", &s.badan(tugas, teks))?;
    if r.status != 200 {
        return Err(tolakan(&r, s.model.is_none()));
    }
    let j: Value = r.json()?;
    let isi = teks_di(&j, "/choices/0/message/content")
        .ok_or_else(|| CafError::Http(HttpError::Generic("jawaban AI kosong".into())))?;
    periksa(isi).map_err(pesan)
}

pub fn siapkan_jelaskan(kasus: &Kasus) -> Result<Siap, CafError> {
    let teks = faraid_ai::jelaskan::muatan(kasus).map_err(pesan)?;
    siap(TUGAS_JELASKAN, teks, Vec::new())
}

fn berubah() -> CafError {
    pesan("Teks yang akan dikirim berubah sejak Anda menyetujuinya. Ulangi dari awal.")
}

/// `teks` is what the user agreed to. It must still be exactly what this case produces.
pub fn jelaskan(kasus: &Kasus, teks: &str, kunci: &str) -> Result<Penjelasan, CafError> {
    if faraid_ai::jelaskan::muatan(kasus).map_err(pesan)? != teks {
        return Err(berubah());
    }
    tanya(TUGAS_JELASKAN, teks, kunci, |j| {
        faraid_ai::jelaskan::periksa(teks, j)
    })
}

pub fn siapkan_cerita(cerita: &str, nama: &[String]) -> Result<Siap, CafError> {
    let s = samarkan(cerita, nama);
    let teks = faraid_ai::cerita::muatan(&s.teks).map_err(pesan)?;
    siap(TUGAS_CERITA, teks, s.nama)
}

/// Returns suggestions only. The interface asks the user to confirm each one.
pub fn cerita(teks: &str, kunci: &str) -> Result<Terisi, CafError> {
    let j: Value = serde_json::from_str(teks).map_err(|_| berubah())?;
    let isi = teks_di(&j, "/cerita").ok_or_else(berubah)?;
    if faraid_ai::cerita::muatan(isi).map_err(pesan)? != teks {
        return Err(berubah());
    }
    tanya(TUGAS_CERITA, teks, kunci, |j| {
        faraid_ai::cerita::periksa(teks, j)
    })
}
