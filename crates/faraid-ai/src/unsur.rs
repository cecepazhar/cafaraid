//! Every number, rule ID, and fraction word in a text, in one notation.

use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

fn pola(p: &str) -> Regex {
    Regex::new(p).expect("fixed pattern")
}

static ATURAN: LazyLock<Regex> = LazyLock::new(|| pola(r"\b[A-Z]{1,4}-[0-9]{1,3}\b"));
static ANGKA: LazyLock<Regex> = LazyLock::new(|| pola(r"[0-9]+(?:[/.,][0-9]+)*"));
static KATA: LazyLock<Regex> = LazyLock::new(|| {
    pola(
        r"(?i)\b(?:setengah|separuh|separo|sepertiga|seperempat|seperlima|seperenam|sepertujuh|seperdelapan|sepersembilan|sepersepuluh|(?:dua|tiga|empat|lima|enam|tujuh) per ?[a-z]+)\b",
    )
});

fn pecahan_kata(k: &str) -> Option<&'static str> {
    Some(match k {
        "setengah" | "separuh" | "separo" => "1/2",
        "sepertiga" => "1/3",
        "seperempat" => "1/4",
        "seperenam" => "1/6",
        "seperdelapan" => "1/8",
        "dua pertiga" | "dua per tiga" => "2/3",
        "tiga perempat" | "tiga per empat" => "3/4",
        _ => return None,
    })
}

fn unsur(teks: &str) -> BTreeSet<String> {
    let mut m: BTreeSet<String> = ATURAN
        .find_iter(teks)
        .map(|a| a.as_str().to_owned())
        .collect();
    let sisa = ATURAN.replace_all(teks, " ");
    m.extend(ANGKA.find_iter(&sisa).map(|a| a.as_str().to_owned()));
    for k in KATA.find_iter(teks) {
        let k = k.as_str().to_lowercase();
        // An unknown fraction word stays as is, so it can never match a number.
        m.insert(pecahan_kata(&k).map_or(k, str::to_owned));
    }
    m
}

/// True when `teks` uses no number, rule, or fraction that is missing from `sumber`.
pub fn termasuk(teks: &str, sumber: &str) -> bool {
    unsur(teks).is_subset(&unsur(sumber))
}
