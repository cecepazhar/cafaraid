//! Side by side comparison of the five profiles.

use crate::model::{Hasil, Isi, Kasus, Kode, Profil};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sel {
    pub profil: Profil,
    pub teks: String,
    /// Differs from the profile the user chose.
    pub berbeda: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Baris {
    pub kode: Kode,
    pub nama: String,
    pub sel: Vec<Sel>,
    pub berbeda: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Perbandingan {
    pub hasil: Vec<Hasil>,
    pub baris: Vec<Baris>,
    pub penyebab: Vec<String>,
}

/// Rules that explain a difference, in the order they should be mentioned.
const PEMBEDA: &[&str] = &[
    "X-01", "X-02", "X-03", "X-04", "X-05", "X-06", "X-07", "X-08", "MS-03", "HJ-07", "HJ-06",
    "SI-05", "MS-01", "MS-02", "RD-01", "RD-02", "RD-03", "P-05",
];

fn aturan_dipakai(h: &Hasil) -> BTreeSet<&str> {
    let mut s: BTreeSet<&str> = h
        .langkah
        .iter()
        .map(|l| l.id_aturan.as_str())
        .chain(h.catatan.iter().map(|c| c.id_aturan.as_str()))
        .collect();
    match &h.isi {
        Isi::TidakDidukung { alasan }
        | Isi::Sementara {
            menunggu: alasan, ..
        } => {
            s.extend(alasan.iter().map(|a| a.id_aturan.as_str()));
        }
        _ => {}
    }
    s
}

fn isi_sel(h: &Hasil, k: Kode) -> String {
    match &h.isi {
        Isi::TidakDidukung { .. } => "Belum didukung".into(),
        Isi::HartaTidakCukup { .. } => "Harta tidak cukup".into(),
        Isi::InputSalah { .. } => "Isian belum benar".into(),
        Isi::Final { pembagian: p } | Isi::Sementara { pembagian: p, .. } => {
            p.penerima.iter().find(|x| x.kode == k).map_or_else(
                || "Tidak menerima".into(),
                |x| {
                    if x.pecahan_kelompok.nol() {
                        "0".into()
                    } else {
                        x.pecahan_kelompok.to_string()
                    }
                },
            )
        }
    }
}

pub fn bandingkan(kasus: &Kasus) -> Perbandingan {
    let hasil: Vec<Hasil> = Profil::SEMUA
        .iter()
        .map(|p| crate::hitung(kasus, *p))
        .collect();
    let mut kode = BTreeSet::new();
    for h in &hasil {
        if let Some(p) = h.pembagian() {
            kode.extend(p.penerima.iter().map(|x| x.kode));
            kode.extend(p.terhalang.iter().map(|x| x.kode));
        }
    }
    let mut baris = Vec::new();
    for k in kode {
        let teks: Vec<(Profil, String)> = hasil.iter().map(|h| (h.profil, isi_sel(h, k))).collect();
        let acuan = teks
            .iter()
            .find(|(p, _)| *p == kasus.profil)
            .map(|(_, t)| t.clone())
            .unwrap_or_default();
        let sel: Vec<Sel> = teks
            .into_iter()
            .map(|(profil, teks)| Sel {
                profil,
                berbeda: teks != acuan,
                teks,
            })
            .collect();
        baris.push(Baris {
            kode: k,
            nama: k.nama().into(),
            berbeda: sel.iter().any(|s| s.berbeda),
            sel,
        });
    }
    let mut penyebab = Vec::new();
    if baris.iter().any(|b| b.berbeda)
        || hasil
            .windows(2)
            .any(|w| matches!(w, [a, b] if a.nama_status() != b.nama_status()))
    {
        let dipakai: Vec<BTreeSet<&str>> = hasil.iter().map(aturan_dipakai).collect();
        for id in PEMBEDA {
            let n = dipakai.iter().filter(|s| s.contains(id)).count();
            if n > 0
                && n < Profil::SEMUA.len()
                && let Some(a) = crate::aturan::cari(id)
            {
                penyebab.push(a.penjelasan.to_string());
            }
        }
        // Only the Hanbali school keeps this grandmother when the father is alive.
        let nenek = baris.iter().find(|b| b.kode == Kode::GMp);
        if kasus.ahli.get(&Kode::F).copied().unwrap_or(0) > 0
            && nenek.is_some_and(|b| b.berbeda || b.sel.iter().any(|s| s.teks != "Tidak menerima"))
        {
            penyebab.push(
                "Di Hanbali, nenek dari ayah tetap menerima bagian walaupun ayah masih hidup."
                    .into(),
            );
        }
    }
    Perbandingan {
        hasil,
        baris,
        penyebab,
    }
}
