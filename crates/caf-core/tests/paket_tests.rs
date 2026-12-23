//! Plans against the GCC mock over HTTP, on a real encrypted vault: free, paid, expired, offline.
#![cfg(all(feature = "mod-pro", feature = "mod-profiles"))]
#![allow(clippy::await_holding_lock)]

use base64::Engine;
use caf_core::error::ProError;
use caf_core::faraid_pro::{self, Paket, Peringatan};
use caf_core::{CafError, db, dokumen, kasus, pro, session, vault};
use caf_xtask::gcc_mock::{MockState, create_mock_app, init_dev_keys};
use faraid_berkas::KasusTersimpan;
use faraid_core::{Aset, Kasus, Kode};
use faraid_laporan::Lembaga;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

static KUNCI: Mutex<()> = Mutex::new(());
const EMAIL: &str = "uji@example.com";

struct Uji {
    dir: std::path::PathBuf,
    server: MockState,
    _k: MutexGuard<'static, ()>,
}

impl Uji {
    async fn baru() -> Self {
        let k = KUNCI.lock().unwrap_or_else(|e| e.into_inner());
        vault::lock();
        let _ = session::clear_current_session();
        let dir = std::env::temp_dir().join(format!("faraid_paket_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        #[allow(clippy::disallowed_methods)]
        unsafe {
            std::env::set_var("FRD_DATA_DIR", &dir);
        }
        assert!(vault::unlock_with_device_key().unwrap());
        session::ensure_default_session().unwrap();

        let (signing_key, verifying_key, kid) = init_dev_keys();
        let kunci = base64::engine::general_purpose::STANDARD.encode(verifying_key.as_bytes());
        std::fs::write(dir.join("pro_pubkey.txt"), kunci).unwrap();
        let server = MockState {
            signing_key: Arc::new(signing_key),
            verifying_key,
            kid,
            accounts: Arc::new(Mutex::new(HashMap::new())),
            devices: Arc::new(Mutex::new(HashMap::new())),
            checkouts: Arc::new(Mutex::new(HashMap::new())),
            license_keys: Arc::new(Mutex::new(HashMap::new())),
            scenario_bad_signature: Arc::new(Mutex::new(false)),
            scenario_error_500: Arc::new(Mutex::new(false)),
        };
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        std::fs::write(
            dir.join("gcc_url.txt"),
            format!("http://{}", l.local_addr().unwrap()),
        )
        .unwrap();
        let app = create_mock_app(server.clone());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        Self { dir, server, _k: k }
    }

    async fn masuk(&self) {
        pro::pro_register(EMAIL.into(), None, None, None)
            .await
            .unwrap();
        assert!(
            pro::pro_login(EMAIL.into(), Some("000000".into()))
                .await
                .is_err()
        );
        pro::pro_login(EMAIL.into(), Some("123456".into()))
            .await
            .unwrap();
    }

    /// What the server knows after a purchase, renewal, or expiry. `hari` counts from now.
    async fn langganan(&self, jenis: &str, hari: Option<(i64, i64)>) {
        let waktu = |n: i64| (chrono::Utc::now() + chrono::Duration::days(n)).to_rfc3339();
        {
            let mut semua = self.server.accounts.lock().unwrap();
            let a = semua.get_mut(EMAIL).unwrap();
            a.tier = if jenis == "free" { "free" } else { "pro" }.into();
            a.billing_type = jenis.into();
            a.expires_at = hari.map(|(h, _)| waktu(h));
            a.grace_until = hari.map(|(_, t)| waktu(t));
        }
        pro::refresh_licence_now().await.unwrap();
    }
}

impl Drop for Uji {
    fn drop(&mut self) {
        vault::lock();
        let _ = session::clear_current_session();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn contoh(id: &str) -> KasusTersimpan {
    let mut k = Kasus::default();
    k.pewaris.jenis = Some(faraid_core::Jenis::LakiLaki);
    k.pewaris.muslim = Some(true);
    k.ahli.insert(Kode::W, 1);
    k.ahli.insert(Kode::S, 1);
    k.harta.pribadi = vec![Aset {
        jenis: "Rumah".into(),
        nilai: 80_000_000,
    }];
    KasusTersimpan {
        id: id.into(),
        nama: format!("Kasus {id}"),
        dibuat: "2026-12-24T00:00:00Z".into(),
        diubah: "2026-12-24T00:00:00Z".into(),
        kursor: "hasil".into(),
        proses_dilihat: true,
        kasus: k,
        kesepakatan: Some(serde_json::json!({ "baris": [
            { "kode": "W", "urut": 1, "nama": "", "rupiah": 30_000_000u64 },
            { "kode": "S", "urut": 1, "nama": "", "rupiah": 50_000_000u64 }
        ]})),
    }
}

fn terkunci<T: std::fmt::Debug>(r: Result<T, CafError>) {
    assert!(
        matches!(r, Err(CafError::Pro(ProError::FeatureLocked))),
        "{r:?}"
    );
}

/// The plan lets the document through. Without draft rules the engine then has no number to
/// print, and the document must say so instead of printing one.
fn dokumen_terbuka(id: &str) -> Option<String> {
    let isi = [dokumen::laporan(id), dokumen::catatan(id)];
    if faraid_core::menampilkan_draf() {
        let [l, c] = isi.map(Result::unwrap);
        assert!(l.starts_with(b"%PDF-") && c.starts_with(b"%PDF-"));
        Some(l.iter().chain(&c).map(|b| *b as char).collect())
    } else {
        for r in isi {
            assert!(matches!(r, Err(CafError::Validation(_))), "{r:?}");
        }
        None
    }
}

fn lembaga() -> Lembaga {
    Lembaga {
        nama: "Kantor Contoh".into(),
        logo: None,
    }
}

/// Whatever happened to the plan, the user's own data stays usable.
fn data_tetap_bebas() {
    let semua = kasus::daftar().unwrap();
    assert!(semua.len() as i64 > kasus::batas_gratis());
    kasus::simpan(&semua[0]).unwrap();
    let berkas = kasus::cadangkan("sandi-uji-1").unwrap();
    kasus::hapus(&semua[0].id).unwrap();
    assert_eq!(
        kasus::pulihkan(&berkas, "sandi-uji-1").unwrap(),
        semua.len()
    );
    assert_eq!(kasus::daftar().unwrap().len(), semua.len());
    terkunci(kasus::simpan(&contoh("baru-tanpa-paket")));
}

fn isi_kasus(n: i64) {
    for i in 0..n {
        kasus::simpan(&contoh(&i.to_string())).unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gratis() {
    let u = Uji::baru().await;
    isi_kasus(kasus::batas_gratis());
    for masuk in [false, true] {
        if masuk {
            u.masuk().await;
        }
        let s = faraid_pro::status().unwrap();
        assert_eq!((s.paket, s.peringatan), (Paket::Gratis, None));
        assert_eq!(s.email.is_some(), masuk);
        terkunci(dokumen::laporan("0"));
        terkunci(dokumen::catatan("0"));
        terkunci(dokumen::simpan_lembaga(Some(&lembaga())));
        terkunci(kasus::simpan(&contoh("lebih")));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn keluarga_sekali_bayar() {
    let u = Uji::baru().await;
    u.masuk().await;
    u.langganan("lifetime", None).await;
    assert_eq!(faraid_pro::status().unwrap().paket, Paket::Keluarga);
    isi_kasus(kasus::batas_gratis() + 2);
    dokumen_terbuka("0");
    terkunci(dokumen::simpan_lembaga(Some(&lembaga())));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn profesional_lalu_berakhir() {
    let u = Uji::baru().await;
    u.masuk().await;
    u.langganan("yearly", Some((365, 372))).await;
    assert_eq!(faraid_pro::status().unwrap().paket, Paket::Profesional);
    isi_kasus(kasus::batas_gratis() + 1);
    dokumen::simpan_lembaga(Some(&lembaga())).unwrap();
    assert!(dokumen::simpan_lembaga(Some(&Lembaga::default())).is_err());
    if let Some(isi) = dokumen_terbuka("0") {
        assert_eq!(isi.matches("(Kantor Contoh)").count(), 2);
    }

    // Past the end date, inside the grace period: everything still works, with a warning.
    u.langganan("yearly", Some((-1, 6))).await;
    let s = faraid_pro::status().unwrap();
    assert_eq!(
        (s.paket, s.peringatan),
        (Paket::Profesional, Some(Peringatan::MasaTenggang))
    );
    dokumen_terbuka("0");

    u.langganan("yearly", Some((-10, -3))).await;
    let s = faraid_pro::status().unwrap();
    assert_eq!(
        (s.paket, s.peringatan),
        (Paket::Gratis, Some(Peringatan::Berakhir))
    );
    terkunci(dokumen::laporan("0"));
    terkunci(dokumen::catatan("0"));
    data_tetap_bebas();
    // Removing one's own institution needs no plan.
    dokumen::simpan_lembaga(None).unwrap();
    assert_eq!(dokumen::lembaga().unwrap(), None);

    // Dropping to Keluarga keeps the documents but not the institution on them.
    u.langganan("yearly", Some((365, 372))).await;
    dokumen::simpan_lembaga(Some(&lembaga())).unwrap();
    u.langganan("lifetime", None).await;
    if let Some(isi) = dokumen_terbuka("0") {
        assert!(!isi.contains("Kantor Contoh"));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn luring_dan_server_bermasalah() {
    let u = Uji::baru().await;
    u.masuk().await;
    u.langganan("lifetime", None).await;
    isi_kasus(kasus::batas_gratis() + 1);

    // Server errors, forged tokens, and no network leave the stored licence alone.
    *u.server.scenario_error_500.lock().unwrap() = true;
    let _ = pro::refresh_licence_now().await;
    assert_eq!(faraid_pro::status().unwrap().paket, Paket::Keluarga);
    *u.server.scenario_error_500.lock().unwrap() = false;
    *u.server.scenario_bad_signature.lock().unwrap() = true;
    assert!(pro::refresh_licence_now().await.is_err());
    assert_eq!(faraid_pro::status().unwrap().paket, Paket::Keluarga);
    *u.server.scenario_bad_signature.lock().unwrap() = false;
    let alamat = std::fs::read_to_string(u.dir.join("gcc_url.txt")).unwrap();
    std::fs::write(u.dir.join("gcc_url.txt"), "http://127.0.0.1:9").unwrap();
    let _ = pro::refresh_licence_now().await;
    dokumen_terbuka("0");

    // Six days offline is fine, eight is not.
    let terakhir_daring = |hari: i64| {
        let t = chrono::Utc::now().timestamp() - hari * 86_400;
        db::open()
            .unwrap()
            .execute(
                "UPDATE app_kv SET value = ?1 WHERE key = 'billing.last_verified_at'",
                [t.to_string()],
            )
            .unwrap();
    };
    terakhir_daring(6);
    dokumen_terbuka("0");
    terakhir_daring(8);
    let s = faraid_pro::status().unwrap();
    assert_eq!(
        (s.paket, s.peringatan),
        (Paket::Gratis, Some(Peringatan::PerluDaring))
    );
    terkunci(dokumen::laporan("0"));
    data_tetap_bebas();

    // Back online: one refresh restores the plan.
    std::fs::write(u.dir.join("gcc_url.txt"), alamat).unwrap();
    pro::refresh_licence_now().await.unwrap();
    assert_eq!(faraid_pro::status().unwrap().paket, Paket::Keluarga);
    dokumen_terbuka("0");
}
