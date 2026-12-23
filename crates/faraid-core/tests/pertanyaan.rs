//! Brute force proof: a skipped question can never change a result in any profile.
#![cfg(feature = "aturan-draf")]
mod bantu;
use bantu::*;
use faraid_core::tanya::{perlu, pertanyaan};
use faraid_core::*;
use std::sync::atomic::{AtomicU64, Ordering};

type Inti = (String, Vec<(Kode, Pecahan)>, Vec<String>);

fn lima(k: &Kasus) -> Vec<Inti> {
    Profil::SEMUA.iter().map(|p| inti(&hitung(k, *p))).collect()
}

/// Families as they stand after screens B1 to B4, with people who may later drop out.
fn keluarga_awal() -> Vec<Kasus> {
    use Kode::*;
    let perbuatan = |putusan_tetap| Sebab::Perbuatan {
        perbuatan: JenisPerbuatan::PembunuhanSengaja,
        putusan_tetap,
    };
    let keluar: Vec<Option<(Kode, Sebab)>> = vec![
        None,
        Some((S, Sebab::BukanMuslim)),
        Some((F, Sebab::BukanMuslim)),
        Some((M, Sebab::BukanMuslim)),
        Some((D, Sebab::BukanMuslim)),
        Some((S, perbuatan(false))),
        Some((F, perbuatan(true))),
        Some((M, perbuatan(false))),
    ];
    let mut semua = Vec::new();
    for pasangan in [None, Some(H), Some(W)] {
        for bit in 0..4u32 {
            for s in 0..3 {
                for d in 0..3 {
                    for ss in 0..2 {
                        for sd in 0..3 {
                            for x in &keluar {
                                for tidak_tahu in [None, Some(Pertanyaan::B2), Some(Pertanyaan::B3)]
                                {
                                    let mut isi = vec![
                                        (F, bit & 1),
                                        (M, bit >> 1),
                                        (S, s),
                                        (D, d),
                                        (SS, ss),
                                        (SD, sd),
                                    ];
                                    isi.extend(pasangan.map(|p| (p, 1)));
                                    let mut k = keluarga(&isi);
                                    if let Some((kode, sebab)) = x {
                                        if k.ahli[kode] == 0 {
                                            continue;
                                        }
                                        k.dikeluarkan.push(Dikeluarkan {
                                            kode: *kode,
                                            jumlah: 1,
                                            sebab: *sebab,
                                        });
                                    }
                                    // "Belum tahu" stores zero people.
                                    if tidak_tahu == Some(Pertanyaan::B2) && bit != 0
                                        || tidak_tahu == Some(Pertanyaan::B3) && s + d != 0
                                    {
                                        continue;
                                    }
                                    k.belum_tahu.extend(tidak_tahu);
                                    semua.push(k);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    semua
}

fn saudara() -> Vec<[u32; 5]> {
    let mut v = Vec::new();
    for i in 0..108u32 {
        v.push([i % 3, i / 3 % 3, i / 9 % 3, i / 27 % 2, i / 54 % 2]);
    }
    v
}

fn isi_saudara(k: &mut Kasus, n: [u32; 5]) {
    for (kode, n) in [Kode::FB, Kode::FS, Kode::U, Kode::CB, Kode::CS]
        .into_iter()
        .zip(n)
    {
        k.ahli.insert(kode, n);
    }
}

#[test]
fn b5_dilewati_hanya_bila_terbukti() {
    let awal = keluarga_awal();
    let saudara = saudara();
    let (lewat, uji) = (AtomicU64::new(0), AtomicU64::new(0));
    paralel(|i, n| {
        for k in awal.iter().skip(i as usize).step_by(n as usize) {
            if perlu(k, Pertanyaan::B5) {
                continue;
            }
            lewat.fetch_add(1, Ordering::Relaxed);
            // Whatever is answered later: grandparents, relatives of the father.
            for lanjut in 0..3u32 {
                let mut dasar = k.clone();
                if lanjut >= 1 {
                    dasar
                        .ahli
                        .extend([(Kode::GF, 1), (Kode::GMm, 1), (Kode::GMp, 1)]);
                }
                if lanjut == 2 {
                    dasar.kerabat_lain.laki_laki_pihak_ayah = true;
                }
                let acuan = lima(&dasar);
                for n in &saudara {
                    let mut x = dasar.clone();
                    isi_saudara(&mut x, *n);
                    assert_eq!(lima(&x), acuan, "{:?} {:?}", x.ahli, x.dikeluarkan);
                    uji.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
    });
    let (l, u) = (lewat.into_inner(), uji.into_inner());
    println!(
        "B5: {l} dari {} keluarga dilewati, {u} jawaban x 5 profil identik",
        awal.len()
    );
    assert!(l > 1000);
}

#[test]
fn b6_dilewati_hanya_bila_terbukti() {
    let awal = keluarga_awal();
    let saudara = saudara();
    let (lewat, uji) = (AtomicU64::new(0), AtomicU64::new(0));
    paralel(|i, n| {
        for k in awal.iter().skip(i as usize).step_by(n as usize) {
            // A visible B6 may still hide single fields: those are checked as well.
            let terlihat = if perlu(k, Pertanyaan::B6) {
                pertanyaan(k, Pertanyaan::B6).kolom
            } else {
                vec![]
            };
            let sembunyi: Vec<Kode> = [Kode::GF, Kode::GMm, Kode::GMp]
                .into_iter()
                .filter(|g| !terlihat.iter().any(|t| t == g.sebagai_teks()))
                .collect();
            if sembunyi.is_empty() {
                continue;
            }
            lewat.fetch_add(1, Ordering::Relaxed);
            for n in saudara.iter().step_by(5) {
                let mut dasar = k.clone();
                isi_saudara(&mut dasar, *n);
                let acuan = lima(&dasar);
                for bit in 1..(1u32 << sembunyi.len()) {
                    let mut x = dasar.clone();
                    for (j, g) in sembunyi.iter().enumerate() {
                        x.ahli.insert(*g, bit >> j & 1);
                    }
                    assert_eq!(lima(&x), acuan, "{:?} {:?}", x.ahli, x.dikeluarkan);
                    uji.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
    });
    let (l, u) = (lewat.into_inner(), uji.into_inner());
    println!("B6: {l} keluarga dengan kolom tersembunyi, {u} jawaban x 5 profil identik");
    assert!(l > 1000);
}

/// When B7 is skipped, B8 carries one coarse checkbox instead. The coarse answer must give
/// exactly what any detailed answer would have given.
#[test]
fn b7_dilewati_hanya_bila_terbukti() {
    let awal = keluarga_awal();
    let saudara = saudara();
    let (lewat, uji) = (AtomicU64::new(0), AtomicU64::new(0));
    paralel(|i, n| {
        for (ke, k) in awal.iter().enumerate().skip(i as usize).step_by(n as usize) {
            for lanjut in 0..4usize {
                let mut dasar = k.clone();
                isi_saudara(&mut dasar, saudara[(ke * 7 + lanjut * 31) % saudara.len()]);
                if lanjut % 2 == 1 {
                    dasar.ahli.extend([(Kode::GF, 1), (Kode::GMm, 1)]);
                }
                if perlu(&dasar, Pertanyaan::B7) {
                    continue;
                }
                lewat.fetch_add(1, Ordering::Relaxed);
                assert!(
                    pertanyaan(&dasar, Pertanyaan::B8)
                        .kolom
                        .iter()
                        .any(|x| x == "laki_laki_pihak_ayah")
                );
                let mut kasar = dasar.clone();
                kasar.kerabat_lain.laki_laki_pihak_ayah = true;
                let acuan = lima(&kasar);
                for bit in 1..64u32 {
                    let mut x = dasar.clone();
                    for (j, g) in bagi::KERABAT_AYAH.iter().enumerate() {
                        x.ahli.insert(*g, (bit >> j & 1) * (1 + bit % 2));
                    }
                    assert_eq!(lima(&x), acuan, "{:?} {:?}", x.ahli, x.dikeluarkan);
                    uji.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
    });
    let (l, u) = (lewat.into_inner(), uji.into_inner());
    println!(
        "B7: {l} keluarga dilewati, {u} jawaban x 5 profil identik dengan jawaban ringkas di B8"
    );
    assert!(l > 1000);
}

fn jawab(k: &mut Kasus, daftar: &[Pertanyaan]) {
    k.dijawab.extend(daftar.iter().copied());
}

fn sisa_layar(mut k: Kasus) -> Vec<Pertanyaan> {
    let mut v = Vec::new();
    while let Some(t) = pertanyaan_berikutnya(&k) {
        v.push(t.id);
        k.dijawab.insert(t.id);
    }
    v
}

#[test]
fn aturan_ux_4_2() {
    use Pertanyaan::*;
    let keluarga_saja = [A1, A2, A3, B1, B2, B3, B4];
    let mut contoh = keluarga(&[(Kode::W, 1), (Kode::M, 1), (Kode::S, 1), (Kode::D, 1)]);
    contoh.harta.tanpa_nilai = false;
    // A son: B5 and B7 are skipped.
    assert_eq!(
        sisa_layar(contoh.clone()),
        [
            A1, A2, A3, B1, B2, B3, B4, B6, B8, C1, C2, C3, C4, D1, D2, D3
        ]
    );
    jawab(&mut contoh, &keluarga_saja);
    assert_eq!(pertanyaan_berikutnya(&contoh).unwrap().kolom, ["GF"]);
    // A father without children: siblings still matter, they change the mother's share.
    let mut k = keluarga(&[(Kode::F, 1), (Kode::M, 1)]);
    jawab(&mut k, &keluarga_saja);
    assert_eq!(pertanyaan_berikutnya(&k).unwrap().id, B5);
    // Only daughters: siblings and cousins matter in the four schools.
    let k = keluarga(&[(Kode::D, 1)]);
    assert!(perlu(&k, B5) && perlu(&k, B6) && perlu(&k, B7));
    // The son turns out not to be Muslim: the skipped question comes back.
    contoh.dikeluarkan.push(Dikeluarkan {
        kode: Kode::S,
        jumlah: 1,
        sebab: Sebab::BukanMuslim,
    });
    assert_eq!(pertanyaan_berikutnya(&contoh).unwrap().id, B5);
    // Not a Muslim: the wizard ends.
    let mut k = keluarga(&[]);
    k.pewaris.muslim = Some(false);
    jawab(&mut k, &[A1, A2]);
    assert!(pertanyaan_berikutnya(&k).is_none());
}

#[test]
fn belum_tahu_menjadi_sementara_bukan_nol() {
    let mut k = keluarga(&[(Kode::F, 1), (Kode::M, 1)]);
    k.belum_tahu.insert(Pertanyaan::B5);
    let h = hitung(&k, Profil::Khi);
    assert_eq!(h.nama_status(), "Sementara");
    // The unknown answer cannot matter here, so the result stays final.
    let mut k = keluarga(&[(Kode::S, 1)]);
    k.belum_tahu.insert(Pertanyaan::B5);
    assert_eq!(hitung(&k, Profil::Khi).nama_status(), "Final");
    // Unknown estate: fractions only.
    let mut k = dengan_warisan(keluarga(&[(Kode::S, 1)]), 10);
    k.belum_tahu.insert(Pertanyaan::C1);
    assert!(hitung(&k, Profil::Khi).pembagian().unwrap().harta.is_none());
}
