//! Backup file `.cafaraid`, version 1.
//!
//! ```text
//! offset  size  field
//!      0     8  magic "CAFARAID"
//!      8     2  format version, big endian
//!     10     4  Argon2id memory in KiB
//!     14     4  Argon2id passes
//!     18     4  Argon2id lanes
//!     22    16  salt
//!     38    24  XChaCha20-Poly1305 nonce
//!     62     …  ciphertext and tag
//! ```
//!
//! The whole header is authenticated. Randomness comes from the caller, so this crate does no
//! I/O and behaves the same natively and in the browser. A file either restores completely or
//! returns an error: there is no partial result.

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use faraid_core::Kasus;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub const AJAIB: &[u8; 8] = b"CAFARAID";
pub const VERSI: u16 = 1;
pub const PANJANG_ACAK: usize = 40;
const PANJANG_KEPALA: usize = 62;
const SANDI_MINIMUM: usize = 8;

const MEMORI_KIB: u32 = 19 * 1024;
const PUTARAN: u32 = 2;
const JALUR: u32 = 1;

/// Limits for values read from a file, so a crafted header cannot exhaust memory.
const MEMORI_MAKS_KIB: u32 = 256 * 1024;
const PUTARAN_MAKS: u32 = 10;
const JALUR_MAKS: u32 = 4;
const UKURAN_MAKS: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Galat {
    SandiTerlaluPendek,
    AcakKurang,
    BukanBerkasCafaraid,
    VersiTidakDikenal,
    BerkasRusak,
    TerlaluBesar,
    /// Wrong password or altered content. The two cannot be told apart, by design.
    SandiSalahAtauBerkasDiubah,
    IsiTidakSah,
    Kriptografi,
}

impl Galat {
    pub fn pesan(self) -> &'static str {
        match self {
            Self::SandiTerlaluPendek => "Kata sandi minimal 8 karakter.",
            Self::AcakKurang => "Sumber angka acak tidak tersedia.",
            Self::BukanBerkasCafaraid => "Berkas ini bukan cadangan CAFaraid.",
            Self::VersiTidakDikenal => {
                "Cadangan ini dibuat oleh versi aplikasi yang lebih baru. Perbarui aplikasi dulu."
            }
            Self::BerkasRusak => "Berkas cadangan rusak atau tidak lengkap.",
            Self::TerlaluBesar => "Berkas cadangan terlalu besar.",
            Self::SandiSalahAtauBerkasDiubah => {
                "Kata sandi salah, atau isi berkas sudah berubah. Tidak ada data yang dipulihkan."
            }
            Self::IsiTidakSah => "Isi cadangan tidak dikenali. Tidak ada data yang dipulihkan.",
            Self::Kriptografi => "Enkripsi gagal di perangkat ini.",
        }
    }
}

impl core::fmt::Display for Galat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.pesan())
    }
}

impl std::error::Error for Galat {}

/// One saved case. `kesepakatan` belongs to the deliberation note and is optional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KasusTersimpan {
    pub id: String,
    pub nama: String,
    pub dibuat: String,
    pub diubah: String,
    /// Screen the user was on.
    #[serde(default)]
    pub kursor: String,
    /// The process screen was shown once, so later visits go straight to the result.
    #[serde(default)]
    pub proses_dilihat: bool,
    pub kasus: Kasus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kesepakatan: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cadangan {
    pub dibuat: String,
    pub versi_aplikasi: String,
    pub kasus: Vec<KasusTersimpan>,
}

fn kunci(
    sandi: &str,
    garam: &[u8],
    memori: u32,
    putaran: u32,
    jalur: u32,
) -> Result<Zeroizing<[u8; 32]>, Galat> {
    let parameter =
        Params::new(memori, putaran, jalur, Some(32)).map_err(|_| Galat::BerkasRusak)?;
    let mut keluar = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, parameter)
        .hash_password_into(sandi.as_bytes(), garam, keluar.as_mut())
        .map_err(|_| Galat::Kriptografi)?;
    Ok(keluar)
}

