//! What goes on the pages.

use crate::gambar::ukuran_jpeg;
use crate::halaman::{Dokumen, Kolom, Logo};
use crate::kesepakatan::{Kesepakatan, cocokkan, dasar};
use crate::{Galat, Lembaga, PENAFIAN, SPANDUK_DRAF, periksa_huruf};
use faraid_berkas::KasusTersimpan;
use faraid_core::telusur::rupiah;
use faraid_core::{Hasil, Isi, Jenis, Kasus, Nilai, Profil, Sebab, StatusReview};

const BULAN: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

/// "2026-12-24…" to "24 Desember 2026". Anything else is shown as it is.
fn tanggal(iso: &str) -> String {
    let mut b = iso.get(..10).unwrap_or(iso).split('-');
    let hasil = (|| {
        let (t, bl, h) = (b.next()?, b.next()?, b.next()?);
        let bulan = BULAN.get(bl.parse::<usize>().ok()?.checked_sub(1)?)?;
        Some(format!("{} {bulan} {t}", h.parse::<u8>().ok()?))
    })();
    hasil.unwrap_or_else(|| iso.to_string())
}

fn semua_teks(k: &KasusTersimpan) -> impl Iterator<Item = &str> {
    let h = &k.kasus.harta;
    [k.nama.as_str(), k.kasus.pewaris.nama.as_str()]
        .into_iter()
        .chain(h.pribadi.iter().map(|a| a.jenis.as_str()))
        .chain(h.hutang.iter().map(|x| x.kepada.as_str()))
        .chain(h.wasiat.iter().map(|x| x.penerima.as_str()))
}

fn mulai<'a>(
    judul: &str,
    k: &KasusTersimpan,
    hasil: &Hasil,
    lembaga: Option<&'a Lembaga>,
    dibuat: &str,
) -> Result<(Dokumen, Option<Logo<'a>>), Galat> {
    periksa_huruf(semua_teks(k))?;
    let logo = match lembaga {
        None => None,
        Some(l) => {
            l.periksa()?;
            match &l.logo {
                None => None,
                Some(isi) => Some(Logo {
                    isi,
                    ukuran: ukuran_jpeg(isi).ok_or(Galat::Logo)?,
                }),
            }
        }
    };
    let draf = hasil.status_review == StatusReview::Draf;
    let mut d = Dokumen::baru(draf.then(|| SPANDUK_DRAF.to_string()));
    if let Some(l) = lembaga {
        d.kop(l.nama.trim(), logo.as_ref());
    }
    d.judul(judul);
    d.pasangan("Kasus", &k.nama);
    d.pasangan("Dibuat", &tanggal(dibuat));
    d.pasangan("Rujukan", hasil.profil.nama());
    Ok((d, logo))
}

fn versi(d: &mut Dokumen, hasil: &Hasil) {
    d.bab("Versi dan batasan");
    d.pasangan("Versi mesin hitung", &hasil.versi_engine);
    d.pasangan("Versi aturan", &hasil.versi_aturan);
    d.pasangan(
        "Review pakar",
        match hasil.status_review {
            StatusReview::Draf => "Belum disetujui (draf)",
            StatusReview::Disetujui => "Disetujui",
        },
    );
    d.jarak(4.0);
    d.teks(&format!(
        "{PENAFIAN} Hasil bergantung pada data yang diisi. Untuk kepastian hukum, hubungi Pengadilan Agama."
    ));
}

