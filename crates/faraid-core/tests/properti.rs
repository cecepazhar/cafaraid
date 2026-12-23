//! Section 12 of the rules file on random cases. `FARAID_ACAK` sets the number of cases.
#![cfg(feature = "aturan-draf")]
mod bantu;
use bantu::*;
use faraid_core::*;
use std::sync::atomic::{AtomicU64, Ordering};

fn banyak() -> u64 {
    std::env::var("FARAID_ACAK")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(100_000)
}

#[test]
fn properti_acak() {
    let total = banyak();
    let hitungan: [AtomicU64; 5] = Default::default();
    paralel(|i, n| {
        for benih in (i..total).step_by(n as usize) {
            let mut a = Acak::baru(benih + 1);
            let mut k = keluarga_acak(&mut a);
            if a.peluang(4) {
                keluarkan_acak(&mut a, &mut k);
            }
            if !a.peluang(4) {
                let pasangan = k.ahli.contains_key(&Kode::H) || k.ahli.contains_key(&Kode::W);
                k.harta = harta_acak(&mut a, pasangan);
            }
            for p in Profil::SEMUA {
                let h = hitung(&k, p);
                periksa(&k, &h, benih);
                let ke = [
                    "Final",
                    "Sementara",
                    "TidakDidukung",
                    "HartaTidakCukup",
                    "InputSalah",
                ]
                .iter()
                .position(|s| *s == h.nama_status())
                .unwrap();
                hitungan[ke].fetch_add(1, Ordering::Relaxed);
            }
            // Property 3: order of the input does not matter.
            let mut balik = k.clone();
            balik.dikeluarkan.reverse();
            balik.harta.pribadi.reverse();
            balik.harta.bersama.reverse();
            let p = Profil::SEMUA[(benih % 5) as usize];
            assert_eq!(
                inti(&hitung(&balik, p)),
                inti(&hitung(&k, p)),
                "benih {benih}"
            );
        }
    });
    let c: Vec<u64> = hitungan.iter().map(|x| x.load(Ordering::Relaxed)).collect();
    println!(
        "kasus acak {total} x 5 profil: Final {}, Sementara {}, TidakDidukung {}, HartaTidakCukup {}, InputSalah {}",
        c[0], c[1], c[2], c[3], c[4]
    );
    assert!(c.iter().all(|n| *n > 0), "every outcome must be exercised");
}

fn periksa(k: &Kasus, h: &Hasil, benih: u64) {
    let Some(p) = h.pembagian() else {
        if !matches!(h.isi, Isi::HartaTidakCukup { .. }) {
            assert!(
                h.langkah.is_empty(),
                "refusal must not carry a trace, benih {benih}"
            );
        }
        return;
    };
    // 1 and 2: fractions and the undecided rest add up to exactly 1, none is negative.
    let mut total = p.sisa_belum_ditentukan;
    for x in &p.penerima {
        assert!(x.pecahan_kelompok.atas() >= 0, "benih {benih}");
        total = total.tambah(x.pecahan_kelompok).unwrap();
        // 4: a blocked person never receives (screened-out people may share a code).
        assert!(
            !p.terhalang
                .iter()
                .any(|t| t.kode == x.kode && !t.penghalang.is_empty()),
            "benih {benih}"
        );
        assert!(
            !x.id_aturan.is_empty()
                && x.id_aturan
                    .iter()
                    .all(|id| aturan::cari(id).is_some_and(|a| a.profil.contains(&h.profil))),
            "benih {benih} {:?} {:?}",
            h.profil,
            x.id_aturan
        );
    }
    assert_eq!(
        total,
        Pecahan::SATU,
        "benih {benih} {:?} {:?}",
        h.profil,
        k.ahli
    );
    // Everybody is accounted for.
    for (kode, n) in &k.ahli {
        let terima: u32 = p
            .penerima
            .iter()
            .filter(|x| x.kode == *kode)
            .map(|x| x.jumlah)
            .sum();
        let halang: u32 = p
            .terhalang
            .iter()
            .filter(|x| x.kode == *kode)
            .map(|x| x.jumlah)
            .sum();
        assert_eq!(terima + halang, *n, "benih {benih} {kode:?}");
    }
    // 5: money adds up exactly.
    if let Some(harta) = &p.harta {
        let dibagi: u64 = p.penerima.iter().map(|x| x.rupiah_kelompok.unwrap()).sum();
        let belum = p
            .sisa_belum_ditentukan
            .lantai_dari(harta.warisan_bersih)
            .unwrap();
        assert_eq!(
            dibagi + belum + p.sisa_pembulatan.unwrap(),
            harta.warisan_bersih,
            "benih {benih}"
        );
        assert_eq!(
            harta.setelah_kewajiban,
            harta.warisan_bersih + harta.wasiat_dilaksanakan + harta.wasiat_wajibah,
            "benih {benih}"
        );
        assert_eq!(
            harta
                .rincian_wasiat
                .iter()
                .map(|w| w.dilaksanakan)
                .sum::<u64>()
                + harta.sisa_pembulatan_wasiat,
            harta.wasiat_dilaksanakan,
            "benih {benih}"
        );
        if !k.harta.semua_setuju {
            assert!(
                harta.wasiat_dilaksanakan <= harta.batas_wasiat,
                "benih {benih}"
            );
        }
    } else {
        assert!(p.sisa_pembulatan.is_none());
    }
    for l in &h.langkah {
        assert!(
            aturan::cari(&l.id_aturan).is_some_and(|a| a.profil.contains(&h.profil)),
            "benih {benih} {:?} {}",
            h.profil,
            l.id_aturan
        );
    }
    assert_eq!(h.status_review, StatusReview::Draf);
}

