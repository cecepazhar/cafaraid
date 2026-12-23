//! Validation and screening, sections 1 and 3 of the rules file.

use crate::bagi::{Jumlah, KERABAT_AYAH};
use crate::harta::RUPIAH_MAKS;
use crate::model::{
    Alasan, Dikeluarkan, Jenis, JenisPerbuatan, Kasus, Kesalahan, Kode, Profil, Sebab, Tahap,
    Terhalang, VERSI_SKEMA,
};
use crate::telusur::Telusur;

fn salah(kolom: &str, pesan: &str) -> Kesalahan {
    Kesalahan {
        kolom: kolom.into(),
        pesan: pesan.into(),
    }
}

fn hitung(kasus: &Kasus, k: Kode) -> u32 {
    kasus.ahli.get(&k).copied().unwrap_or(0)
}

pub fn periksa(kasus: &Kasus) -> Vec<Kesalahan> {
    let mut e = Vec::new();
    if kasus.versi_skema != VERSI_SKEMA {
        e.push(salah("versi_skema", "Versi berkas kasus tidak dikenal."));
    }
    match kasus.pewaris.jenis {
        None => e.push(salah(
            "pewaris.jenis",
            "Jenis kelamin almarhum belum diisi.",
        )),
        Some(Jenis::LakiLaki) if hitung(kasus, Kode::H) > 0 => {
            e.push(salah("ahli.H", "Almarhum laki-laki tidak mempunyai suami."));
        }
        Some(Jenis::Perempuan) if hitung(kasus, Kode::W) > 0 => {
            e.push(salah("ahli.W", "Almarhumah tidak mempunyai istri."));
        }
        Some(_) => {}
    }
    if kasus.pewaris.muslim.is_none() {
        e.push(salah("pewaris.muslim", "Agama almarhum belum diisi."));
    }
    for (k, n) in &kasus.ahli {
        if *n > k.maksimum() {
            e.push(salah(
                &format!("ahli.{}", k.sebagai_teks()),
                &format!("{} paling banyak {} orang.", k.nama(), k.maksimum()),
            ));
        }
        let keluar = kasus
            .dikeluarkan
            .iter()
            .filter(|d| d.kode == *k)
            .fold(0u32, |t, d| t.saturating_add(d.jumlah));
        if keluar > *n {
            e.push(salah(
                "dikeluarkan",
                &format!(
                    "{}: jumlah yang dikeluarkan melebihi jumlah orangnya.",
                    k.nama()
                ),
            ));
        }
    }
    for d in &kasus.dikeluarkan {
        if d.jumlah > 0 && hitung(kasus, d.kode) == 0 {
            e.push(salah(
                "dikeluarkan",
                &format!("{} tidak ada dalam daftar keluarga.", d.kode.nama()),
            ));
        }
        if d.sebab == Sebab::Bercerai && !matches!(d.kode, Kode::H | Kode::W) {
            e.push(salah(
                "dikeluarkan",
                "Hanya suami atau istri yang dapat ditandai bercerai.",
            ));
        }
    }
    let h = &kasus.harta;
    let pasangan = hitung(kasus, Kode::H).saturating_add(hitung(kasus, Kode::W));
    if pasangan == 0 && h.bersama.iter().any(|n| *n > 0) {
        e.push(salah(
            "harta.bersama",
            "Pasangan sudah tidak ada, jadi harta bersama harus 0.",
        ));
    }
    let nominal = h
        .pribadi
        .iter()
        .map(|a| a.nilai)
        .chain(h.bersama.iter().copied())
        .chain([
            h.titipan,
            h.piutang_tertagih,
            h.piutang_ragu,
            h.biaya_sakit,
            h.biaya_jenazah,
            h.wasiat_wajibah,
            h.hibah_anak,
        ])
        .chain(h.hutang.iter().map(|x| x.jumlah))
        .chain(h.wasiat.iter().map(|x| x.jumlah));
    for n in nominal {
        if n > RUPIAH_MAKS {
            e.push(salah("harta", "Nominal terlalu besar."));
            break;
        }
    }
    e
}