/// `acak` must hold 40 fresh random bytes: 16 for the salt, 24 for the nonce.
pub fn enkripsi(cadangan: &Cadangan, sandi: &str, acak: &[u8]) -> Result<Vec<u8>, Galat> {
    if sandi.chars().count() < SANDI_MINIMUM {
        return Err(Galat::SandiTerlaluPendek);
    }
    let (garam, nonce) = acak
        .get(..PANJANG_ACAK)
        .and_then(|a| a.split_at_checked(16))
        .ok_or(Galat::AcakKurang)?;
    let isi = Zeroizing::new(serde_json::to_vec(cadangan).map_err(|_| Galat::IsiTidakSah)?);
    if isi.len() > UKURAN_MAKS {
        return Err(Galat::TerlaluBesar);
    }
    let mut berkas = Vec::with_capacity(PANJANG_KEPALA + isi.len() + 16);
    berkas.extend_from_slice(AJAIB);
    berkas.extend_from_slice(&VERSI.to_be_bytes());
    for n in [MEMORI_KIB, PUTARAN, JALUR] {
        berkas.extend_from_slice(&n.to_be_bytes());
    }
    berkas.extend_from_slice(garam);
    berkas.extend_from_slice(nonce);
    let k = kunci(sandi, garam, MEMORI_KIB, PUTARAN, JALUR)?;
    let sandian = XChaCha20Poly1305::new_from_slice(k.as_ref())
        .map_err(|_| Galat::Kriptografi)?
        .encrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: &isi,
                aad: &berkas,
            },
        )
        .map_err(|_| Galat::Kriptografi)?;
    berkas.extend_from_slice(&sandian);
    Ok(berkas)
}

fn u32_di(b: &[u8], awal: usize) -> Result<u32, Galat> {
    b.get(awal..awal + 4)
        .and_then(|x| x.try_into().ok())
        .map(u32::from_be_bytes)
        .ok_or(Galat::BerkasRusak)
}

pub fn dekripsi(berkas: &[u8], sandi: &str) -> Result<Cadangan, Galat> {
    if berkas.get(..8) != Some(AJAIB.as_slice()) {
        return Err(Galat::BukanBerkasCafaraid);
    }
    let versi = berkas
        .get(8..10)
        .and_then(|x| x.try_into().ok())
        .map(u16::from_be_bytes)
        .ok_or(Galat::BerkasRusak)?;
    if versi != VERSI {
        return Err(Galat::VersiTidakDikenal);
    }
    if berkas.len() > UKURAN_MAKS + PANJANG_KEPALA + 16 {
        return Err(Galat::TerlaluBesar);
    }
    let (memori, putaran, jalur) = (
        u32_di(berkas, 10)?,
        u32_di(berkas, 14)?,
        u32_di(berkas, 18)?,
    );
    if memori > MEMORI_MAKS_KIB || putaran > PUTARAN_MAKS || jalur > JALUR_MAKS {
        return Err(Galat::BerkasRusak);
    }
    let (kepala, sandian) = berkas
        .split_at_checked(PANJANG_KEPALA)
        .ok_or(Galat::BerkasRusak)?;
    if sandian.len() < 16 {
        return Err(Galat::BerkasRusak);
    }
    let garam = kepala.get(22..38).ok_or(Galat::BerkasRusak)?;
    let nonce = kepala.get(38..62).ok_or(Galat::BerkasRusak)?;
    let k = kunci(sandi, garam, memori, putaran, jalur)?;
    let isi = XChaCha20Poly1305::new_from_slice(k.as_ref())
        .map_err(|_| Galat::Kriptografi)?
        .decrypt(
            XNonce::from_slice(nonce),
            Payload {
                msg: sandian,
                aad: kepala,
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| Galat::SandiSalahAtauBerkasDiubah)?;
    serde_json::from_slice(&isi).map_err(|_| Galat::IsiTidakSah)
}
