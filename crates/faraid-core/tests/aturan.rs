//! One targeted family per rule ID. The table must cover the whole registry.
#![cfg(feature = "aturan-draf")]
mod bantu;
use bantu::*;
use faraid_core::Kode::*;
use faraid_core::*;
use std::collections::BTreeSet;

fn id_terpakai(h: &Hasil) -> BTreeSet<String> {
    let mut s: BTreeSet<String> = h
        .langkah
        .iter()
        .map(|l| l.id_aturan.clone())
        .chain(h.catatan.iter().map(|c| c.id_aturan.clone()))
        .collect();
    if let Isi::TidakDidukung { alasan }
    | Isi::Sementara {
        menunggu: alasan, ..
    } = &h.isi
    {
        s.extend(alasan.iter().map(|a| a.id_aturan.clone()));
    }
    s
}

/// Rule, profile, family, one expected group share (`-` = refused, `x` = blocked).
type Baris = (
    &'static str,
    Profil,
    &'static [(Kode, u32)],
    Kode,
    &'static str,
);

const KELUARGA: &[Baris] = {
    use Profil::*;
    &[
        ("HJ-01", Syafii, &[(F, 1), (GMp, 1), (S, 1)], GMp, "x"),
        ("HJ-02", Hanbali, &[(M, 1), (GMm, 1), (S, 1)], GMm, "x"),
        ("HJ-03", Maliki, &[(S, 1), (SD, 2)], SD, "x"),
        ("HJ-04", Khi, &[(D, 1), (U, 2)], U, "x"),
        ("HJ-05", Khi, &[(F, 1), (FB, 2)], FB, "x"),
        ("HJ-06", Hanafi, &[(GF, 1), (FB, 1), (CB, 1)], CB, "x"),
        ("HJ-07", Khi, &[(D, 1), (FB, 1)], FB, "x"),
        ("HJ-08", Syafii, &[(FB, 1), (CB, 1)], CB, "x"),
        ("HJ-09", Hanafi, &[(D, 1), (FS, 1), (CB, 1)], CB, "x"),
        ("HJ-10", Maliki, &[(FS, 2), (CS, 1), (PB, 1)], CS, "x"),
        ("HJ-11", Syafii, &[(D, 2), (SD, 1), (FB, 1)], SD, "x"),
        ("HJ-12", Hanbali, &[(NB, 1), (PB, 1)], PB, "x"),
        ("T-01", Khi, &[(H, 1), (S, 1)], H, "1/4"),
        ("T-02", Khi, &[(W, 2), (FB, 1)], W, "1/4"),
        ("T-03", Khi, &[(M, 1), (F, 1), (U, 2)], M, "1/6"),
        ("T-04", Khi, &[(W, 1), (M, 1), (F, 1)], M, "1/4"),
        ("T-05", Khi, &[(M, 1), (FB, 1)], M, "1/3"),
        ("T-06", Syafii, &[(GMm, 1), (GMp, 1), (S, 1)], GMp, "1/12"),
        ("T-07", Khi, &[(F, 1), (S, 1)], F, "1/6"),
        ("T-08", Hanafi, &[(GF, 1), (S, 1)], GF, "1/6"),
        ("T-09", Khi, &[(D, 3), (F, 1)], D, "2/3"),
        ("T-10", Hanafi, &[(D, 1), (SD, 2), (F, 1)], SD, "1/6"),
        ("T-11", Khi, &[(FS, 1), (H, 1)], FS, "1/2"),
        ("T-12", Maliki, &[(FS, 1), (CS, 2), (PB, 1)], CS, "1/6"),
        ("T-13", Khi, &[(U, 3), (FB, 1)], U, "1/3"),
        ("SI-01", Khi, &[(S, 2), (D, 1)], D, "1/5"),
        ("SI-02", Syafii, &[(SS, 1), (SD, 1)], SS, "2/3"),
        ("SI-03", Khi, &[(F, 1), (M, 1)], F, "2/3"),
        ("SI-04", Maliki, &[(GF, 1), (M, 1)], GF, "2/3"),
        ("SI-05", Syafii, &[(GF, 1), (FB, 1), (FS, 1)], GF, "2/5"),
        ("SI-06", Khi, &[(FB, 1), (FS, 2)], FS, "1/2"),
        ("SI-07", Hanafi, &[(D, 1), (FS, 1)], FS, "1/2"),
        ("SI-08", Khi, &[(CB, 1), (CS, 1)], CS, "1/3"),
        ("SI-09", Syafii, &[(SD, 1), (CS, 1)], CS, "1/2"),
        ("SI-10", Hanafi, &[(W, 1), (QA, 2)], QA, "3/4"),
        (
            "MS-01",
            Maliki,
            &[(H, 1), (GMm, 1), (U, 2), (FB, 1), (FS, 1)],
            FS,
            "1/12",
        ),
        (
            "MS-02",
            Hanbali,
            &[(H, 1), (M, 1), (U, 2), (FB, 1)],
            FB,
            "0",
        ),
        ("MS-03", Khi, &[(H, 1), (M, 1), (U, 2), (FB, 1)], FB, "-"),
        ("AU-01", Khi, &[(H, 1), (FS, 2)], H, "3/7"),
        ("RD-01", Khi, &[(H, 1), (D, 1)], H, "1/3"),
        ("RD-02", Syafii, &[(H, 1), (D, 1)], D, "3/4"),
        ("RD-03", Hanafi, &[(H, 1)], H, "1/2"),
        ("X-01", Khi, &[(S, 1), (SD, 1)], S, "-"),
        ("X-02", Khi, &[(GF, 1), (S, 1)], S, "-"),
        ("X-03", Khi, &[(GMp, 1), (F, 1)], F, "-"),
        ("X-04", Khi, &[(S, 1), (QB, 1)], S, "-"),
        ("X-05", Hanbali, &[(GF, 1), (FS, 1), (CS, 1)], GF, "-"),
        ("X-06", Maliki, &[(H, 1), (M, 1), (GF, 1), (FS, 1)], GF, "-"),
        ("X-07", Khi, &[(W, 2)], W, "-"),
        ("X-08", Khi, &[(FS, 1), (CS, 1)], FS, "-"),
        ("L-02", Khi, &[], S, "-"),
    ]
};