#[test]
fn kasus_bolak_balik_json() {
    for benih in 0..5_000 {
        let mut a = Acak::baru(benih + 77);
        let mut k = keluarga_acak(&mut a);
        keluarkan_acak(&mut a, &mut k);
        k.harta = harta_acak(&mut a, true);
        k.dijawab.insert(Pertanyaan::B3);
        let teks = serde_json::to_string(&k).unwrap();
        let kembali: Kasus = serde_json::from_str(&teks).unwrap();
        assert_eq!(kembali, k);
        // Key order in the file does not matter either.
        let urut: serde_json::Value = serde_json::from_str(&teks).unwrap();
        assert_eq!(serde_json::from_str::<Kasus>(&urut.to_string()).unwrap(), k);
        if let Some(p) = hitung(&k, Profil::Syafii).pembagian() {
            let t = serde_json::to_string(p).unwrap();
            assert_eq!(&serde_json::from_str::<Pembagian>(&t).unwrap(), p);
        }
    }
}

#[test]
fn kolom_asing_ditolak() {
    assert!(serde_json::from_str::<Kasus>(r#"{"bagian":"semua"}"#).is_err());
    assert!(serde_json::from_str::<Kasus>(r#"{"ahli":{"Z":1}}"#).is_err());
    assert!(serde_json::from_str::<Kasus>(r#"{"ahli":{"S":-1}}"#).is_err());
}

#[test]
fn angka_ekstrem_tidak_panik() {
    for n in [
        0,
        1,
        2,
        harta::RUPIAH_MAKS,
        harta::RUPIAH_MAKS + 1,
        u64::MAX,
    ] {
        let mut k = keluarga(&[(Kode::W, 4), (Kode::D, 100), (Kode::S, 99), (Kode::M, 1)]);
        k.harta = Harta {
            pribadi: vec![
                Aset {
                    jenis: String::new(),
                    nilai: n
                };
                3
            ],
            bersama: vec![n; 4],
            hutang: vec![
                Hutang {
                    kepada: String::new(),
                    jumlah: n
                };
                2
            ],
            wasiat: vec![
                Wasiat {
                    penerima: String::new(),
                    jumlah: n,
                    ke_ahli_waris: false
                };
                2
            ],
            ..Harta::default()
        };
        for p in Profil::SEMUA {
            let _ = hitung(&k, p);
            let _ = bandingkan(&k);
        }
    }
}