fn data(d: &mut Dokumen, k: &Kasus) {
    d.bab("Data yang dihitung");
    let p = &k.pewaris;
    if !p.nama.trim().is_empty() {
        d.pasangan("Yang wafat", p.nama.trim());
    }
    d.pasangan(
        "Jenis kelamin",
        match p.jenis {
            Some(Jenis::LakiLaki) => "Laki-laki",
            Some(Jenis::Perempuan) => "Perempuan",
            None => "Belum diisi",
        },
    );
    d.pasangan(
        "Tanggal wafat",
        &p.tanggal_wafat
            .as_deref()
            .map_or_else(|| "Belum diketahui".to_string(), tanggal),
    );
    for (kode, n) in k.ahli.iter().filter(|(_, n)| **n > 0) {
        d.pasangan(kode.nama(), &format!("{n} orang"));
    }
    for x in &k.dikeluarkan {
        let sebab = match x.sebab {
            Sebab::WafatLebihDulu => "wafat lebih dulu",
            Sebab::BukanMuslim => "bukan Muslim",
            Sebab::Bercerai => "sudah bercerai",
            Sebab::Perbuatan { .. } => "ada perkara pidana terkait yang wafat",
        };
        d.pasangan(x.kode.nama(), &format!("{} orang, {sebab}", x.jumlah));
    }
    let h = &k.harta;
    if h.tanpa_nilai {
        d.pasangan("Nilai harta", "Belum diisi, hasil berupa pecahan");
        return;
    }
    let mut uang = |nama: &str, n: u64| {
        if n > 0 {
            d.pasangan(nama, &rupiah(n));
        }
    };
    for a in &h.pribadi {
        uang(&format!("Harta sendiri: {}", a.jenis), a.nilai);
    }
    for n in &h.bersama {
        uang("Harta bersama pasangan", *n);
    }
    uang("Titipan milik orang lain", h.titipan);
    uang("Piutang, kemungkinan kembali", h.piutang_tertagih);
    uang("Piutang, ragu kembali", h.piutang_ragu);
    uang("Biaya pengobatan terakhir", h.biaya_sakit);
    uang("Biaya pemakaman", h.biaya_jenazah);
    for x in &h.hutang {
        let kepada = x.kepada.trim();
        uang(
            &if kepada.is_empty() {
                "Hutang".to_string()
            } else {
                format!("Hutang kepada {kepada}")
            },
            x.jumlah,
        );
    }
    for x in &h.wasiat {
        let untuk = x.penerima.trim();
        uang(
            &if untuk.is_empty() {
                "Wasiat".to_string()
            } else {
                format!("Wasiat untuk {untuk}")
            },
            x.jumlah,
        );
    }
    uang("Wasiat wajibah", h.wasiat_wajibah);
}