/// What screening one excluded person means for a profile.
enum Putusan {
    Keluar(&'static str, &'static str),
    TetapBerhak(&'static str),
    Tolak(&'static str),
}

fn putuskan(d: &Dikeluarkan, profil: Profil) -> Putusan {
    match d.sebab {
        Sebab::WafatLebihDulu => Putusan::Keluar("P-02", "wafat lebih dulu dari pewaris"),
        Sebab::BukanMuslim => Putusan::Keluar("P-03", "bukan Muslim"),
        Sebab::Bercerai => Putusan::Keluar("P-04", "sudah bercerai"),
        Sebab::Perbuatan {
            perbuatan,
            putusan_tetap,
        } => {
            if profil == Profil::Khi {
                match (putusan_tetap, perbuatan) {
                    (false, _) => Putusan::TetapBerhak(
                        "KHI mensyaratkan putusan hakim berkekuatan tetap. Tanpa putusan itu, orang ini tetap dihitung sebagai ahli waris.",
                    ),
                    (true, JenisPerbuatan::PembunuhanTidakSengaja) => {
                        Putusan::Tolak("Pembunuhan tidak sengaja menunggu pakar.")
                    }
                    (true, _) => {
                        Putusan::Keluar("P-05", "terhalang oleh putusan hakim berkekuatan tetap")
                    }
                }
            } else {
                match perbuatan {
                    JenisPerbuatan::PembunuhanSengaja => {
                        Putusan::Keluar("P-05", "terhalang karena membunuh pewaris")
                    }
                    JenisPerbuatan::PembunuhanTidakSengaja => Putusan::Tolak(
                        "Pembunuhan tidak sengaja dinilai berbeda antar mazhab dan menunggu pakar.",
                    ),
                    JenisPerbuatan::Lain => {
                        Putusan::Tolak("Akibat perbuatan ini menurut empat mazhab menunggu pakar.")
                    }
                }
            }
        }
    }
}

/// People who can still inherit under `profil`.
pub fn jumlah_efektif(kasus: &Kasus, profil: Profil) -> Jumlah {
    let mut j = kasus.ahli.clone();
    for d in &kasus.dikeluarkan {
        if matches!(putuskan(d, profil), Putusan::Keluar(..))
            && let Some(n) = j.get_mut(&d.kode)
        {
            *n = n.saturating_sub(d.jumlah);
        }
    }
    j
}

pub struct Saringan {
    pub jumlah: Jumlah,
    pub keluar: Vec<Terhalang>,
    pub tolak: Vec<Alasan>,
}

pub fn saring(kasus: &Kasus, profil: Profil, telusur: &mut Telusur) -> Saringan {
    let mut tolak = Vec::new();
    let mut tambah = |id: &'static str, pesan: &str| {
        tolak.push(Alasan {
            id_aturan: id.into(),
            pesan: pesan.into(),
        });
    };
    if kasus.pewaris.muslim == Some(false) {
        tambah(
            "P-01",
            "Aplikasi ini hanya menghitung warisan almarhum yang beragama Islam.",
        );
    }
    let k = &kasus.keadaan;
    for (ya, pesan) in [
        (
            k.janin,
            "Ada yang sedang hamil. Cara menahan bagian janin menunggu pakar.",
        ),
        (
            k.orang_hilang,
            "Ada ahli waris yang tidak diketahui keberadaannya. Pengadilan Agama dapat menetapkan statusnya.",
        ),
        (
            k.wafat_bersamaan,
            "Ada yang wafat bersamaan dengan almarhum. Konsultasikan urutannya.",
        ),
        (
            k.ahli_waris_wafat_kemudian,
            "Ada ahli waris yang wafat sebelum harta dibagi. Hitung sebagai dua kasus berurutan.",
        ),
        (
            k.khuntsa,
            "Ada ahli waris yang jenis kelaminnya belum jelas. Konsultasikan dengan ahli.",
        ),
        (
            k.masa_iddah,
            "Ada pasangan yang sedang dalam masa cerai (iddah). Hak warisnya menunggu pakar.",
        ),
        (
            k.talak_saat_sakit,
            "Ada talak saat almarhum sakit parah. Hak warisnya menunggu pakar.",
        ),
        (
            k.anak_luar_kawin,
            "Ada anak di luar perkawinan. Hak warisnya menunggu pakar.",
        ),
    ] {
        if ya {
            tambah("P-06", pesan);
        }
    }

    let mut keluar = Vec::new();
    for d in kasus.dikeluarkan.iter().filter(|d| d.jumlah > 0) {
        match putuskan(d, profil) {
            Putusan::Keluar(id, sebab) => {
                let alasan = format!("{} tidak menerima karena {sebab}.", d.kode.nama());
                telusur.langkah(
                    Tahap::AhliWaris,
                    id,
                    d.kode.nama(),
                    alasan.clone(),
                    None,
                    None,
                );
                keluar.push(Terhalang {
                    kode: d.kode,
                    nama: d.kode.nama().into(),
                    jumlah: d.jumlah,
                    penghalang: Vec::new(),
                    id_aturan: id.into(),
                    alasan,
                });
            }
            Putusan::TetapBerhak(pesan) => {
                telusur.catat("P-05", format!("{}: {pesan}", d.kode.nama()))
            }
            Putusan::Tolak(pesan) => tambah("P-06", pesan),
        }
    }
    let jumlah = jumlah_efektif(kasus, profil);
    for pesan in kerabat_lain(kasus, &jumlah, profil) {
        tolak.push(pesan);
    }
    if kasus.keadaan.anak_angkat {
        telusur.catat("E-06", "Anak angkat bukan ahli waris. Di KHI, anak angkat dapat menerima wasiat wajibah paling banyak sepertiga.".into());
    }
    Saringan {
        jumlah,
        keluar,
        tolak,
    }
}

/// Is there certainly an heir who takes the residue?
pub fn ada_penerima_sisa(j: &Jumlah) -> bool {
    kerabat_ayah_terhalang(j)
        || KERABAT_AYAH
            .iter()
            .any(|k| j.get(k).copied().unwrap_or(0) > 0)
}

/// Rule HJ-12 seen from the relatives on the father's side.
pub fn kerabat_ayah_terhalang(j: &Jumlah) -> bool {
    use Kode::{CB, CS, D, F, FB, FS, GF, S, SD, SS};
    let ada = |k: Kode| j.get(&k).copied().unwrap_or(0) > 0;
    [S, SS, F, GF, FB, CB].iter().any(|k| ada(*k)) || ((ada(FS) || ada(CS)) && (ada(D) || ada(SD)))
}

fn kerabat_lain(kasus: &Kasus, j: &Jumlah, profil: Profil) -> Vec<Alasan> {
    let x = &kasus.kerabat_lain;
    let ada = |k: Kode| j.get(&k).copied().unwrap_or(0) > 0;
    let khi = profil == Profil::Khi;
    let mut keluar = Vec::new();
    let mut tolak = |id: &str, siapa: &str| {
        let pesan = crate::aturan::cari(id).map_or("", |a| a.penjelasan);
        keluar.push(Alasan {
            id_aturan: id.into(),
            pesan: format!("{siapa}. {pesan}"),
        });
    };
    if x.cucu_dari_anak_perempuan > 0 && (khi || !ada_penerima_sisa(j)) {
        tolak(
            if khi { "X-01" } else { "L-01" },
            "Ada cucu dari anak perempuan",
        );
    }
    if x.cicit && (khi || !(ada(Kode::S) || ada(Kode::SS))) {
        tolak(if khi { "X-01" } else { "L-01" }, "Ada cicit");
    }
    if x.buyut && (khi || !(ada(Kode::F) && ada(Kode::M))) {
        tolak("L-01", "Ada buyut");
    }
    if x.kerabat_jauh && (khi || !ada_penerima_sisa(j)) {
        tolak("L-01", "Ada kerabat jauh");
    }
    if x.laki_laki_pihak_ayah && (khi || !kerabat_ayah_terhalang(j)) {
        tolak(
            if khi { "X-04" } else { "L-01" },
            "Ada keponakan, paman, atau sepupu dari pihak ayah yang belum dirinci",
        );
    }
    keluar
}
