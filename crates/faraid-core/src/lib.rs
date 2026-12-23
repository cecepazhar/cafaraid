//! CAFaraid inheritance engine.
//!
//! Pure functions, exact fractions, no I/O, no clock, no floats. When the rules file does
//! not cover a case the engine answers `TidakDidukung`; it never guesses.

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::float_arithmetic,
    clippy::disallowed_types,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable
)]

pub mod aturan;
pub mod bagi;
pub mod banding;
pub mod harta;
pub mod json;
pub mod model;
pub mod pecahan;
mod saring;
pub mod tanya;
pub mod telusur;

pub use banding::bandingkan;
pub use model::*;
pub use pecahan::Pecahan;
pub use tanya::pertanyaan_berikutnya;

use bagi::HasilBagi;
use harta::HasilHarta;
use pecahan::DiLuarJangkauan;
use telusur::{Telusur, rupiah};

pub const VERSI_ENGINE: &str = env!("CARGO_PKG_VERSION");

/// Reason code used when a build hides numbers that come from unapproved rules.
pub const BELUM_DIREVIEW: &str = "BELUM-DIREVIEW";

/// Does this build show numbers from draft rules?
pub const fn menampilkan_draf() -> bool {
    cfg!(feature = "aturan-draf")
}

pub fn hitung(kasus: &Kasus, profil: Profil) -> Hasil {
    let mut telusur = Telusur::default();
    let isi =
        hitung_isi(kasus, profil, &mut telusur).unwrap_or_else(|DiLuarJangkauan| Isi::InputSalah {
            kesalahan: vec![Kesalahan {
                kolom: "harta".into(),
                pesan: "Angka terlalu besar untuk dihitung.".into(),
            }],
        });
    let disetujui = telusur
        .dipakai
        .iter()
        .all(|id| aturan::status(id, profil) == StatusReview::Disetujui);
    let mut hasil = Hasil {
        versi_engine: VERSI_ENGINE.into(),
        versi_aturan: aturan::VERSI_ATURAN.into(),
        profil,
        status_review: if disetujui {
            StatusReview::Disetujui
        } else {
            StatusReview::Draf
        },
        isi,
        langkah: telusur.langkah,
        catatan: telusur.catatan,
    };
    let berangka = matches!(
        hasil.isi,
        Isi::Final { .. } | Isi::Sementara { .. } | Isi::HartaTidakCukup { .. }
    );
    if berangka && !disetujui && !menampilkan_draf() {
        hasil.isi = Isi::TidakDidukung {
            alasan: vec![Alasan {
                id_aturan: BELUM_DIREVIEW.into(),
                pesan: format!(
                    "Aturan {} belum direview pakar, jadi hasilnya belum ditampilkan.",
                    profil.nama()
                ),
            }],
        };
    }
    // A refusal carries no number at all, not even in the trace.
    if matches!(
        hasil.isi,
        Isi::TidakDidukung { .. } | Isi::InputSalah { .. }
    ) {
        hasil.langkah.clear();
        hasil.catatan.clear();
    }
    hasil
}