fn uji_harta(id: &str, profil: Profil, harta: Harta, bersih: Option<u64>) {
    let mut k = keluarga(&[(W, 1), (S, 1)]);
    k.harta = harta;
    let h = hitung(&k, profil);
    assert!(id_terpakai(&h).contains(id), "{id}: {:?}", id_terpakai(&h));
    assert_eq!(
        h.pembagian()
            .and_then(|p| p.harta.as_ref())
            .map(|x| x.warisan_bersih),
        bersih,
        "{id}"
    );
}

fn uji_keadaan(id: &str, profil: Profil, status: &str, ubah: impl Fn(&mut Kasus)) {
    let mut k = keluarga(&[(W, 1), (D, 1)]);
    ubah(&mut k);
    let h = hitung(&k, profil);
    assert_eq!(h.nama_status(), status, "{id}");
    assert!(id_terpakai(&h).contains(id), "{id}: {:?}", id_terpakai(&h));
}

#[test]
fn setiap_aturan_punya_tes() {
    let mut diuji: BTreeSet<&str> = BTreeSet::new();
    for (id, profil, isi, kode, harap) in KELUARGA {
        let h = hitung(&keluarga(isi), *profil);
        assert!(id_terpakai(&h).contains(*id), "{id}: {:?}", id_terpakai(&h));
        let dapat = match h.pembagian() {
            None => "-".to_string(),
            Some(p)
                if p.terhalang
                    .iter()
                    .any(|t| t.kode == *kode && t.id_aturan == *id) =>
            {
                "x".into()
            }
            Some(p) => p
                .penerima
                .iter()
                .find(|x| x.kode == *kode)
                .unwrap()
                .pecahan_kelompok
                .to_string(),
        };
        assert_eq!(dapat, *harap, "{id}");
        diuji.insert(id);
    }

    let aset = |n: u64| {
        vec![Aset {
            jenis: "rumah".into(),
            nilai: n,
        }]
    };
    let wasiat = |jumlah, ke_ahli_waris| {
        vec![Wasiat {
            penerima: "x".into(),
            jumlah,
            ke_ahli_waris,
        }]
    };
    let dasar = || Harta {
        pribadi: aset(900),
        ..Harta::default()
    };
    uji_harta(
        "E-01",
        Profil::Khi,
        Harta {
            bersama: vec![101],
            ..dasar()
        },
        Some(950),
    );
    uji_harta(
        "E-02",
        Profil::Khi,
        Harta {
            biaya_jenazah: 100,
            ..dasar()
        },
        Some(800),
    );
    uji_harta(
        "E-03",
        Profil::Khi,
        Harta {
            biaya_sakit: 1000,
            ..dasar()
        },
        None,
    );
    uji_harta(
        "E-04",
        Profil::Khi,
        Harta {
            wasiat: wasiat(500, false),
            ..dasar()
        },
        Some(600),
    );
    uji_harta(
        "E-05",
        Profil::Khi,
        Harta {
            wasiat: wasiat(100, true),
            ..dasar()
        },
        Some(900),
    );
    uji_harta(
        "E-06",
        Profil::Khi,
        Harta {
            wasiat_wajibah: 400,
            ..dasar()
        },
        Some(600),
    );
    uji_harta(
        "E-07",
        Profil::Khi,
        Harta {
            hibah_anak: 50,
            ..dasar()
        },
        Some(900),
    );
    uji_harta(
        "E-08",
        Profil::Khi,
        Harta {
            piutang_ragu: 50,
            ..dasar()
        },
        Some(900),
    );
    uji_harta(
        "E-09",
        Profil::Khi,
        Harta {
            titipan: 50,
            ..dasar()
        },
        Some(900),
    );
    diuji.extend([
        "E-01", "E-02", "E-03", "E-04", "E-05", "E-06", "E-07", "E-08", "E-09",
    ]);

    let keluar = |kode, sebab| Dikeluarkan {
        kode,
        jumlah: 1,
        sebab,
    };
    uji_keadaan("P-01", Profil::Khi, "TidakDidukung", |k| {
        k.pewaris.muslim = Some(false)
    });
    uji_keadaan("P-02", Profil::Hanafi, "Sementara", |k| {
        k.dikeluarkan.push(keluar(D, Sebab::WafatLebihDulu))
    });
    uji_keadaan("P-03", Profil::Khi, "Final", |k| {
        k.dikeluarkan.push(keluar(W, Sebab::BukanMuslim))
    });
    uji_keadaan("P-04", Profil::Khi, "Final", |k| {
        k.dikeluarkan.push(keluar(W, Sebab::Bercerai))
    });
    let sengaja = |putusan_tetap| Sebab::Perbuatan {
        perbuatan: JenisPerbuatan::PembunuhanSengaja,
        putusan_tetap,
    };
    uji_keadaan("P-05", Profil::Syafii, "Final", |k| {
        k.dikeluarkan.push(keluar(W, sengaja(false)))
    });
    uji_keadaan("P-06", Profil::Khi, "TidakDidukung", |k| {
        k.keadaan.janin = true
    });
    uji_keadaan("L-01", Profil::Syafii, "TidakDidukung", |k| {
        k.kerabat_lain.kerabat_jauh = true
    });
    diuji.extend(["P-01", "P-02", "P-03", "P-04", "P-05", "P-06", "L-01"]);

    let h = hitung(&dengan_warisan(keluarga(&[(S, 3)]), 100), Profil::Khi);
    assert!(id_terpakai(&h).contains("BL-01"));
    diuji.insert("BL-01");

    let semua: BTreeSet<&str> = aturan::ATURAN.iter().map(|a| a.id).collect();
    assert_eq!(semua.len(), aturan::ATURAN.len(), "duplicate rule ID");
    assert_eq!(diuji, semua);
    println!("aturan diuji: {}", semua.len());
}

