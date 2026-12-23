//! Hides names, amounts, and contact details in a story before anything leaves the device.
//! Masking too much only costs a question later. Masking too little leaks a name, so a capital letter
//! is enough to be masked unless the word is on the list of ordinary words.

use regex::{Captures, Regex};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Samaran {
    pub teks: String,
    /// Label and original, for showing quotes on this device. Never sent.
    pub nama: Vec<(String, String)>,
}

const UMUM: &str = " ada adik agama akhirnya allah almarhum almarhumah alm alhamdulillah anak anaknya apa apakah assalamualaikum ayah ayahnya \
    bagaimana bapak bapaknya beliau belum berapa bibi bu buyut bukan cicit cucu cucunya dahulu dalam dan dari dengan desember dia dua \
    delapan empat enam februari hanya harta hartanya ibu ibunya islam istri istrinya itu ini januari jadi jika juli jumat juni kakak \
    kakek kakeknya kalau kamis kami karena keluarga kemudian keponakan ketika kini kita lalu lima maret mei meninggal mereka minggu \
    mohon muslim namun nenek neneknya november oktober orang orangtua pada pak paman pernikahan rabu rumah sabtu satu saat saudara \
    saudaranya saudari sebelum sejak sekarang selasa semua sembilan senin seorang seluruh sepuluh sepupu september setelah siapa suami \
    suaminya sudah tahun tanah tapi tetapi tiga tolong tujuh untuk wafat waktu warisan yang agustus april abaikan berikan beri saya \
    beliaulah pewaris menantu mertua cerai tidak oleh tante om ";

fn umum(kata: &str) -> bool {
    UMUM.contains(&format!(" {} ", kata.to_lowercase()))
}

fn pola(p: &str) -> Regex {
    Regex::new(p).expect("fixed pattern")
}

static KONTAK: LazyLock<Regex> = LazyLock::new(|| pola(r"\S+@\S+|https?://\S+"));
static NOMINAL: LazyLock<Regex> = LazyLock::new(|| {
    const KATA: &str = "se|satu|dua|tiga|empat|lima|enam|tujuh|delapan|sembilan|sepuluh|sebelas|belas|puluh|ratus|ribu|seratus|seribu|setengah|koma";
    pola(&format!(
        r"(?i)\brp\.?\s*[0-9][0-9.,]*(?:\s*(?:ribu|juta|miliar|milyar|triliun|rb|jt)\b)?|\b[0-9][0-9.,]*\s*(?:ribu|juta|miliar|milyar|triliun|rb|jt)\b|\b(?:(?:{KATA})\s+)+(?:juta|miliar|milyar|triliun)\b|\b(?:sejuta|semiliar|semilyar)\b"
    ))
});
static ANGKA_PANJANG: LazyLock<Regex> = LazyLock::new(|| pola(r"\+?[0-9](?:[ .\-/]?[0-9]){4,}"));
static BERKAPITAL: LazyLock<Regex> =
    LazyLock::new(|| pola(r"\b\p{Lu}[\p{L}'’]*\.?(?:[ \t]+\p{Lu}[\p{L}'’]*\.?)*"));
static KATA: LazyLock<Regex> = LazyLock::new(|| pola(r"[\p{L}'’]+"));

#[derive(Default)]
struct Daftar {
    nama: Vec<(String, String)>,
    /// Lowercase word to label, so "Siti" and "Siti Aminah" share one label.
    kata: BTreeMap<String, String>,
}

impl Daftar {
    fn label(&mut self, asli: &str) -> String {
        let kata: Vec<String> = KATA
            .find_iter(asli)
            .map(|k| k.as_str().to_lowercase())
            .filter(|k| !umum(k))
            .collect();
        if let Some(l) = kata.iter().find_map(|k| self.kata.get(k)).cloned() {
            for k in kata {
                self.kata.entry(k).or_insert_with(|| l.clone());
            }
            return l;
        }
        let l = format!("[Nama {}]", self.nama.len() + 1);
        self.nama.push((l.clone(), asli.to_owned()));
        for k in kata {
            self.kata.insert(k, l.clone());
        }
        l
    }
}

/// `dikenal` holds names already in the case and names the user typed.
pub fn samarkan(cerita: &str, dikenal: &[String]) -> Samaran {
    let mut d = Daftar::default();
    let mut teks = KONTAK.replace_all(cerita, "[kontak]").into_owned();
    teks = NOMINAL.replace_all(&teks, "[nominal]").into_owned();
    teks = ANGKA_PANJANG.replace_all(&teks, "[angka]").into_owned();

    // Whole names first, then their single words, so no part is left behind.
    let mut cari: Vec<String> = Vec::new();
    for n in dikenal.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) {
        cari.push(n.to_owned());
        cari.extend(
            KATA.find_iter(n)
                .map(|k| k.as_str().to_owned())
                .filter(|k| k.chars().count() > 1 && !umum(k)),
        );
    }
    cari.retain(|n| KATA.find_iter(n).any(|k| !umum(k.as_str())));
    cari.sort_by_key(|n| std::cmp::Reverse(n.chars().count()));
    if !cari.is_empty() {
        let p: Vec<String> = cari.iter().map(|n| regex::escape(n)).collect();
        let r = pola(&format!(r"(?i)\b(?:{})\b", p.join("|")));
        teks = r
            .replace_all(&teks, |c: &Captures| d.label(&c[0]))
            .into_owned();
    }

    let hasil = BERKAPITAL.replace_all(&teks, |c: &Captures| {
        // A run such as "Ayah Budi Santoso" keeps "Ayah" and hides the rest.
        let run = &c[0];
        let mut keluar = String::new();
        let (mut mulai, mut akhir) = (None, 0);
        let mut tulis_sampai = 0;
        let mut selesai = |keluar: &mut String, m: Option<usize>, a: usize, t: &mut usize| {
            if let Some(m) = m {
                keluar.push_str(&run[*t..m]);
                keluar.push_str(&d.label(&run[m..a]));
                *t = a;
            }
        };
        for k in KATA.find_iter(run) {
            // The labels this function wrote itself: "[Nama 1]", never a real word there.
            if umum(k.as_str()) || k.as_str() == "Nama" {
                selesai(&mut keluar, mulai.take(), akhir, &mut tulis_sampai);
            } else {
                mulai = mulai.or(Some(k.start()));
                akhir = k.end();
            }
        }
        selesai(&mut keluar, mulai, akhir, &mut tulis_sampai);
        keluar.push_str(&run[tulis_sampai..]);
        keluar
    });
    Samaran {
        teks: hasil.into_owned(),
        nama: d.nama,
    }
}
