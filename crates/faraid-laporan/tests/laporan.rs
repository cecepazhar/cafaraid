#![cfg(feature = "aturan-draf")]
use faraid_berkas::KasusTersimpan;
use faraid_core::{Aset, Hutang, Kasus, Kode, Profil, Wasiat};
use faraid_laporan::{BarisSepakat, Galat, Kesepakatan, Lembaga, catatan, laporan};

const HARI: &str = "2026-12-24T00:00:00Z";

fn kasus() -> KasusTersimpan {
    let mut k = Kasus::default();
    k.pewaris.nama = "Pak Contoh".into();
    k.pewaris.jenis = Some(faraid_core::Jenis::LakiLaki);
    k.pewaris.muslim = Some(true);
    for (kode, n) in [(Kode::W, 1), (Kode::D, 2), (Kode::M, 1), (Kode::FB, 2)] {
        k.ahli.insert(kode, n);
    }
    k.harta.pribadi = vec![Aset {
        jenis: "Rumah".into(),
        nilai: 500_000_000,
    }];
    k.harta.biaya_jenazah = 10_000_000;
    k.harta.hutang = vec![Hutang {
        kepada: "Bank (KPR)".into(),
        jumlah: 50_000_000,
    }];
    k.harta.wasiat = vec![Wasiat {
        penerima: "Masjid".into(),
        jumlah: 40_000_000,
        ke_ahli_waris: false,
    }];
    KasusTersimpan {
        id: "a".into(),
        nama: "Warisan Pak Contoh".into(),
        dibuat: HARI.into(),
        diubah: HARI.into(),
        kursor: "hasil".into(),
        proses_dilihat: true,
        kasus: k,
        kesepakatan: None,
    }
}

/// The text of the document, one drawn line per row, read back from the page streams.
fn teks(pdf: &[u8]) -> String {
    let mut keluar = String::new();
    let mut i = 0;
    while i < pdf.len() {
        if pdf[i] == b'(' {
            i += 1;
            let mut dalam = 1;
            loop {
                match pdf[i] {
                    b'\\' => {
                        i += 1;
                        keluar.push(pdf[i] as char);
                    }
                    b')' if dalam == 1 => break,
                    c => {
                        dalam += i32::from(c == b'(') - i32::from(c == b')');
                        keluar.push(c as char);
                    }
                }
                i += 1;
            }
            keluar.push('\n');
        }
        i += 1;
    }
    keluar
}

fn sepakat(k: &KasusTersimpan) -> Kesepakatan {
    let hasil = faraid_core::hitung(&k.kasus, k.kasus.profil);
    let d = faraid_laporan::kesepakatan::dasar(&hasil).unwrap();
    let mut baris: Vec<_> = d
        .orang
        .iter()
        .map(|o| BarisSepakat {
            kode: o.kode,
            urut: o.urut,
            nama: String::new(),
            rupiah: o.asli,
        })
        .collect();
    baris[0].rupiah += d.sisa;
    Kesepakatan { baris }
}

#[test]
fn laporan_memuat_angka_engine_apa_adanya() {
    let k = kasus();
    for profil in Profil::SEMUA {
        let mut k = k.clone();
        k.kasus.profil = profil;
        let hasil = faraid_core::hitung(&k.kasus, profil);
        let isi = teks(&laporan(&k, None, HARI).unwrap());
        let rapat = isi.replace('\n', " ");
        let p = hasil.pembagian().unwrap();
        for x in &p.penerima {
            for cari in [
                x.pecahan_kelompok.to_string(),
                x.persen_kelompok.clone(),
                faraid_core::telusur::rupiah(x.rupiah_kelompok.unwrap()),
                faraid_core::telusur::rupiah(x.rupiah_per_orang.unwrap()),
                x.alasan.clone(),
            ] {
                assert!(rapat.contains(&cari), "{profil:?}: {cari}\n{isi}");
            }
        }
        for t in &p.terhalang {
            assert!(rapat.contains(&t.alasan), "{profil:?}: {}", t.alasan);
        }
        for l in &hasil.langkah {
            assert!(rapat.contains(&l.kalimat), "{profil:?}: {}", l.kalimat);
        }
        for wajib in [
            "24 Desember 2026",
            &hasil.versi_engine,
            &hasil.versi_aturan,
            "Hutang kepada Bank (KPR)",
            "Rujukan lain",
            faraid_laporan::PENAFIAN,
        ] {
            assert!(rapat.contains(wajib), "{wajib}");
        }
        // The draft warning is on every page.
        let halaman = isi.matches("Halaman ").count();
        assert!(halaman >= 2);
        assert_eq!(isi.matches(faraid_laporan::SPANDUK_DRAF).count(), halaman);
    }
}

