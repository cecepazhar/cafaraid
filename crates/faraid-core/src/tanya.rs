//! Which wizard question is worth asking next.
//!
//! A question is skipped only when no answer can change the result in any of the five
//! profiles. `tests/pertanyaan.rs` proves that by brute force.

use crate::bagi::Jumlah;
use crate::model::{Kasus, Kode, Pertanyaan, Profil};
use crate::saring::{jumlah_efektif, kerabat_ayah_terhalang};
use serde::Serialize;

pub const URUTAN: [Pertanyaan; 18] = {
    use Pertanyaan::*;
    [
        A1, A2, A3, B1, B2, B3, B4, B5, B6, B7, B8, C1, C2, C3, C4, D1, D2, D3,
    ]
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tanya {
    pub id: Pertanyaan,
    /// Fields of `Kasus` this screen should show.
    pub kolom: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ButirRencana {
    pub id: Pertanyaan,
    pub kelompok: &'static str,
    pub perlu: bool,
    pub dijawab: bool,
    pub belum_tahu: bool,
    /// What follows when the answer is "belum tahu".
    pub akibat: &'static str,
}

fn ada(j: &Jumlah, k: Kode) -> bool {
    j.get(&k).copied().unwrap_or(0) > 0
}

fn di_semua(kasus: &Kasus, profil: &[Profil], uji: impl Fn(&Jumlah) -> bool) -> bool {
    profil.iter().all(|p| uji(&jumlah_efektif(kasus, *p)))
}

fn saudara_tidak_berpengaruh(kasus: &Kasus) -> bool {
    use Kode::{D, F, M, S, SD, SS};
    let orang_tua_diketahui = !kasus.belum_tahu.contains(&Pertanyaan::B2);
    di_semua(kasus, &Profil::SEMUA, |j| {
        let tanpa_ibu = orang_tua_diketahui && !ada(j, M);
        ada(j, S) || ada(j, SS) || (ada(j, F) && (ada(j, D) || ada(j, SD) || tanpa_ibu))
    })
}

fn ayah_dan_ibu_ada(kasus: &Kasus) -> bool {
    di_semua(kasus, &Profil::SEMUA, |j| {
        ada(j, Kode::F) && ada(j, Kode::M)
    })
}

/// The four schools need the exact relatives; KHI only needs to know whether any exist.
fn rincian_kerabat_ayah_perlu(kasus: &Kasus) -> bool {
    !di_semua(kasus, &Profil::MAZHAB, kerabat_ayah_terhalang)
}

pub fn tanpa_nilai(kasus: &Kasus) -> bool {
    kasus.harta.tanpa_nilai || kasus.belum_tahu.contains(&Pertanyaan::C1)
}

pub fn perlu(kasus: &Kasus, q: Pertanyaan) -> bool {
    use Pertanyaan::{A1, A2, A3, B1, B2, B3, B4, B5, B6, B7, B8, C1, C2, C3, C4, D1, D2, D3};
    if kasus.pewaris.muslim == Some(false) {
        return matches!(q, A1 | A2);
    }
    match q {
        A1 | A2 | A3 | B1 | B2 | B3 | B4 | B8 | C1 => true,
        B5 => !saudara_tidak_berpengaruh(kasus),
        B6 => !ayah_dan_ibu_ada(kasus),
        B7 => rincian_kerabat_ayah_perlu(kasus),
        C2 => !tanpa_nilai(kasus) && (ada(&kasus.ahli, Kode::H) || ada(&kasus.ahli, Kode::W)),
        C3 | C4 | D1 | D2 | D3 => !tanpa_nilai(kasus),
    }
}

fn kolom(kasus: &Kasus, q: Pertanyaan) -> Vec<String> {
    use Pertanyaan::{B4, B5, B6, B7, B8};
    let daftar: Vec<&str> = match q {
        B4 => vec!["SS", "SD", "cucu_dari_anak_perempuan"],
        B5 => vec!["FB", "FS", "CB", "CS", "U"],
        B6 => {
            let ayah = di_semua(kasus, &Profil::SEMUA, |j| ada(j, Kode::F));
            let ibu = di_semua(kasus, &Profil::SEMUA, |j| ada(j, Kode::M));
            let mut k = Vec::new();
            if !ayah {
                k.push("GF");
            }
            if !ibu {
                k.extend(["GMm", "GMp"]);
            }
            k
        }
        B7 => vec!["NB", "NA", "PB", "PA", "QB", "QA", "kerabat_jauh"],
        B8 => {
            let mut k = vec![
                "janin",
                "orang_hilang",
                "ahli_waris_wafat_kemudian",
                "wafat_bersamaan",
                "bukan_muslim",
                "masa_iddah",
                "talak_saat_sakit",
                "anak_angkat",
                "anak_luar_kawin",
                "putusan_pidana",
                "khuntsa",
                "cicit",
                "buyut",
            ];
            if !rincian_kerabat_ayah_perlu(kasus) {
                k.extend(["laki_laki_pihak_ayah", "kerabat_jauh"]);
            }
            k
        }
        _ => Vec::new(),
    };
    daftar.into_iter().map(String::from).collect()
}

pub fn pertanyaan(kasus: &Kasus, id: Pertanyaan) -> Tanya {
    Tanya {
        id,
        kolom: kolom(kasus, id),
    }
}

/// `None` means every relevant question has an answer: show the review screen.
pub fn pertanyaan_berikutnya(kasus: &Kasus) -> Option<Tanya> {
    URUTAN
        .into_iter()
        .find(|q| perlu(kasus, *q) && !kasus.dijawab.contains(q))
        .map(|q| pertanyaan(kasus, q))
}

pub fn rencana(kasus: &Kasus) -> Vec<ButirRencana> {
    use Pertanyaan::{A1, A2, A3, C1, C2, C3, C4, D1, D2, D3};
    URUTAN
        .into_iter()
        .map(|id| ButirRencana {
            id,
            kelompok: match id {
                A1 | A2 | A3 => "almarhum",
                C1 | C2 | C3 | C4 => "harta",
                D1 | D2 | D3 => "kewajiban",
                _ => "keluarga",
            },
            perlu: perlu(kasus, id),
            dijawab: kasus.dijawab.contains(&id),
            belum_tahu: kasus.belum_tahu.contains(&id),
            akibat: akibat_belum_tahu(id),
        })
        .collect()
}

/// What the result is still waiting for when the user answered "belum tahu".
pub fn akibat_belum_tahu(q: Pertanyaan) -> &'static str {
    use Pertanyaan::{A1, A2, A3, B1, B2, B3, B4, B5, B6, B7, B8, C1, C2, C3, C4, D1, D2, D3};
    match q {
        A1 => "Jenis kelamin almarhum belum diketahui.",
        A2 => "Agama almarhum belum diketahui.",
        A3 => "Tanggal wafat belum diketahui. Ini tidak mengubah hitungan.",
        B1 => "Suami atau istri belum pasti. Hasil dihitung seolah-olah tidak ada.",
        B2 => "Keberadaan ayah atau ibu belum pasti. Hasil dihitung seolah-olah sudah wafat.",
        B3 => "Jumlah anak belum pasti. Hasil dihitung seolah-olah tidak ada.",
        B4 => {
            "Cucu dari anak yang wafat lebih dulu belum pasti. Hasil dihitung seolah-olah tidak ada."
        }
        B5 => "Jumlah saudara belum pasti. Hasil dihitung seolah-olah tidak ada.",
        B6 => "Keberadaan kakek atau nenek belum pasti. Hasil dihitung seolah-olah sudah wafat.",
        B7 => {
            "Kerabat laki-laki dari pihak ayah belum pasti. Hasil dihitung seolah-olah tidak ada."
        }
        B8 => "Keadaan khusus belum pasti. Hasil dihitung seolah-olah tidak ada.",
        C1 => "Nilai harta belum diketahui. Hasil tampil sebagai pecahan saja.",
        C2 => "Harta bersama belum diketahui dan belum dihitung.",
        C3 => "Titipan belum diketahui. Keluarkan dari harta bila nanti ditemukan.",
        C4 => "Piutang belum diketahui dan belum dihitung.",
        D1 => "Biaya pengobatan dan pemakaman belum diketahui dan belum dipotong.",
        D2 => "Hutang belum diketahui dan belum dipotong.",
        D3 => "Wasiat belum diketahui dan belum dipotong.",
    }
}
