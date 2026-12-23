use faraid_berkas::*;
use faraid_core::{Kasus, Kode};

fn contoh() -> Cadangan {
    let mut kasus = Kasus::default();
    kasus.pewaris.nama = "Almarhum Contoh".into();
    kasus.ahli.insert(Kode::S, 2);
    Cadangan {
        dibuat: "2026-12-23T00:00:00Z".into(),
        versi_aplikasi: "uji".into(),
        kasus: vec![KasusTersimpan {
            id: "k1".into(),
            nama: "Kasus uji".into(),
            dibuat: "2026-12-23T00:00:00Z".into(),
            diubah: "2026-12-23T00:00:00Z".into(),
            kursor: "B3".into(),
            proses_dilihat: false,
            kasus,
            kesepakatan: None,
        }],
    }
}

fn acak(n: u8) -> Vec<u8> {
    (0..PANJANG_ACAK as u8)
        .map(|i| i.wrapping_mul(7).wrapping_add(n))
        .collect()
}

#[test]
fn bolak_balik_dan_isi_tidak_terbaca() {
    let b = enkripsi(&contoh(), "sandi-uji-1", &acak(1)).unwrap();
    assert_eq!(dekripsi(&b, "sandi-uji-1").unwrap(), contoh());
    assert!(!b.windows(8).any(|w| w == b"Almarhum"));
    assert_ne!(b, enkripsi(&contoh(), "sandi-uji-1", &acak(2)).unwrap());
}

#[test]
fn sandi_salah_dan_sandi_pendek() {
    let b = enkripsi(&contoh(), "sandi-uji-1", &acak(1)).unwrap();
    assert_eq!(
        dekripsi(&b, "sandi-uji-2"),
        Err(Galat::SandiSalahAtauBerkasDiubah)
    );
    assert_eq!(
        enkripsi(&contoh(), "pendek", &acak(1)),
        Err(Galat::SandiTerlaluPendek)
    );
    assert_eq!(
        enkripsi(&contoh(), "sandi-uji-1", &[0; 39]),
        Err(Galat::AcakKurang)
    );
}

#[test]
fn setiap_bagian_yang_diubah_ditolak() {
    let b = enkripsi(&contoh(), "sandi-uji-1", &acak(1)).unwrap();
    // Every header byte except the Argon2 cost (covered below), then samples of the content.
    let posisi: Vec<usize> = (0..10)
        .chain(22..62)
        .chain((62..b.len()).step_by(37))
        .chain([b.len() - 1])
        .collect();
    for i in posisi {
        let mut x = b.clone();
        x[i] ^= 1;
        assert!(dekripsi(&x, "sandi-uji-1").is_err(), "byte {i}");
    }
    let mut x = b.clone();
    x[17] ^= 1;
    assert_eq!(
        dekripsi(&x, "sandi-uji-1"),
        Err(Galat::SandiSalahAtauBerkasDiubah)
    );
    let mut boros = b.clone();
    boros[10] = 0xff;
    assert_eq!(dekripsi(&boros, "sandi-uji-1"), Err(Galat::BerkasRusak));
}

#[test]
fn berkas_terpotong_dan_berkas_asing() {
    let b = enkripsi(&contoh(), "sandi-uji-1", &acak(1)).unwrap();
    for n in [0, 7, 8, 9, 30, 61, 62, 77, b.len() - 1] {
        assert!(dekripsi(&b[..n], "sandi-uji-1").is_err(), "panjang {n}");
    }
    assert_eq!(
        dekripsi(b"PK\x03\x04 bukan cadangan", "x"),
        Err(Galat::BukanBerkasCafaraid)
    );
    let mut baru = b;
    baru[9] = 2;
    assert_eq!(
        dekripsi(&baru, "sandi-uji-1"),
        Err(Galat::VersiTidakDikenal)
    );
}
