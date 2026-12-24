//! AI help on a real encrypted vault, against a stand-in server that records what it receives.
#![cfg(all(feature = "mod-pro", feature = "mod-profiles"))]
#![allow(clippy::await_holding_lock)]

use axum::{Json, Router, http::HeaderMap, http::StatusCode, routing::post};
use caf_core::bantuan_ai::{self as ai, Pengaturan, Sumber, Tujuan};
use caf_core::{db, session, vault};
use faraid_ai::{TUGAS_CERITA, TUGAS_JELASKAN, tiruan};
use faraid_core::{Kasus, Kode};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex, MutexGuard};

static KUNCI: Mutex<()> = Mutex::new(());
type Balasan = Arc<Mutex<Option<(u16, Value)>>>;

struct Uji {
    dir: std::path::PathBuf,
    alamat: String,
    diterima: Arc<Mutex<Vec<(String, HeaderMap, Value)>>>,
    /// Replaces the normal answer when set.
    balasan: Balasan,
    _k: MutexGuard<'static, ()>,
}

fn isi_jawaban(isi: &str) -> Value {
    json!({"choices": [{"message": {"role": "assistant", "content": isi}}]})
}

impl Uji {
    async fn baru() -> Self {
        let k = KUNCI.lock().unwrap_or_else(|e| e.into_inner());
        vault::lock();
        let _ = session::clear_current_session();
        let dir = std::env::temp_dir().join(format!("faraid_ai_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        #[allow(clippy::disallowed_methods)]
        unsafe {
            std::env::set_var("FRD_DATA_DIR", &dir);
        }
        assert!(vault::unlock_with_device_key().unwrap());
        session::ensure_default_session().unwrap();

        let diterima = Arc::new(Mutex::new(Vec::new()));
        let balasan: Balasan = Arc::default();
        let layani = |jalur: &'static str| {
            let (d, b) = (diterima.clone(), balasan.clone());
            post(move |h: HeaderMap, Json(m): Json<Value>| async move {
                d.lock().unwrap().push((jalur.to_string(), h, m.clone()));
                let (s, j) = b.lock().unwrap().clone().unwrap_or_else(|| {
                    if jalur == "perkiraan" {
                        return (200, json!({"kredit_tertinggi": 34, "saldo": 100}));
                    }
                    let teks = m["messages"].as_array().unwrap().last().unwrap()["content"]
                        .as_str()
                        .unwrap();
                    let tugas = if teks.contains("\"cerita\"") {
                        TUGAS_CERITA
                    } else {
                        TUGAS_JELASKAN
                    };
                    (200, isi_jawaban(&tiruan::jawab(tugas, teks)))
                });
                (StatusCode::from_u16(s).unwrap(), Json(j))
            })
        };
        let app = Router::new()
            .route("/v1/chat/completions", layani("chat"))
            .route("/v1/perkiraan", layani("perkiraan"));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let alamat = format!("http://{}/v1", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        Self {
            dir,
            alamat,
            diterima,
            balasan,
            _k: k,
        }
    }

    fn lokal(&self, dewasa: bool) -> Pengaturan {
        Pengaturan {
            sumber: Some(Sumber::Lokal),
            dewasa,
            lokal: Tujuan {
                alamat: self.alamat.clone(),
                model: "uji".into(),
            },
            ..Default::default()
        }
    }

    fn balas(&self, status: u16, isi: Value) {
        *self.balasan.lock().unwrap() = Some((status, isi));
    }

    fn panggilan(&self) -> usize {
        self.diterima.lock().unwrap().len()
    }
}

impl Drop for Uji {
    fn drop(&mut self) {
        vault::lock();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The app runs these calls outside the async runtime, and so do the tests.
async fn luar<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

fn galat<T>(r: Result<T, caf_core::CafError>) -> String {
    match r {
        Ok(_) => panic!("seharusnya ditolak"),
        Err(e) => e.to_string(),
    }
}

const CERITA: &str = "Pak Darmawan wafat, meninggalkan satu istri bernama Kartika dan dua anak laki-laki. Ibunya masih hidup. Hartanya Rp 900 juta.";

#[tokio::test(flavor = "multi_thread")]
async fn pengaturan_menjaga_alamat_dan_kunci() {
    let u = Uji::baru().await;
    let s = ai::status().unwrap();
    assert!(s.kurang.unwrap().contains("Pilih sumber"));
    assert!(!s.gateway_ada && !s.kunci_ada);

    let byok = |alamat: &str| Pengaturan {
        sumber: Some(Sumber::Byok),
        dewasa: true,
        byok: Tujuan {
            alamat: alamat.into(),
            model: "m".into(),
        },
        ..Default::default()
    };
    assert!(galat(ai::atur(byok("http://api.contoh.test/v1"), None)).contains("https://"));
    let mut jauh = u.lokal(true);
    jauh.lokal.alamat = "http://192.168.1.5:11434/v1".into();
    assert!(galat(ai::atur(jauh, None)).contains("komputer ini"));

    let s = ai::atur(
        byok("https://api.contoh.test/v1/"),
        Some(" kunci-uji ".into()),
    )
    .unwrap();
    assert!(s.kunci_ada && s.kurang.is_none());
    assert!(!serde_json::to_string(&s).unwrap().contains("kunci-uji"));
    // The same address keeps the key. Another address loses it.
    assert!(
        ai::atur(byok("https://api.contoh.test/v1"), None)
            .unwrap()
            .kunci_ada
    );
    let s = ai::atur(byok("https://lain.contoh.test/v1"), None).unwrap();
    assert!(!s.kunci_ada && s.kurang.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn cerita_disamarkan_dan_harus_disetujui() {
    let u = Uji::baru().await;
    ai::atur(u.lokal(false), None).unwrap();
    let siap = luar(|| ai::siapkan_cerita(CERITA, &[])).await.unwrap();
    assert_eq!(siap.kepada, "model AI di komputer ini");
    assert_eq!(siap.nama.len(), 2);
    assert_eq!(
        u.panggilan(),
        0,
        "tidak boleh ada kiriman sebelum disetujui"
    );

    let t = siap.teks.clone();
    assert!(galat(luar(move || ai::cerita(&t, "kunci-01")).await).contains("18 tahun"));
    assert_eq!(u.panggilan(), 0);

    ai::atur(u.lokal(true), None).unwrap();
    let diubah = siap.teks.replace("[Nama 1]", "Darmawan ");
    let asing = diubah.replace("\"suami\"", "\"rahasia\"");
    assert!(galat(luar(move || ai::cerita(&asing, "kunci-01")).await).contains("berubah"));

    let t = siap.teks.clone();
    let hasil = luar(move || ai::cerita(&t, "kunci-01")).await.unwrap();
    let nilai: Vec<_> = hasil
        .isian
        .iter()
        .map(|x| (x.jalur, x.nilai.clone()))
        .collect();
    assert_eq!(
        nilai,
        [
            ("ahli.W", json!(1)),
            ("ahli.S", json!(2)),
            ("ahli.M", json!(1))
        ]
    );
    assert!(hasil.belum_diketahui.contains(&"Ayah"));

    let (_, _, m) = u.diterima.lock().unwrap().last().unwrap().clone();
    assert_eq!(m["model"], "uji");
    assert_eq!(m["messages"][1]["content"], siap.teks.as_str());
    let kirim = m.to_string();
    for bocor in ["Darmawan", "Kartika", "900"] {
        assert!(!kirim.contains(bocor), "{bocor} terkirim");
    }

    // A hijacked model cannot add fields, and a failing one gives a plain sentence.
    let t = siap.teks.clone();
    u.balas(
        200,
        isi_jawaban(r#"{"isian":[{"kunci":"bagian_saya","nilai":"1/1","kutipan":"satu istri"}]}"#),
    );
    assert!(galat(luar(move || ai::cerita(&t, "kunci-02")).await).contains("tidak kami tampilkan"));
    let t = siap.teks;
    u.balas(500, json!({"error": CERITA}));
    let g = galat(luar(move || ai::cerita(&t, "kunci-03")).await);
    assert!(g.contains("status 500") && !g.contains("Darmawan"), "{g}");
}

#[tokio::test(flavor = "multi_thread")]
async fn kunci_sendiri_hanya_ke_penyedianya() {
    let u = Uji::baru().await;
    ai::atur(u.lokal(true), Some("kunci-uji".into())).unwrap();
    // The settings screen only accepts https, so the test address goes in directly.
    let mut p = u.lokal(true);
    p.sumber = Some(Sumber::Byok);
    p.byok = p.lokal.clone();
    db::open()
        .unwrap()
        .execute(
            "UPDATE app_kv SET value = ?1 WHERE key = 'faraid.ai'",
            [serde_json::to_string(&p).unwrap()],
        )
        .unwrap();
    let siap = luar(|| ai::siapkan_cerita(CERITA, &[])).await.unwrap();
    assert_eq!(siap.kepada, "127.0.0.1");
    let t = siap.teks.clone();
    luar(move || ai::cerita(&t, "kunci-01")).await.unwrap();
    let kepala = u.diterima.lock().unwrap().last().unwrap().1.clone();
    assert_eq!(kepala["authorization"], "Bearer kunci-uji");
    assert!(kepala.get("x-ca-produk").is_none());

    // The local model never sees the provider key.
    ai::atur(u.lokal(true), Some("kunci-uji".into())).unwrap();
    luar(move || ai::cerita(&siap.teks, "kunci-02"))
        .await
        .unwrap();
    assert!(
        u.diterima
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .1
            .get("authorization")
            .is_none()
    );
}

fn kasus() -> Kasus {
    let mut k = Kasus::default();
    k.pewaris.nama = "Darmawan".into();
    k.pewaris.jenis = Some(faraid_core::Jenis::LakiLaki);
    k.pewaris.muslim = Some(true);
    k.ahli = [(Kode::W, 1), (Kode::S, 1), (Kode::D, 1)].into();
    k.harta.tanpa_nilai = true;
    while let Some(t) = faraid_core::pertanyaan_berikutnya(&k) {
        k.dijawab.insert(t.id);
    }
    k
}

#[cfg(feature = "aturan-draf")]
#[tokio::test(flavor = "multi_thread")]
async fn gateway_dan_penjelasan() {
    let u = Uji::baru().await;
    let mut p = u.lokal(true);
    p.sumber = Some(Sumber::Gateway);
    assert!(
        ai::atur(p.clone(), None)
            .unwrap()
            .kurang
            .unwrap()
            .contains("belum tersedia")
    );
    std::fs::write(u.dir.join("ai_url.txt"), &u.alamat).unwrap();
    assert!(
        ai::status()
            .unwrap()
            .kurang
            .unwrap()
            .contains("Masuk ke akun")
    );
    caf_core::billing::store::save_cached_token("a.b.c", 1).unwrap();
    assert!(ai::status().unwrap().kurang.is_none());

    let siap = luar(|| ai::siapkan_jelaskan(&kasus())).await.unwrap();
    assert_eq!((siap.kredit_tertinggi, siap.saldo), (Some(34), Some(100)));
    let (jalur, kepala, m) = u.diterima.lock().unwrap().last().unwrap().clone();
    assert_eq!(jalur, "perkiraan");
    assert_eq!(kepala["authorization"], "Bearer a.b.c");
    let isi = m["messages"][0]["content"].as_str().unwrap();
    assert!(isi.len() == siap.teks.len() && isi.chars().all(|c| c == 'x'));

    let t = siap.teks.clone();
    let j = luar(move || ai::jelaskan(&kasus(), &t, "kunci-01"))
        .await
        .unwrap();
    assert_eq!(j.penerima.len(), 3);
    let (_, kepala, m) = u.diterima.lock().unwrap().last().unwrap().clone();
    assert_eq!(kepala["idempotency-key"], "kunci-01");
    assert_eq!(kepala["x-ca-dewasa"], "ya");
    assert_eq!(m["model"], TUGAS_JELASKAN);
    assert_eq!(m["messages"].as_array().unwrap().len(), 1);
    assert!(!m.to_string().contains("Darmawan"));

    let t = siap.teks.clone();
    let salah = tiruan::jawab(TUGAS_JELASKAN, &t).replace("1/8", "1/4");
    u.balas(200, isi_jawaban(&salah));
    assert!(
        galat(luar(move || ai::jelaskan(&kasus(), &t, "kunci-02")).await)
            .contains("tidak kami tampilkan")
    );

    let t = siap.teks.clone();
    u.balas(402, json!({"error": {"kode": "kredit_kurang", "pesan": "Kredit tidak cukup.", "butuh": 34, "saldo": 3}}));
    let g = galat(luar(move || ai::jelaskan(&kasus(), &t, "kunci-03")).await);
    assert!(g.contains("34") && g.contains("saldo Anda 3"), "{g}");

    let mut lain = kasus();
    lain.ahli.insert(Kode::S, 2);
    assert!(
        galat(luar(move || ai::jelaskan(&lain, &siap.teks, "kunci-04")).await).contains("berubah")
    );
}

#[cfg(not(feature = "aturan-draf"))]
#[tokio::test(flavor = "multi_thread")]
async fn aturan_draf_tidak_dijelaskan_di_versi_produksi() {
    let u = Uji::baru().await;
    ai::atur(u.lokal(true), None).unwrap();
    assert!(galat(luar(|| ai::siapkan_jelaskan(&kasus())).await).contains("Belum ada pembagian"));
    assert_eq!(u.panggilan(), 0);
}
