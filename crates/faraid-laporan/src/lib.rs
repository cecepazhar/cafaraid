//! PDF report and deliberation note.
//!
//! Every number comes from `faraid_core`, computed again here from the stored case. The caller
//! passes no share, so a tampered screen cannot put a wrong number on paper.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod gambar;
mod halaman;
mod huruf;
mod isi;
pub mod kesepakatan;

pub use isi::{catatan, laporan};
pub use kesepakatan::{BarisSepakat, Kesepakatan};

use serde::{Deserialize, Serialize};

pub const PENAFIAN: &str = "Hasil ini alat bantu, bukan putusan hukum.";
pub const SPANDUK_DRAF: &str =
    "DRAF: aturan belum direview pakar. Jangan dipakai untuk membagi harta sungguhan.";
const LOGO_MAKS: usize = 1024 * 1024;

/// Institution shown at the top of the documents (Profesional plan).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lembaga {
    pub nama: String,
    /// JPEG bytes.
    #[serde(default)]
    pub logo: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Galat {
    /// The engine gave no shares, so there is nothing to print.
    TanpaPembagian,
    /// Letters the built-in PDF fonts do not have.
    Huruf(String),
    Logo,
    LogoTerlaluBesar,
    NamaLembagaKosong,
    BelumFinal,
    TanpaNilai,
    KesepakatanKosong,
    /// The case changed after the agreement was filled in.
    OrangBerbeda,
    JumlahBerbeda {
        seharusnya: u64,
        diisi: u64,
    },
}

impl core::fmt::Display for Galat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use faraid_core::telusur::rupiah;
        match self {
            Self::TanpaPembagian => {
                f.write_str("Kasus ini belum punya hasil pembagian, jadi belum bisa dicetak.")
            }
            Self::Huruf(h) => write!(
                f,
                "Laporan belum bisa memuat huruf ini: {h}. Tulis nama dengan huruf Latin."
            ),
            Self::Logo => f.write_str("Logo tidak bisa dibaca. Pilih gambar lain."),
            Self::LogoTerlaluBesar => f.write_str("Ukuran logo paling besar 1 MB."),
            Self::NamaLembagaKosong => f.write_str("Nama lembaga belum diisi."),
            Self::BelumFinal => f.write_str(
                "Hasil kasus ini masih sementara. Lengkapi datanya dulu sebelum membuat catatan musyawarah.",
            ),
            Self::TanpaNilai => {
                f.write_str("Isi nilai harta dulu, supaya hasil kesepakatan bisa dicocokkan.")
            }
            Self::KesepakatanKosong => f.write_str("Hasil kesepakatan belum diisi."),
            Self::OrangBerbeda => f.write_str(
                "Data kasus berubah setelah kesepakatan diisi. Periksa lagi kesepakatannya.",
            ),
            Self::JumlahBerbeda { seharusnya, diisi } => write!(
                f,
                "Jumlah kesepakatan {} belum sama dengan warisan yang dibagi {}.",
                rupiah(*diisi),
                rupiah(*seharusnya)
            ),
        }
    }
}

impl std::error::Error for Galat {}

impl Lembaga {
    pub fn periksa(&self) -> Result<(), Galat> {
        if self.nama.trim().is_empty() {
            return Err(Galat::NamaLembagaKosong);
        }
        periksa_huruf([self.nama.as_str()])?;
        if let Some(l) = &self.logo {
            if l.len() > LOGO_MAKS {
                return Err(Galat::LogoTerlaluBesar);
            }
            gambar::ukuran_jpeg(l).ok_or(Galat::Logo)?;
        }
        Ok(())
    }
}

/// Refuses text the fonts cannot show. A name with silently dropped letters would be worse.
fn periksa_huruf<'a>(teks: impl IntoIterator<Item = &'a str>) -> Result<(), Galat> {
    let mut asing = String::new();
    for c in teks.into_iter().flat_map(str::chars) {
        if !c.is_whitespace() && huruf::bita(c).is_none() && !asing.contains(c) {
            asing.push(c);
        }
    }
    if asing.is_empty() {
        Ok(())
    } else {
        Err(Galat::Huruf(asing))
    }
}
