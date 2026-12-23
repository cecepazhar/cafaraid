//! Saved inheritance cases. The whole case is one JSON document inside the encrypted database.
//! Every write appends to the change log in the same transaction, through `sync.rs`.

use crate::db;
use crate::error::{AuthError, CafError, DbError, ProError};
use faraid_berkas::{Cadangan, KasusTersimpan};
use rusqlite::{OptionalExtension, Transaction, params};

pub const MIGRASI: &[(i32, &str, &str)] = &[(
    1000,
    "1000_kasus",
    include_str!("migrations/1000_kasus.sql"),
)];

/// Free plan limit. Override at build time with `FRD_BATAS_KASUS`.
const BATAS_GRATIS: &str = match option_env!("FRD_BATAS_KASUS") {
    Some(n) => n,
    None => "3",
};

pub fn batas_gratis() -> i64 {
    BATAS_GRATIS.parse().unwrap_or(3)
}

fn galat_db(e: rusqlite::Error) -> CafError {
    CafError::Db(DbError::Generic(e.to_string()))
}

fn galat_berkas(e: impl ToString) -> CafError {
    CafError::Db(DbError::Generic(e.to_string()))
}

struct Pelaku {
    profil: String,
    perangkat: String,
}

fn pelaku() -> Result<Pelaku, CafError> {
    Ok(Pelaku {
        profil: crate::session::get_current_session()?.profile_id,
        perangkat: crate::paths::device_id()?,
    })
}

pub fn daftar() -> Result<Vec<KasusTersimpan>, CafError> {
    let siapa = pelaku()?;
    let conn = db::open()?;
    let mut stmt = conn
        .prepare("SELECT isi FROM kasus WHERE deleted_at IS NULL AND owner_profile_id = ?1 ORDER BY updated_at DESC")
        .map_err(galat_db)?;
    let baris = stmt
        .query_map([&siapa.profil], |r| r.get::<_, String>(0))
        .map_err(galat_db)?;
    baris
        .map(|b| serde_json::from_str(&b.map_err(galat_db)?).map_err(galat_berkas))
        .collect()
}

pub fn simpan(kasus: &KasusTersimpan) -> Result<(), CafError> {
    let siapa = pelaku()?;
    let mut conn = db::open()?;
    let tx = conn.transaction().map_err(galat_db)?;
    let baru = tulis(&tx, kasus, &siapa)?;
    if baru {
        let jumlah: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM kasus WHERE deleted_at IS NULL AND owner_profile_id = ?1",
                [&siapa.profil],
                |r| r.get(0),
            )
            .map_err(galat_db)?;
        // Editing and opening existing cases is never blocked, only adding one more.
        if jumlah > batas_gratis() && !crate::faraid_pro::berhak() {
            return Err(CafError::Pro(ProError::FeatureLocked));
        }
    }
    tx.commit().map_err(galat_db)
}

/// Inserts or updates one row. Returns true when it added a case.
fn tulis(tx: &Transaction, kasus: &KasusTersimpan, siapa: &Pelaku) -> Result<bool, CafError> {
    let isi = serde_json::to_string(kasus).map_err(galat_berkas)?;
    let lama: Option<(i64, String, bool)> = tx
        .query_row(
            "SELECT rev, owner_profile_id, deleted_at IS NOT NULL FROM kasus WHERE id = ?1",
            [&kasus.id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(galat_db)?;
    match lama {
        None => {
            tx.execute(
                "INSERT INTO kasus (id, nama, isi, rev, created_at, updated_at, origin_device_id, owner_profile_id)
                 VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6, ?7)",
                params![kasus.id, kasus.nama, isi, kasus.dibuat, kasus.diubah, siapa.perangkat, siapa.profil],
            )
            .map_err(galat_db)?;
            crate::sync::insert(tx, "kasus", &kasus.id, &siapa.profil, &siapa.perangkat)?;
            Ok(true)
        }
        Some((_, pemilik, _)) if pemilik != siapa.profil => {
            Err(CafError::Auth(AuthError::PermissionDenied))
        }
        Some((rev, _, terhapus)) => {
            tx.execute(
                "UPDATE kasus SET nama = ?1, isi = ?2, rev = ?3, updated_at = ?4, deleted_at = NULL WHERE id = ?5",
                params![kasus.nama, isi, rev + 1, kasus.diubah, kasus.id],
            )
            .map_err(galat_db)?;
            let catat = if terhapus {
                crate::sync::restore
            } else {
                crate::sync::update
            };
            catat(
                tx,
                "kasus",
                &kasus.id,
                rev + 1,
                &siapa.profil,
                &siapa.perangkat,
            )?;
            Ok(terhapus)
        }
    }
}

pub fn hapus(id: &str) -> Result<(), CafError> {
    let siapa = pelaku()?;
    let mut conn = db::open()?;
    let tx = conn.transaction().map_err(galat_db)?;
    let rev: i64 = tx
        .query_row(
            "SELECT rev FROM kasus WHERE id = ?1 AND owner_profile_id = ?2 AND deleted_at IS NULL",
            [id, &siapa.profil],
            |r| r.get(0),
        )
        .optional()
        .map_err(galat_db)?
        .ok_or(CafError::Db(DbError::RecordNotFound))?;
    // The content goes at once; only the marker stays, for a future sync.
    tx.execute(
        "UPDATE kasus SET isi = '', nama = '', deleted_at = ?1, updated_at = ?1, rev = ?2 WHERE id = ?3",
        params![chrono::Utc::now().to_rfc3339(), rev + 1, id],
    )
    .map_err(galat_db)?;
    crate::sync::soft_delete(&tx, "kasus", id, rev + 1, &siapa.profil, &siapa.perangkat)?;
    tx.commit().map_err(galat_db)
}

pub fn cadangkan(sandi: &str) -> Result<Vec<u8>, CafError> {
    let mut acak = [0u8; faraid_berkas::PANJANG_ACAK];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut acak);
    let isi = Cadangan {
        dibuat: chrono::Utc::now().to_rfc3339(),
        versi_aplikasi: env!("CARGO_PKG_VERSION").into(),
        kasus: daftar()?,
    };
    faraid_berkas::enkripsi(&isi, sandi, &acak).map_err(galat_berkas)
}

/// All or nothing: one bad row rolls everything back. Restoring your own data is never paywalled.
pub fn pulihkan(berkas: &[u8], sandi: &str) -> Result<usize, CafError> {
    let isi = faraid_berkas::dekripsi(berkas, sandi).map_err(galat_berkas)?;
    let siapa = pelaku()?;
    let mut conn = db::open()?;
    let tx = conn.transaction().map_err(galat_db)?;
    for k in &isi.kasus {
        tulis(&tx, k, &siapa)?;
    }
    tx.commit().map_err(galat_db)?;
    Ok(isi.kasus.len())
}
