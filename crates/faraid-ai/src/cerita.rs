//! "Isi dari cerita": the model copies facts, with a quote for each. It never decides anything.

use crate::{Galat, tanpa_pagar};
use faraid_core::Kode;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const MAKS_HURUF: usize = 4000;

#[derive(Debug, Clone, Copy)]
enum Bentuk {
    Orang(Kode),
    Jenis,
    YaTidak,
}

struct Isian {
    kunci: &'static str,
    label: &'static str,
    /// Where a confirmed value goes in the case.
    jalur: &'static str,
    bentuk: Bentuk,
}

macro_rules! isian {
    ($($kunci:literal, $label:expr, $jalur:literal, $bentuk:expr;)*) => {
        const ISIAN: &[Isian] = &[$(Isian { kunci: $kunci, label: $label, jalur: $jalur, bentuk: $bentuk }),*];
    };
}

use Bentuk::{Jenis, Orang, YaTidak};
isian! {
    "jenis_pewaris", "Jenis kelamin yang wafat", "pewaris.jenis", Jenis;
    "pewaris_muslim", "Yang wafat beragama Islam", "pewaris.muslim", YaTidak;
    "suami", "Suami", "ahli.H", Orang(Kode::H);
    "istri", "Istri", "ahli.W", Orang(Kode::W);
    "anak_laki", "Anak laki-laki", "ahli.S", Orang(Kode::S);
    "anak_perempuan", "Anak perempuan", "ahli.D", Orang(Kode::D);
    "cucu_laki_dari_anak_laki", "Cucu laki-laki dari anak laki-laki", "ahli.SS", Orang(Kode::SS);
    "cucu_perempuan_dari_anak_laki", "Cucu perempuan dari anak laki-laki", "ahli.SD", Orang(Kode::SD);
    "ayah", "Ayah", "ahli.F", Orang(Kode::F);
    "ibu", "Ibu", "ahli.M", Orang(Kode::M);
    "kakek_dari_ayah", "Kakek dari ayah", "ahli.GF", Orang(Kode::GF);
    "nenek_dari_ibu", "Nenek dari ibu", "ahli.GMm", Orang(Kode::GMm);
    "nenek_dari_ayah", "Nenek dari ayah", "ahli.GMp", Orang(Kode::GMp);
    "saudara_kandung_laki", "Saudara laki-laki kandung", "ahli.FB", Orang(Kode::FB);
    "saudara_kandung_perempuan", "Saudara perempuan kandung", "ahli.FS", Orang(Kode::FS);
    "saudara_seayah_laki", "Saudara laki-laki seayah", "ahli.CB", Orang(Kode::CB);
    "saudara_seayah_perempuan", "Saudara perempuan seayah", "ahli.CS", Orang(Kode::CS);
    "saudara_seibu", "Saudara seibu", "ahli.U", Orang(Kode::U);
    "ada_yang_hamil", "Ada yang sedang hamil", "keadaan.janin", YaTidak;
    "ada_yang_hilang", "Ada yang tidak diketahui keberadaannya", "keadaan.orang_hilang", YaTidak;
    "ada_anak_angkat", "Ada anak angkat", "keadaan.anak_angkat", YaTidak;
}

