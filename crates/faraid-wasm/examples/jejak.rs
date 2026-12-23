//! Native side of gate 2; `tools/gerbang-2/bandingkan.mjs` is the WebAssembly side.
//!
//! jejak banding <first seed> <count>   vectors (when the first seed is 0) and random cases with every
//!                                       engine answer, as raw lines so the comparison is byte for byte
//! jejak tulis <file>                    writes an encrypted backup
//! jejak baca <file>                     decrypts a backup and prints its JSON
#![allow(clippy::unwrap_used, clippy::disallowed_types)]

#[path = "../../faraid-core/tests/bantu/mod.rs"]
mod bantu;
use bantu::*;
use faraid_berkas::{Cadangan, KasusTersimpan, PANJANG_ACAK, dekripsi, enkripsi};
use faraid_core::*;
use std::io::Write;

const SANDI: &str = "sandi-uji-gerbang-2";
const DATA: &str = include_str!("../../../data/kasus-uji.json");

fn kasus_uji() -> Vec<Kasus> {
    let d: serde_json::Value = serde_json::from_str(DATA).unwrap();
    let ahli = |v: &serde_json::Value| serde_json::from_value(v["ahli_waris"].clone()).unwrap();
    let mut semua: Vec<Kasus> = Vec::new();
    for v in d["pembagian"].as_array().unwrap() {
        semua.push(dari_peta(ahli(v)));
    }
    for v in d["harta"].as_array().unwrap() {
        let i = &v["input"];
        let n = |k: &str| i[k].as_u64().unwrap_or(0);
        let mut k = keluarga(&[(Kode::W, 1), (Kode::S, 1)]);
        k.harta = Harta {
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
        semua.push(k);
    }
    for v in d["pembulatan"].as_array().unwrap() {
        semua.push(dengan_warisan(
            dari_peta(ahli(v)),
            v["warisan_bersih"].as_u64().unwrap(),
        ));
    }
    semua
}

fn kasus_acak(benih: u64) -> Kasus {
    let mut a = Acak::baru(benih + 1);
    let mut k = keluarga_acak(&mut a);
    if a.peluang(3) {
        keluarkan_acak(&mut a, &mut k);
    }
    k.kerabat_lain.kerabat_jauh = a.peluang(20);
    k.kerabat_lain.cucu_dari_anak_perempuan = if a.peluang(10) { 1 } else { 0 };
    if a.peluang(2) {
        let pasangan = k.ahli.contains_key(&Kode::H) || k.ahli.contains_key(&Kode::W);
        k.harta = harta_acak(&mut a, pasangan);
    }
    k
}

fn banding(awal: u64, banyak: u64) {
    let mut keluar = std::io::BufWriter::new(std::io::stdout().lock());
    let mut tulis = |k: &Kasus| {
        let teks = serde_json::to_string(k).unwrap();
        writeln!(keluar, "K{teks}").unwrap();
        let mut baris = |r: Result<String, String>| {
            let s = match r {
                Ok(s) => format!("={s}"),
                Err(e) => format!("!{e}"),
            };
            assert!(!s.contains('\n'));
            writeln!(keluar, "{s}").unwrap();
        };
        for p in ["khi", "syafii", "hanafi", "maliki", "hanbali"] {
            baris(json::hitung(&teks, p));
            baris(json::ringkasan_harta(&teks, p));
        }
        baris(json::bandingkan(&teks));
        baris(json::rencana(&teks));
        baris(json::pertanyaan_berikutnya(&teks));
    };
    if awal == 0 {
        kasus_uji().iter().for_each(&mut tulis);
    }
    (awal..awal + banyak).for_each(|b| tulis(&kasus_acak(b)));
}

fn cadangan() -> Cadangan {
    let kasus = (0..20).map(|i| KasusTersimpan {
        id: format!("kasus-{i}"),
        nama: format!("Kasus uji {i}: \"é\" ✓"),
        dibuat: "2026-12-24T00:00:00Z".into(),
        diubah: "2026-12-24T00:00:00Z".into(),
        kursor: "hasil".into(),
        proses_dilihat: i % 2 == 0,
        kasus: kasus_acak(i),
        kesepakatan: (i == 3).then(|| serde_json::json!({ "catatan": "uji" })),
    });
    Cadangan {
        dibuat: "2026-12-24T00:00:00Z".into(),
        versi_aplikasi: "uji".into(),
        kasus: kasus.collect(),
    }
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).collect();
    match arg.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["banding", a, n] => banding(a.parse().unwrap(), n.parse().unwrap()),
        ["tulis", berkas] => {
            // Fixed bytes: this file only ever holds generated test data.
            let acak: Vec<u8> = (0..PANJANG_ACAK as u8).collect();
            std::fs::write(berkas, enkripsi(&cadangan(), SANDI, &acak).unwrap()).unwrap();
            println!("{}", serde_json::to_string(&cadangan()).unwrap());
        }
        ["baca", berkas] => {
            let isi = dekripsi(&std::fs::read(berkas).unwrap(), SANDI).unwrap();
            println!("{}", serde_json::to_string(&isi).unwrap());
        }
        _ => panic!("lihat komentar di awal berkas"),
    }
}