#[test]
fn catatan_menolak_jumlah_atau_orang_yang_tidak_cocok() {
    let k = kasus();
    let s = sepakat(&k);
    assert!(catatan(&k, &s, None, HARI).is_ok());

    let mut kurang = s.clone();
    kurang.baris[1].rupiah -= 1;
    assert!(matches!(
        catatan(&k, &kurang, None, HARI),
        Err(Galat::JumlahBerbeda { .. })
    ));
    let mut luber = s.clone();
    luber.baris[0].rupiah = u64::MAX;
    assert!(matches!(
        catatan(&k, &luber, None, HARI),
        Err(Galat::JumlahBerbeda { .. })
    ));
    let mut hilang = s.clone();
    hilang.baris.pop();
    assert_eq!(catatan(&k, &hilang, None, HARI), Err(Galat::OrangBerbeda));
    let mut ganda = s.clone();
    ganda.baris[1] = ganda.baris[2].clone();
    assert_eq!(catatan(&k, &ganda, None, HARI), Err(Galat::OrangBerbeda));

    // The family changed after the agreement.
    let mut berubah = k.clone();
    berubah.kasus.ahli.insert(Kode::D, 3);
    assert_eq!(catatan(&berubah, &s, None, HARI), Err(Galat::OrangBerbeda));
    let mut naik = k.clone();
    naik.kasus.harta.pribadi[0].nilai += 1_000_000;
    assert!(matches!(
        catatan(&naik, &s, None, HARI),
        Err(Galat::JumlahBerbeda { .. })
    ));
}

#[test]
fn catatan_menolak_hasil_sementara_atau_tanpa_nilai() {
    let mut k = kasus();
    let s = sepakat(&k);
    k.kasus.belum_tahu.insert(faraid_core::Pertanyaan::B6);
    k.kasus.belum_tahu.insert(faraid_core::Pertanyaan::D2);
    assert_eq!(catatan(&k, &s, None, HARI), Err(Galat::BelumFinal));
    assert!(teks(&laporan(&k, None, HARI).unwrap()).contains("Hasil ini sementara"));
    let mut k = kasus();
    k.kasus.harta.tanpa_nilai = true;
    assert_eq!(catatan(&k, &s, None, HARI), Err(Galat::TanpaNilai));
    assert!(laporan(&k, None, HARI).is_ok());
}

#[test]
fn kasus_tanpa_pembagian_tidak_dicetak() {
    let mut k = kasus();
    k.kasus.keadaan.janin = true;
    assert_eq!(laporan(&k, None, HARI), Err(Galat::TanpaPembagian));
    let mut k = kasus();
    k.kasus.harta.hutang[0].jumlah = 900_000_000;
    assert_eq!(laporan(&k, None, HARI), Err(Galat::TanpaPembagian));
}

#[test]
fn huruf_di_luar_font_ditolak_bukan_dibuang() {
    let mut k = kasus();
    k.nama = "Warisan José (Ā)".into();
    assert_eq!(laporan(&k, None, HARI), Err(Galat::Huruf("Ā".into())));
    k.nama = "Warisan José".into();
    assert!(laporan(&k, None, HARI).is_ok());
}

#[test]
fn logo_rusak_atau_nama_kosong_ditolak() {
    let l = |nama: &str, logo: Option<Vec<u8>>| Lembaga {
        nama: nama.into(),
        logo,
    };
    let k = kasus();
    assert_eq!(
        laporan(&k, Some(&l(" ", None)), HARI),
        Err(Galat::NamaLembagaKosong)
    );
    assert_eq!(
        laporan(
            &k,
            Some(&l("Kantor", Some(vec![0xFF, 0xD8, 0xFF, 0xD9]))),
            HARI
        ),
        Err(Galat::Logo)
    );
    assert_eq!(
        laporan(&k, Some(&l("Kantor", Some(vec![0; 2_000_000]))), HARI),
        Err(Galat::LogoTerlaluBesar)
    );
    let isi = teks(&laporan(&k, Some(&l("Kantor Contoh", None)), HARI).unwrap());
    assert!(isi.contains("Kantor Contoh"));
}
