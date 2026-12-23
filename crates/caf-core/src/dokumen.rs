//! Paid documents: PDF report, deliberation note, and the institution shown on them.

use crate::db;
use crate::error::{CafError, DbError, ValidationError};
use crate::faraid_pro::{Paket, wajib};
use faraid_berkas::KasusTersimpan;
use faraid_laporan::{Kesepakatan, Lembaga};
use rusqlite::OptionalExtension;

const KUNCI_LEMBAGA: &str = "faraid.lembaga";

fn galat_db(e: impl ToString) -> CafError {
    CafError::Db(DbError::Generic(e.to_string()))
}

fn galat_isi(e: impl ToString) -> CafError {
    CafError::Validation(ValidationError::Generic(e.to_string()))
}

fn cari(id: &str) -> Result<KasusTersimpan, CafError> {
    crate::kasus::daftar()?
        .into_iter()
        .find(|k| k.id == id)
        .ok_or(CafError::Db(DbError::RecordNotFound))
}

/// Only Profesional documents carry the institution.
fn kop(paket: Paket) -> Result<Option<Lembaga>, CafError> {
    if paket < Paket::Profesional {
        return Ok(None);
    }
    lembaga()
}

fn hari_ini() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn laporan(id: &str) -> Result<Vec<u8>, CafError> {
    let paket = wajib(Paket::Keluarga)?;
    faraid_laporan::laporan(&cari(id)?, kop(paket)?.as_ref(), &hari_ini()).map_err(galat_isi)
}

pub fn catatan(id: &str) -> Result<Vec<u8>, CafError> {
    let paket = wajib(Paket::Keluarga)?;
    let k = cari(id)?;
    let sepakat: Kesepakatan = match &k.kesepakatan {
        None => Kesepakatan::default(),
        Some(isi) => serde_json::from_value(isi.clone()).map_err(galat_isi)?,
    };
    faraid_laporan::catatan(&k, &sepakat, kop(paket)?.as_ref(), &hari_ini()).map_err(galat_isi)
}

pub fn lembaga() -> Result<Option<Lembaga>, CafError> {
    let isi: Option<String> = db::open()?
        .query_row(
            "SELECT value FROM app_kv WHERE key = ?1",
            [KUNCI_LEMBAGA],
            |r| r.get(0),
        )
        .optional()
        .map_err(galat_db)?;
    isi.map(|s| serde_json::from_str(&s).map_err(galat_db))
        .transpose()
}

/// `None` removes the institution, which needs no plan.
pub fn simpan_lembaga(isi: Option<&Lembaga>) -> Result<(), CafError> {
    let conn = db::open()?;
    match isi {
        None => conn.execute("DELETE FROM app_kv WHERE key = ?1", [KUNCI_LEMBAGA]),
        Some(l) => {
            wajib(Paket::Profesional)?;
            l.periksa().map_err(galat_isi)?;
            conn.execute(
                "INSERT OR REPLACE INTO app_kv (key, value) VALUES (?1, ?2)",
                [KUNCI_LEMBAGA, &serde_json::to_string(l).map_err(galat_db)?],
            )
        }
    }
    .map(|_| ())
    .map_err(galat_db)
}
