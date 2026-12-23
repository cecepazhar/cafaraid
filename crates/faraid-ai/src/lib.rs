//! The AI never calculates. This crate decides what leaves the device and rejects every answer that
//! does not match the engine. The gateway runs the same checks before it charges; both sides are held
//! together by `tests/vektor.json`.

pub mod cerita;
pub mod jelaskan;
pub mod samaran;
pub mod tiruan;
mod unsur;

pub const TUGAS_JELASKAN: &str = "faraid-jelaskan";
pub const TUGAS_CERITA: &str = "faraid-isi-form";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Galat {
    /// There is nothing to explain, for example an unsupported case.
    TanpaHasil,
    CeritaKosong,
    CeritaPanjang,
    /// The answer disagrees with the engine or with the story, so it must not be shown.
    JawabanDitolak,
}

impl std::fmt::Display for Galat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TanpaHasil => "Belum ada pembagian yang bisa dijelaskan.",
            Self::CeritaKosong => "Tulis ceritanya dulu.",
            Self::CeritaPanjang => "Cerita terlalu panjang. Ringkas sampai 4.000 huruf.",
            Self::JawabanDitolak => {
                "Jawaban AI tidak cocok dengan hasil mesin hitung, jadi tidak kami tampilkan. Hasil hitung Anda tidak berubah."
            }
        })
    }
}

impl std::error::Error for Galat {}

/// The fixed instruction for a task. The user's text never becomes part of it.
pub fn prompt(tugas: &str) -> Option<&'static str> {
    match tugas {
        TUGAS_JELASKAN => Some(include_str!("../prompt/faraid-jelaskan.md")),
        TUGAS_CERITA => Some(include_str!("../prompt/faraid-isi-form.md")),
        _ => None,
    }
}

/// Models often wrap JSON in a code fence.
fn tanpa_pagar(jawaban: &str) -> &str {
    let j = jawaban.trim();
    let j = j
        .strip_prefix("```json")
        .or_else(|| j.strip_prefix("```"))
        .unwrap_or(j)
        .trim();
    j.strip_suffix("```").unwrap_or(j).trim()
}
