//! Every entry of `data/kasus-uji.json`.
mod bantu;
use bantu::*;
use faraid_core::harta::{HasilHarta, hitung_harta};
use faraid_core::telusur::Telusur;
use faraid_core::*;
use serde_json::Value;
use std::collections::BTreeMap;

fn data() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/kasus-uji.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn ahli(v: &Value) -> BTreeMap<Kode, u32> {
    serde_json::from_value(v.clone()).unwrap()
}

fn profil(v: &Value) -> Profil {
    serde_json::from_value(v["profil"].clone()).unwrap()
}

#[test]
#[cfg(feature = "aturan-draf")]
fn semua_pembagian() {
    let d = data();
    let daftar = d["pembagian"].as_array().unwrap();
    assert_eq!(daftar.len(), 199);
    let mut gagal = Vec::new();
    for v in daftar {
        let h = hitung(&dari_peta(ahli(&v["ahli_waris"])), profil(v));
        let mut masalah = Vec::new();
        if h.nama_status() != v["status"].as_str().unwrap() {
            masalah.push(format!("status {}", h.nama_status()));
        }
        let dapat: BTreeMap<String, String> = inti(&h)
            .1
            .into_iter()
            .map(|(k, p)| (k.sebagai_teks().into(), p.to_string()))
            .collect();
        let harap: BTreeMap<String, String> = v
            .get("bagian_kelompok")
            .filter(|b| !b.is_null())
            .map(|b| serde_json::from_value(b.clone()).unwrap())
            .unwrap_or_default();
        if dapat != harap {
            masalah.push(format!("bagian {dapat:?}, seharusnya {harap:?}"));
        }
        if let Some(s) = v.get("sisa_belum_ditentukan") {
            let sisa = h.pembagian().map(|p| p.sisa_belum_ditentukan.to_string());
            if sisa.as_deref() != s.as_str() {
                masalah.push(format!("sisa {sisa:?}"));
            }
        }
        // X-nn entries also pin which refusal applies.
        let id = v["id"].as_str().unwrap();
        if id.starts_with("X-") && !inti(&h).2.iter().any(|a| id.starts_with(a.as_str())) {
            masalah.push(format!("alasan {:?}", inti(&h).2));
        }
        if !masalah.is_empty() {
            gagal.push(format!("{id}: {}", masalah.join("; ")));
        }
    }
    assert!(
        gagal.is_empty(),
        "{} gagal:\n{}",
        gagal.len(),
        gagal.join("\n")
    );
    println!("pembagian lolos: {}", daftar.len());
}

#[test]
fn semua_harta() {
    let d = data();
    let daftar = d["harta"].as_array().unwrap();
    assert_eq!(daftar.len(), 6);
    for v in daftar {
        let i = &v["input"];
        let n = |k: &str| i[k].as_u64().unwrap_or(0);
        let h = Harta {
            pribadi: vec![Aset {
                jenis: "lainnya".into(),
                nilai: n("pribadi"),
            }],
            bersama: vec![n("bersama")],
            piutang_tertagih: n("piutang"),
            biaya_jenazah: n("biaya"),
            hutang: vec![Hutang {
                kepada: String::new(),
                jumlah: n("hutang"),
            }],
            wasiat: vec![Wasiat {
                penerima: String::new(),
                jumlah: n("wasiat"),
                ke_ahli_waris: i["ke_ahli"].as_bool().unwrap_or(false),
            }],
            semua_setuju: i["setuju"].as_bool().unwrap_or(false),
            ..Harta::default()
        };
        let r = &v["hasil"];
        for p in Profil::SEMUA {
            match hitung_harta(&h, p, &mut Telusur::default()).unwrap() {
                HasilHarta::Siap(x) => {
                    assert_eq!(r["status"], "Siap", "{}", v["id"]);
                    assert_eq!(r["peninggalan"], x.peninggalan, "{}", v["id"]);
                    assert_eq!(r["setelah_kewajiban"], x.setelah_kewajiban, "{}", v["id"]);
                    assert_eq!(
                        r["wasiat_dilaksanakan"], x.wasiat_dilaksanakan,
                        "{}",
                        v["id"]
                    );
                    assert_eq!(r["warisan_bersih"], x.warisan_bersih, "{}", v["id"]);
                }
                HasilHarta::TidakCukup {
                    peninggalan,
                    kekurangan,
                } => {
                    assert_eq!(r["status"], "HartaTidakCukup", "{}", v["id"]);
                    assert_eq!(r["peninggalan"], peninggalan);
                    assert_eq!(r["kekurangan"], kekurangan);
                }
            }
        }
    }
    println!("harta lolos: {}", daftar.len());
}

#[test]
#[cfg(feature = "aturan-draf")]
fn semua_pembulatan() {
    let d = data();
    let daftar = d["pembulatan"].as_array().unwrap();
    assert_eq!(daftar.len(), 2);
    for v in daftar {
        let k = dengan_warisan(
            dari_peta(ahli(&v["ahli_waris"])),
            v["warisan_bersih"].as_u64().unwrap(),
        );
        let h = hitung(&k, profil(v));
        let p = h.pembagian().unwrap();
        for x in &p.penerima {
            assert_eq!(
                v["per_orang"][x.kode.sebagai_teks()].as_u64(),
                x.rupiah_per_orang,
                "{}",
                v["id"]
            );
        }
        assert_eq!(v["per_orang"].as_object().unwrap().len(), p.penerima.len());
        assert_eq!(v["sisa_pembulatan"].as_u64(), p.sisa_pembulatan);
    }
    println!("pembulatan lolos: {}", daftar.len());
}

/// Default (production) build: a draft rule never shows a number.
#[test]
#[cfg(not(feature = "aturan-draf"))]
fn produksi_menyembunyikan_aturan_draf() {
    for v in data()["pembagian"].as_array().unwrap() {
        let k = dengan_warisan(dari_peta(ahli(&v["ahli_waris"])), 123_456_789);
        let h = hitung(&k, profil(v));
        assert_eq!(h.nama_status(), "TidakDidukung", "{}", v["id"]);
        let teks = serde_json::to_string(&h).unwrap();
        assert!(
            !teks.contains("123456789") && !teks.contains("123.456.789"),
            "{}",
            v["id"]
        );
        assert!(h.langkah.is_empty() && h.catatan.is_empty() && h.pembagian().is_none());
    }
}
