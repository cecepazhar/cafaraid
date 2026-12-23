//! A stand-in for a model, for tests and the evaluation runner. It copies facts from the input with
//! fixed patterns, so it proves the plumbing and the checks, never the quality of a real model.

use crate::{TUGAS_CERITA, TUGAS_JELASKAN};
use regex::Regex;
use serde_json::{Value, json};

pub fn jawab(tugas: &str, muatan: &str) -> String {
    let d: Value = serde_json::from_str(muatan).unwrap_or_default();
    match tugas {
        TUGAS_JELASKAN => {
            let orang: Vec<Value> = d["penerima"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|o| {
                    json!({"label": o["label"], "pecahan": o["pecahan"], "aturan": o["aturan"],
                        "penjelasan": format!("Bagiannya {}. {}", o["pecahan"].as_str().unwrap_or(""), o["alasan"][0].as_str().unwrap_or(""))})
                })
                .collect();
            json!({"ringkasan": "Contoh jawaban tanpa model AI. Bagian setiap orang disalin dari mesin hitung.", "penerima": orang}).to_string()
        }
        TUGAS_CERITA => fakta(d["cerita"].as_str().unwrap_or("")).to_string(),
        _ => String::new(),
    }
}

fn fakta(cerita: &str) -> Value {
    const N: &str = "([0-9]{1,2}|seorang|satu|dua|tiga|empat|lima|enam|tujuh|delapan|sembilan|sepuluh) (?:orang )?";
    const KATA: [&str; 10] = [
        "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan", "sepuluh",
    ];
    let mut isian = Vec::new();
    for (kunci, pola) in [
        ("istri", "istri"),
        ("suami", "suami"),
        ("anak_laki", "anak laki-laki"),
        ("anak_perempuan", "anak perempuan"),
        ("saudara_kandung_laki", "saudara laki-laki kandung"),
        ("saudara_kandung_perempuan", "saudara perempuan kandung"),
        ("saudara_seibu", "saudara seibu"),
    ] {
        let r = Regex::new(&format!(r"(?i)\b{N}{pola}\b")).expect("fixed pattern");
        if let Some(c) = r.captures(cerita) {
            let kata = c[1].to_lowercase();
            let n = if kata == "seorang" {
                1
            } else {
                KATA.iter()
                    .position(|k| *k == kata)
                    .map_or_else(|| kata.parse().unwrap_or(0), |i| i as u64 + 1)
            };
            isian.push(json!({"kunci": kunci, "nilai": n, "kutipan": &c[0]}));
        }
    }
    for (kunci, pola) in [
        (
            "ayah",
            "ayah(?:nya)? (?:masih hidup|sudah wafat|sudah meninggal)",
        ),
        (
            "ibu",
            "ibu(?:nya)? (?:masih hidup|sudah wafat|sudah meninggal)",
        ),
    ] {
        let r = Regex::new(&format!(r"(?i)\b{pola}\b")).expect("fixed pattern");
        if let Some(m) = r.find(cerita) {
            isian.push(json!({"kunci": kunci, "nilai": u8::from(m.as_str().contains("masih hidup")), "kutipan": m.as_str()}));
        }
    }
    json!({"isian": isian, "belum_diketahui": []})
}