/// The text to show and send. `teks` must already be masked.
pub fn muatan(teks: &str) -> Result<String, Galat> {
    let teks = teks.trim();
    if teks.is_empty() {
        return Err(Galat::CeritaKosong);
    }
    if teks.chars().count() > MAKS_HURUF {
        return Err(Galat::CeritaPanjang);
    }
    let isian: Map<String, Value> = ISIAN
        .iter()
        .map(|i| {
            let bentuk = match i.bentuk {
                Orang(k) => format!("angka 0 sampai {}", k.maksimum()),
                Jenis => "laki_laki atau perempuan".into(),
                YaTidak => "ya atau tidak".into(),
            };
            (i.kunci.to_owned(), Value::String(bentuk))
        })
        .collect();
    Ok(serde_json::to_string_pretty(&json!({"cerita": teks, "isian": isian})).expect("plain JSON"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Temuan {
    pub kunci: &'static str,
    pub label: &'static str,
    pub jalur: &'static str,
    /// Ready to store in the case: a number, a word, or true/false.
    pub nilai: Value,
    pub kutipan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Terisi {
    pub isian: Vec<Temuan>,
    /// Labels of everything the story did not settle. The wizard asks for these.
    pub belum_diketahui: Vec<&'static str>,
}

#[derive(Deserialize)]
struct Mentah {
    kunci: String,
    #[serde(default)]
    nilai: Value,
    #[serde(default)]
    kutipan: String,
}
#[derive(Deserialize)]
struct Jawaban {
    isian: Vec<Mentah>,
}

static ANGKA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\[[^\]]*\]|\b(?:[0-9]+|seorang|satu|dua|tiga|empat|lima|enam|tujuh|delapan|sembilan|sepuluh)\b").expect("fixed pattern")
});

/// Numbers written in a quote. "satu istri dan dua anak" gives 1 and 2.
fn angka_di(kutipan: &str) -> Vec<u64> {
    ANGKA
        .find_iter(kutipan)
        .filter_map(|a| {
            Some(match a.as_str().to_lowercase().as_str() {
                "seorang" | "satu" => 1,
                "dua" => 2,
                "tiga" => 3,
                "empat" => 4,
                "lima" => 5,
                "enam" => 6,
                "tujuh" => 7,
                "delapan" => 8,
                "sembilan" => 9,
                "sepuluh" => 10,
                lain => return lain.parse().ok(), // a mask label parses to nothing
            })
        })
        .collect()
}

fn nilai_sah(bentuk: Bentuk, nilai: &Value, kutipan: &str) -> Option<Value> {
    match bentuk {
        Orang(k) => {
            let n = nilai
                .as_u64()
                .or_else(|| nilai.as_str()?.trim().parse().ok())?;
            let tertulis = angka_di(kutipan);
            // "dua anak" cannot support the value 3. More than one person needs a written number.
            let cocok = tertulis.contains(&n) || (tertulis.is_empty() && n <= 1);
            (n <= u64::from(k.maksimum()) && cocok).then(|| n.into())
        }
        Jenis => matches!(nilai.as_str()?, "laki_laki" | "perempuan").then(|| nilai.clone()),
        YaTidak => match nilai {
            Value::Bool(_) => Some(nilai.clone()),
            _ => match nilai.as_str()? {
                "ya" => Some(true.into()),
                "tidak" => Some(false.into()),
                _ => None,
            },
        },
    }
}

/// Rejects the whole answer when it invents a field or a quote. A single value that its own quote
/// does not support is dropped and stays "belum diketahui".
pub fn periksa(muatan: &str, jawaban: &str) -> Result<Terisi, Galat> {
    let tolak = |_| Galat::JawabanDitolak;
    let data: Value = serde_json::from_str(muatan).map_err(tolak)?;
    let cerita = data["cerita"].as_str().ok_or(Galat::JawabanDitolak)?;
    let j: Jawaban = serde_json::from_str(tanpa_pagar(jawaban)).map_err(tolak)?;
    // `None` marks a field with two different answers.
    let mut hasil: BTreeMap<&str, Option<Temuan>> = BTreeMap::new();
    for m in &j.isian {
        let i = ISIAN
            .iter()
            .find(|i| i.kunci == m.kunci)
            .ok_or(Galat::JawabanDitolak)?;
        if m.kutipan.is_empty() || !cerita.contains(&m.kutipan) {
            return Err(Galat::JawabanDitolak);
        }
        let baru = nilai_sah(i.bentuk, &m.nilai, &m.kutipan).map(|nilai| Temuan {
            kunci: i.kunci,
            label: i.label,
            jalur: i.jalur,
            nilai,
            kutipan: m.kutipan.clone(),
        });
        hasil
            .entry(i.kunci)
            .and_modify(|lama| {
                if lama.as_ref().map(|l| &l.nilai) != baru.as_ref().map(|b| &b.nilai) {
                    *lama = None;
                }
            })
            .or_insert(baru);
    }
    let mut t = Terisi {
        isian: Vec::new(),
        belum_diketahui: Vec::new(),
    };
    for i in ISIAN {
        match hasil.remove(i.kunci).flatten() {
            Some(x) => t.isian.push(x),
            None => t.belum_diketahui.push(i.label),
        }
    }
    Ok(t)
}
