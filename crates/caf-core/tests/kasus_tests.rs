//! Saved cases against a real encrypted vault.
#![cfg(feature = "mod-profiles")]

use caf_core::{db, kasus, session, vault};
use faraid_berkas::KasusTersimpan;
use faraid_core::{Kasus, Kode};
use std::sync::{Mutex, MutexGuard};

static KUNCI: Mutex<()> = Mutex::new(());

struct Lingkungan {
    dir: std::path::PathBuf,
    _k: MutexGuard<'static, ()>,
}

impl Lingkungan {
    fn baru() -> Self {
        let k = KUNCI.lock().unwrap_or_else(|e| e.into_inner());
        vault::lock();
        let _ = session::clear_current_session();
        let dir = std::env::temp_dir().join(format!("faraid_kasus_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        #[allow(clippy::disallowed_methods)]
        unsafe {
            std::env::set_var("FRD_DATA_DIR", &dir);
        }
        assert!(vault::unlock_with_device_key().unwrap());
        session::ensure_default_session().unwrap();
        Self { dir, _k: k }
    }
}

impl Drop for Lingkungan {
    fn drop(&mut self) {
        vault::lock();
        let _ = session::clear_current_session();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn contoh(id: &str) -> KasusTersimpan {
    let mut k = Kasus::default();
    k.pewaris.nama = "Nama Rahasia".into();
    k.ahli.insert(Kode::S, 2);
    KasusTersimpan {
        id: id.into(),
        nama: format!("Kasus {id}"),
        dibuat: "2026-12-23T00:00:00Z".into(),
        diubah: "2026-12-23T00:00:00Z".into(),
        kursor: "B3".into(),
        proses_dilihat: false,
        kasus: k,
        kesepakatan: None,
    }
}

fn log_kasus(id: &str) -> Vec<(String, i64)> {
    let conn = db::open().unwrap();
    let mut s = conn
        .prepare("SELECT op, rev FROM change_log WHERE entity = 'kasus' AND entity_id = ?1 ORDER BY rowid")
        .unwrap();
    s.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn simpan_ubah_hapus_tercatat_di_change_log() {
    let _l = Lingkungan::baru();
    let mut k = contoh("a");
    kasus::simpan(&k).unwrap();
    k.kursor = "B5".into();
    kasus::simpan(&k).unwrap();
    assert_eq!(kasus::daftar().unwrap(), vec![k]);
    kasus::hapus("a").unwrap();
    assert!(kasus::daftar().unwrap().is_empty());
    assert!(kasus::hapus("a").is_err());
    let log = log_kasus("a");
    assert_eq!(
        log,
        [
            ("insert".into(), 1),
            ("update".into(), 2),
            ("delete".into(), 3)
        ]
    );
    // Nothing personal survives the deletion.
    let sisa: String = db::open()
        .unwrap()
        .query_row("SELECT isi || nama FROM kasus WHERE id = 'a'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(sisa, "");
}

#[test]
fn batas_gratis_hanya_menahan_kasus_baru() {
    let _l = Lingkungan::baru();
    for i in 0..kasus::batas_gratis() {
        kasus::simpan(&contoh(&i.to_string())).unwrap();
    }
    assert!(kasus::simpan(&contoh("lebih")).is_err());
    assert_eq!(kasus::daftar().unwrap().len() as i64, kasus::batas_gratis());
    assert!(log_kasus("lebih").is_empty());
    kasus::simpan(&contoh("0")).unwrap();
}

#[test]
fn cadangan_pulih_utuh_atau_tidak_sama_sekali() {
    let l = Lingkungan::baru();
    for i in ["a", "b"] {
        kasus::simpan(&contoh(i)).unwrap();
    }
    let berkas = kasus::cadangkan("sandi-uji-1").unwrap();
    assert!(!berkas.windows(7).any(|w| w == b"Rahasia"));
    kasus::hapus("a").unwrap();
    kasus::hapus("b").unwrap();
    assert!(kasus::pulihkan(&berkas, "sandi-salah").is_err());
    assert!(kasus::daftar().unwrap().is_empty());
    assert_eq!(kasus::pulihkan(&berkas, "sandi-uji-1").unwrap(), 2);
    assert_eq!(kasus::daftar().unwrap().len(), 2);

    // A row owned by somebody else makes the second write fail: the first must roll back too.
    kasus::hapus("a").unwrap();
    db::open()
        .unwrap()
        .execute(
            "UPDATE kasus SET owner_profile_id = 'lain' WHERE id = 'b'",
            [],
        )
        .unwrap();
    assert!(kasus::pulihkan(&berkas, "sandi-uji-1").is_err());
    assert!(kasus::daftar().unwrap().is_empty());
    // The database file itself is unreadable without the key.
    for f in std::fs::read_dir(&l.dir).unwrap().flatten() {
        if f.path().is_file() {
            let isi = std::fs::read(f.path()).unwrap_or_default();
            assert!(!isi.windows(12).any(|w| w == b"Nama Rahasia"), "{f:?}");
        }
    }
}