fn hitung_isi(
    kasus: &Kasus,
    profil: Profil,
    telusur: &mut Telusur,
) -> Result<Isi, DiLuarJangkauan> {
    let kesalahan = saring::periksa(kasus);
    if !kesalahan.is_empty() {
        return Ok(Isi::InputSalah { kesalahan });
    }

    // Estate first in the trace; a refusal below clears it again.
    let harta = if tanya::tanpa_nilai(kasus) {
        None
    } else {
        Some(harta::hitung_harta(&kasus.harta, profil, telusur)?)
    };
    let saringan = saring::saring(kasus, profil, telusur);
    if !saringan.tolak.is_empty() {
        // Report every reason the family itself is refused, so fixing one does not reveal
        // the next. Reasons met later, while dividing, would depend on how a relative was
        // entered (counted or only ticked), so they stay out.
        let mut alasan = saringan.tolak;
        if let HasilBagi::Tolak(lain) =
            bagi::bagi(&saringan.jumlah, profil, &mut Telusur::default())?
        {
            alasan.extend(
                lain.into_iter()
                    .filter(|a| matches!(a.id_aturan.as_str(), "X-01" | "X-02" | "X-03")),
            );
        }
        return Ok(Isi::TidakDidukung { alasan });
    }
    let harta = match harta {
        Some(HasilHarta::TidakCukup {
            peninggalan,
            kekurangan,
        }) => {
            return Ok(Isi::HartaTidakCukup {
                peninggalan,
                kekurangan,
            });
        }
        Some(HasilHarta::Siap(r)) => Some(r),
        None => None,
    };

    for q in &kasus.belum_tahu {
        let hanya_catatan = matches!(q, Pertanyaan::A3 | Pertanyaan::C1 | Pertanyaan::C3);
        if !hanya_catatan && tanya::perlu(kasus, *q) {
            telusur.menunggu.push(Alasan {
                id_aturan: format!("{q:?}"),
                pesan: tanya::akibat_belum_tahu(*q).into(),
            });
        }
    }

    let bagian = match bagi::bagi(&saringan.jumlah, profil, telusur)? {
        HasilBagi::Tolak(alasan) => return Ok(Isi::TidakDidukung { alasan }),
        HasilBagi::Ada(b) => b,
    };

    let bersih = harta.as_ref().map(|h| h.warisan_bersih);
    let mut penerima = Vec::new();
    let mut dibagikan: u64 = 0;
    for g in bagian.kelompok {
        let per_orang = g.pecahan.bagi_orang(g.jumlah)?;
        let rupiah_per_orang = bersih.map(|b| per_orang.lantai_dari(b)).transpose()?;
        let rupiah_kelompok = rupiah_per_orang
            .map(|r| r.checked_mul(u64::from(g.jumlah)).ok_or(DiLuarJangkauan))
            .transpose()?;
        dibagikan = dibagikan
            .checked_add(rupiah_kelompok.unwrap_or(0))
            .ok_or(DiLuarJangkauan)?;
        penerima.push(Penerima {
            kode: g.kode,
            nama: g.kode.nama().into(),
            jumlah: g.jumlah,
            pecahan_kelompok: g.pecahan,
            pecahan_per_orang: per_orang,
            persen_kelompok: g.pecahan.persen()?,
            persen_per_orang: per_orang.persen()?,
            permil_kelompok: u32::try_from(g.pecahan.skala(1000)?).map_err(|_| DiLuarJangkauan)?,
            rupiah_per_orang,
            rupiah_kelompok,
            id_aturan: g.id_aturan.into_iter().map(String::from).collect(),
            alasan: g.alasan,
        });
    }
    let sisa_pembulatan = match bersih {
        None => None,
        Some(b) => {
            let belum = if bagian.sisa.nol() {
                0
            } else {
                bagian.sisa.lantai_dari(b)?
            };
            Some(
                b.checked_sub(dibagikan)
                    .and_then(|s| s.checked_sub(belum))
                    .ok_or(DiLuarJangkauan)?,
            )
        }
    };
    if let Some(s) = sisa_pembulatan
        && s > 0
    {
        telusur.catat(
            "BL-01",
            format!(
                "Sisa pembulatan {} tidak dibagikan otomatis. Keluarga dapat memusyawarahkannya.",
                rupiah(s)
            ),
        );
    }

    let mut terhalang = saringan.keluar;
    terhalang.extend(bagian.terhalang);
    let pembagian = Pembagian {
        harta,
        penerima,
        terhalang,
        sisa_belum_ditentukan: bagian.sisa,
        sisa_pembulatan,
    };
    let menunggu = core::mem::take(&mut telusur.menunggu);
    Ok(if menunggu.is_empty() {
        Isi::Final { pembagian }
    } else {
        Isi::Sementara {
            pembagian,
            menunggu,
        }
    })
}