#[test]
fn khi_butuh_putusan_hakim() {
    let mut k = keluarga(&[(S, 1), (D, 1)]);
    k.dikeluarkan.push(Dikeluarkan {
        kode: S,
        jumlah: 1,
        sebab: Sebab::Perbuatan {
            perbuatan: JenisPerbuatan::PembunuhanSengaja,
            putusan_tetap: false,
        },
    });
    let bagian = |k: &Kasus, p| {
        hitung(k, p)
            .pembagian()
            .unwrap()
            .penerima
            .iter()
            .find(|x| x.kode == D)
            .unwrap()
            .pecahan_kelompok
            .to_string()
    };
    assert_eq!(bagian(&k, Profil::Khi), "1/3");
    assert_eq!(bagian(&k, Profil::Hanafi), "1");
}

/// No agent may approve a rule. This fails the build if somebody does without the owner.
#[test]
fn belum_ada_aturan_yang_disetujui() {
    assert!(aturan::ATURAN.iter().all(|a| a.disetujui.is_empty()));
}

#[test]
fn setiap_keadaan_khusus_menolak_semua_profil() {
    let ubah: [fn(&mut Keadaan); 8] = [
        |k| k.janin = true,
        |k| k.orang_hilang = true,
        |k| k.wafat_bersamaan = true,
        |k| k.ahli_waris_wafat_kemudian = true,
        |k| k.khuntsa = true,
        |k| k.masa_iddah = true,
        |k| k.talak_saat_sakit = true,
        |k| k.anak_luar_kawin = true,
    ];
    for u in ubah {
        let mut k = keluarga(&[(S, 1)]);
        u(&mut k.keadaan);
        for p in Profil::SEMUA {
            assert_eq!(hitung(&k, p).nama_status(), "TidakDidukung");
        }
    }
    let mut k = keluarga(&[(S, 1)]);
    k.keadaan.anak_angkat = true;
    assert_eq!(hitung(&k, Profil::Khi).nama_status(), "Final");
}

#[test]
fn perbandingan_menandai_sel_dan_penyebab() {
    let mut k = keluarga(&[(W, 1), (D, 1)]);
    k.profil = Profil::Khi;
    let b = bandingkan(&k);
    assert_eq!(b.hasil.len(), 5);
    let istri = b.baris.iter().find(|x| x.kode == W).unwrap();
    assert_eq!(
        istri
            .sel
            .iter()
            .map(|s| (s.teks.as_str(), s.berbeda))
            .collect::<Vec<_>>(),
        [
            ("1/5", false),
            ("1/8", true),
            ("1/8", true),
            ("1/8", true),
            ("1/8", true)
        ]
    );
    assert!(
        b.penyebab
            .iter()
            .any(|p| p.contains("termasuk suami atau istri"))
    );
    let b = bandingkan(&keluarga(&[(S, 1)]));
    assert!(b.penyebab.is_empty() && b.baris.iter().all(|x| !x.berbeda));
}