pub fn laporan(
    k: &KasusTersimpan,
    lembaga: Option<&Lembaga>,
    dibuat: &str,
) -> Result<Vec<u8>, Galat> {
    let profil = k.kasus.profil;
    let hasil = faraid_core::hitung(&k.kasus, profil);
    let p = hasil.pembagian().ok_or(Galat::TanpaPembagian)?;
    let judul = "Laporan pembagian warisan";
    let (mut d, logo) = mulai(judul, k, &hasil, lembaga, dibuat)?;
    d.pasangan("Status hasil", hasil.nama_status());
    if let Isi::Sementara { menunggu, .. } = &hasil.isi {
        d.jarak(4.0);
        d.tebal("Hasil ini sementara. Yang ditunggu:");
        for m in menunggu {
            d.teks(&format!("• {}", m.pesan));
        }
    }

    data(&mut d, &k.kasus);

    if let Some(h) = &p.harta {
        d.bab("Ringkasan harta");
        d.pasangan("Harta peninggalan", &rupiah(h.peninggalan));
        d.pasangan("Setelah biaya dan hutang", &rupiah(h.setelah_kewajiban));
        if !h.rincian_wasiat.is_empty() {
            d.pasangan("Batas wasiat", &rupiah(h.batas_wasiat));
            d.pasangan("Wasiat yang dijalankan", &rupiah(h.wasiat_dilaksanakan));
        }
        if h.wasiat_wajibah > 0 {
            d.pasangan("Wasiat wajibah", &rupiah(h.wasiat_wajibah));
        }
        d.pasangan("Warisan yang dibagi", &rupiah(h.warisan_bersih));
    }

    d.bab("Bagian ahli waris");
    let uang = |n: Option<u64>| n.map_or_else(|| "-".to_string(), rupiah);
    let mut baris: Vec<Vec<String>> = p
        .penerima
        .iter()
        .map(|x| {
            vec![
                format!("{} ({} orang)", x.nama, x.jumlah),
                x.pecahan_kelompok.to_string(),
                x.persen_kelompok.clone(),
                uang(x.rupiah_per_orang),
                uang(x.rupiah_kelompok),
            ]
        })
        .collect();
    if !p.sisa_belum_ditentukan.nol() {
        baris.push(vec![
            "Sisa, belum ditentukan penerimanya".into(),
            p.sisa_belum_ditentukan.to_string(),
            String::new(),
            String::new(),
            String::new(),
        ]);
    }
    d.tabel(
        &[
            Kolom {
                judul: "Ahli waris",
                bagian: 0.34,
                kanan: false,
            },
            Kolom {
                judul: "Bagian",
                bagian: 0.11,
                kanan: true,
            },
            Kolom {
                judul: "Persen",
                bagian: 0.13,
                kanan: true,
            },
            Kolom {
                judul: "Per orang",
                bagian: 0.21,
                kanan: true,
            },
            Kolom {
                judul: "Jumlah",
                bagian: 0.21,
                kanan: true,
            },
        ],
        &baris,
        false,
    );
    if let Some(s) = p.sisa_pembulatan.filter(|s| *s > 0) {
        d.jarak(4.0);
        d.samar(&format!("Sisa pembulatan: {}.", rupiah(s)));
    }
    d.jarak(8.0);
    for x in &p.penerima {
        d.tebal(&x.nama);
        d.teks(&x.alasan);
        d.samar(&format!("Aturan: {}", x.id_aturan.join(", ")));
        d.jarak(4.0);
    }

    if !p.terhalang.is_empty() {
        d.bab("Yang tidak menerima");
        for x in &p.terhalang {
            d.tebal(&format!("{} ({} orang)", x.nama, x.jumlah));
            d.teks(&x.alasan);
            d.samar(&format!("Aturan: {}", x.id_aturan));
            d.jarak(4.0);
        }
    }

    d.bab("Perhitungan");
    for l in &hasil.langkah {
        let nilai = match &l.sesudah {
            Some(Nilai::Rupiah(n)) => format!(": {}", rupiah(*n)),
            Some(Nilai::Pecahan(f)) => format!(": {f}"),
            None => String::new(),
        };
        d.tebal(&format!("{}. {}{nilai}", l.urutan, l.judul));
        d.teks(&l.kalimat);
        d.samar(&format!("Aturan: {}", l.id_aturan));
        d.jarak(4.0);
    }
    if !hasil.catatan.is_empty() {
        d.bab("Catatan");
        for c in &hasil.catatan {
            d.teks(&format!("• {} ({})", c.pesan, c.id_aturan));
        }
    }
    banding(&mut d, &k.kasus, profil);
    versi(&mut d, &hasil);
    Ok(d.selesai(judul, &format!("CAFaraid. {PENAFIAN}"), logo.as_ref()))
}

fn banding(d: &mut Dokumen, kasus: &Kasus, profil: Profil) {
    let b = faraid_core::bandingkan(kasus);
    d.bab("Rujukan lain");
    let ditolak: Vec<_> = b
        .hasil
        .iter()
        .filter(|h| h.pembagian().is_none())
        .map(|h| h.profil.nama())
        .collect();
    if !b.baris.iter().any(|x| x.berbeda) && ditolak.is_empty() {
        d.teks("Kelima rujukan memberi bagian yang sama untuk kasus ini.");
        return;
    }
    d.teks(&format!(
        "Laporan ini memakai {}. Rujukan lain memberi hasil yang berbeda:",
        profil.nama()
    ));
    d.jarak(4.0);
    let mut kolom = vec![Kolom {
        judul: "Ahli waris",
        bagian: 0.3,
        kanan: false,
    }];
    kolom.extend(Profil::SEMUA.iter().map(|p| Kolom {
        judul: p.nama(),
        bagian: 0.14,
        kanan: false,
    }));
    let isi: Vec<Vec<String>> = b
        .baris
        .iter()
        .map(|x| {
            core::iter::once(x.nama.clone())
                .chain(Profil::SEMUA.iter().map(|p| {
                    x.sel
                        .iter()
                        .find(|s| s.profil == *p)
                        .map_or_else(|| "-".into(), |s| s.teks.clone())
                }))
                .collect()
        })
        .collect();
    d.tabel(&kolom, &isi, false);
    d.jarak(4.0);
    for s in &b.penyebab {
        d.teks(&format!("• {s}"));
    }
}

