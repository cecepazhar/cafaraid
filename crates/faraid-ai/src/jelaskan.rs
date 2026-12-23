//! "Jelaskan dengan AI": relations, fractions, reasons, and rule IDs go out. Names and amounts do not.

use crate::{Galat, tanpa_pagar, unsur::termasuk};
use faraid_core::{Kasus, hitung};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Above this many people each group gets one label, so the answer still fits.
const MAKS_ORANG: u32 = 20;

/// The exact text that is shown to the user and then sent.
pub fn muatan(kasus: &Kasus) -> Result<String, Galat> {
    // The engine sees a copy without a name or an amount, so neither can reach its sentences.
    let mut k = kasus.clone();
    k.pewaris.nama = String::new();
    k.pewaris.tanggal_wafat = None;
    k.harta = faraid_core::Harta {
        tanpa_nilai: true,
        ..Default::default()
    };
    // A dropped estate must not change who inherits what. If it does, there is nothing safe to send.
    let asli = hitung(kasus, kasus.profil);
    let hasil = hitung(&k, k.profil);
    let (Some(a), Some(p)) = (asli.pembagian(), hasil.pembagian()) else {
        return Err(Galat::TanpaHasil);
    };
    let bagian = |p: &faraid_core::Pembagian| -> Vec<_> {
        p.penerima
            .iter()
            .map(|x| (x.kode, x.jumlah, x.pecahan_per_orang.to_string()))
            .collect()
    };
    if p.penerima.is_empty() || bagian(a) != bagian(p) {
        return Err(Galat::TanpaHasil);
    }
    let ramai = p.penerima.iter().map(|x| x.jumlah).sum::<u32>() > MAKS_ORANG;
    let penerima: Vec<Value> = p
        .penerima
        .iter()
        .flat_map(|x| {
            let n = if ramai { 1 } else { x.jumlah };
            (1..=n).map(move |i| {
                let label = if n == 1 {
                    x.nama.clone()
                } else {
                    format!("{} {i}", x.nama)
                };
                json!({"label": label, "pecahan": x.pecahan_per_orang.to_string(),
                       "alasan": [x.alasan], "aturan": x.id_aturan})
            })
        })
        .collect();
    let terhalang: Vec<Value> = p
        .terhalang
        .iter()
        .map(|x| json!({"label": x.nama, "alasan": x.alasan, "aturan": [x.id_aturan]}))
        .collect();
    let isi =
        json!({"rujukan": k.profil.nama(), "penerima": penerima, "tidak_menerima": terhalang});
    Ok(serde_json::to_string_pretty(&isi).expect("plain JSON"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PenjelasanOrang {
    pub label: String,
    pub pecahan: String,
    pub penjelasan: String,
    #[serde(default)]
    pub aturan: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Penjelasan {
    pub ringkasan: String,
    pub penerima: Vec<PenjelasanOrang>,
}

pub fn periksa(muatan: &str, jawaban: &str) -> Result<Penjelasan, Galat> {
    let tolak = |_| Galat::JawabanDitolak;
    let data: Value = serde_json::from_str(muatan).map_err(tolak)?;
    let j: Penjelasan = serde_json::from_str(tanpa_pagar(jawaban)).map_err(tolak)?;
    let mut sisa: BTreeMap<&str, &Value> = data["penerima"]
        .as_array()
        .ok_or(Galat::JawabanDitolak)?
        .iter()
        .filter_map(|o| Some((o["label"].as_str()?, o)))
        .collect();
    let lengkap = !sisa.is_empty() && sisa.len() == j.penerima.len();
    if !lengkap || j.ringkasan.trim().is_empty() || !termasuk(&j.ringkasan, muatan) {
        return Err(Galat::JawabanDitolak);
    }
    for o in &j.penerima {
        let sumber = sisa.remove(o.label.as_str()).ok_or(Galat::JawabanDitolak)?;
        let teks = format!("{} {}", o.penjelasan, o.aturan.join(" "));
        // Each explanation may only use the numbers and rules of that very person.
        if sumber["pecahan"].as_str() != Some(&o.pecahan)
            || o.penjelasan.trim().is_empty()
            || !termasuk(&teks, &sumber.to_string())
        {
            return Err(Galat::JawabanDitolak);
        }
    }
    Ok(j)
}