pub fn catatan(
    k: &KasusTersimpan,
    sepakat: &Kesepakatan,
    lembaga: Option<&Lembaga>,
    dibuat: &str,
) -> Result<Vec<u8>, Galat> {
    let hasil = faraid_core::hitung(&k.kasus, k.kasus.profil);
    let dasar = dasar(&hasil)?;
    let pasangan = cocokkan(&dasar, sepakat)?;
    periksa_huruf(sepakat.baris.iter().map(|b| b.nama.as_str()))?;
    let judul = "Catatan musyawarah keluarga";
    let (mut d, logo) = mulai(judul, k, &hasil, lembaga, dibuat)?;
    d.pasangan("Warisan yang dibagi", &rupiah(dasar.warisan));
    d.bab("Bagian menurut perhitungan dan hasil kesepakatan");
    d.teks("KHI Pasal 183: para ahli waris dapat bersepakat melakukan perdamaian dalam pembagian harta warisan, setelah masing-masing menyadari bagiannya.");
    d.jarak(6.0);
    let sebut = |label: &str, nama: &str| {
        if nama.trim().is_empty() {
            label.to_string()
        } else {
            format!("{} ({label})", nama.trim())
        }
    };
    let mut baris: Vec<Vec<String>> = pasangan
        .iter()
        .map(|(o, b)| {
            vec![
                sebut(&o.label, &b.nama),
                o.pecahan.clone(),
                rupiah(o.asli),
                rupiah(b.rupiah),
            ]
        })
        .collect();
    if dasar.sisa > 0 {
        baris.push(vec![
            "Sisa yang belum dibagikan".into(),
            String::new(),
            rupiah(dasar.sisa),
            rupiah(0),
        ]);
    }
    baris.push(vec![
        "Jumlah".into(),
        String::new(),
        rupiah(dasar.warisan),
        rupiah(dasar.warisan),
    ]);
    d.tabel(
        &[
            Kolom {
                judul: "Ahli waris",
                bagian: 0.4,
                kanan: false,
            },
            Kolom {
                judul: "Bagian",
                bagian: 0.14,
                kanan: true,
            },
            Kolom {
                judul: "Menurut perhitungan",
                bagian: 0.23,
                kanan: true,
            },
            Kolom {
                judul: "Hasil kesepakatan",
                bagian: 0.23,
                kanan: true,
            },
        ],
        &baris,
        true,
    );
    d.bab("Tanda tangan");
    d.teks("Kami sudah mengetahui bagian masing-masing dan menyetujui hasil kesepakatan di atas.");
    let orang: Vec<_> = pasangan
        .iter()
        .map(|(o, b)| sebut(&o.label, &b.nama))
        .collect();
    d.tanda_tangan(&orang);
    d.pasangan(
        "Tempat dan tanggal",
        "................................................",
    );
    d.jarak(4.0);
    d.samar(&format!(
        "Mesin hitung {}, aturan {}. {PENAFIAN}",
        hasil.versi_engine, hasil.versi_aturan
    ));
    Ok(d.selesai(judul, &format!("CAFaraid. {PENAFIAN}"), logo.as_ref()))
}
