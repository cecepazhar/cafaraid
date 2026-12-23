//! Exact rational numbers with checked arithmetic.

use core::cmp::Ordering;
use core::fmt;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Arithmetic left the supported range. Callers turn this into `InputSalah`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiLuarJangkauan;

type Hitung<T> = Result<T, DiLuarJangkauan>;

/// A fraction in lowest terms. The denominator is always positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pecahan {
    atas: i128,
    bawah: i128,
}

fn fpb(a: i128, b: i128) -> i128 {
    // 128-bit division is slow and almost never needed: shares stay far below 64 bits.
    if let (Ok(mut x), Ok(mut y)) = (
        u64::try_from(a.unsigned_abs()),
        u64::try_from(b.unsigned_abs()),
    ) {
        while let Some(sisa) = x.checked_rem(y) {
            x = y;
            y = sisa;
        }
        return i128::from(x);
    }
    let (mut a, mut b) = (a, b);
    while let Some(sisa) = a.checked_rem(b) {
        a = b;
        b = sisa;
    }
    a.checked_abs().unwrap_or(1)
}

impl Pecahan {
    pub const NOL: Self = Self { atas: 0, bawah: 1 };
    pub const SATU: Self = Self { atas: 1, bawah: 1 };

    pub fn baru(atas: i128, bawah: i128) -> Hitung<Self> {
        if bawah == 0 {
            return Err(DiLuarJangkauan);
        }
        let bagi = fpb(atas, bawah);
        let bagi = if bawah < 0 {
            bagi.checked_neg().ok_or(DiLuarJangkauan)?
        } else {
            bagi
        };
        Ok(Self {
            atas: atas.checked_div(bagi).ok_or(DiLuarJangkauan)?,
            bawah: bawah.checked_div(bagi).ok_or(DiLuarJangkauan)?,
        })
    }

    pub fn atas(self) -> i128 {
        self.atas
    }

    pub fn bawah(self) -> i128 {
        self.bawah
    }

    pub fn tambah(self, lain: Self) -> Hitung<Self> {
        let kiri = self.atas.checked_mul(lain.bawah).ok_or(DiLuarJangkauan)?;
        let kanan = lain.atas.checked_mul(self.bawah).ok_or(DiLuarJangkauan)?;
        let bawah = self.bawah.checked_mul(lain.bawah).ok_or(DiLuarJangkauan)?;
        Self::baru(kiri.checked_add(kanan).ok_or(DiLuarJangkauan)?, bawah)
    }

    pub fn kurang(self, lain: Self) -> Hitung<Self> {
        let atas = lain.atas.checked_neg().ok_or(DiLuarJangkauan)?;
        self.tambah(Self {
            atas,
            bawah: lain.bawah,
        })
    }

    pub fn kali(self, lain: Self) -> Hitung<Self> {
        Self::baru(
            self.atas.checked_mul(lain.atas).ok_or(DiLuarJangkauan)?,
            self.bawah.checked_mul(lain.bawah).ok_or(DiLuarJangkauan)?,
        )
    }

    pub fn bagi(self, lain: Self) -> Hitung<Self> {
        Self::baru(
            self.atas.checked_mul(lain.bawah).ok_or(DiLuarJangkauan)?,
            self.bawah.checked_mul(lain.atas).ok_or(DiLuarJangkauan)?,
        )
    }

    pub fn bagi_orang(self, orang: u32) -> Hitung<Self> {
        self.bagi(Self::baru(i128::from(orang), 1)?)
    }

    pub fn banding(self, lain: Self) -> Hitung<Ordering> {
        let selisih = self.kurang(lain)?;
        Ok(selisih.atas.cmp(&0))
    }

    pub fn terbesar(self, lain: Self) -> Hitung<Self> {
        Ok(if self.banding(lain)? == Ordering::Less {
            lain
        } else {
            self
        })
    }

    pub fn positif(self) -> bool {
        self.atas > 0
    }

    pub fn nol(self) -> bool {
        self.atas == 0
    }

    /// `floor(self x nilai)` for a non-negative fraction.
    pub fn lantai_dari(self, nilai: u64) -> Hitung<u64> {
        let hasil = self
            .atas
            .checked_mul(i128::from(nilai))
            .and_then(|n| n.checked_div(self.bawah))
            .ok_or(DiLuarJangkauan)?;
        u64::try_from(hasil).map_err(|_| DiLuarJangkauan)
    }

    /// Percentage with at most two decimals, rounded half up, Indonesian decimal comma.
    pub fn persen(self) -> Hitung<String> {
        let seratus = self.skala(10_000)?;
        let bulat = seratus.checked_div(100).ok_or(DiLuarJangkauan)?;
        let desimal = seratus.checked_rem(100).ok_or(DiLuarJangkauan)?;
        Ok(if desimal == 0 {
            format!("{bulat}%")
        } else {
            let teks = format!("{desimal:02}");
            format!("{bulat},{}%", teks.trim_end_matches('0'))
        })
    }

    /// `self x kali`, rounded half up. Used for display widths only.
    pub fn skala(self, kali: i128) -> Hitung<i128> {
        let dua = self
            .atas
            .checked_mul(kali)
            .and_then(|n| n.checked_mul(2))
            .and_then(|n| n.checked_add(self.bawah))
            .ok_or(DiLuarJangkauan)?;
        let bawah = self.bawah.checked_mul(2).ok_or(DiLuarJangkauan)?;
        dua.checked_div(bawah).ok_or(DiLuarJangkauan)
    }

    pub fn dari_teks(teks: &str) -> Option<Self> {
        let (atas, bawah) = teks.split_once('/').unwrap_or((teks, "1"));
        Self::baru(atas.trim().parse().ok()?, bawah.trim().parse().ok()?).ok()
    }
}

impl fmt::Display for Pecahan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.bawah == 1 {
            write!(f, "{}", self.atas)
        } else {
            write!(f, "{}/{}", self.atas, self.bawah)
        }
    }
}

impl Serialize for Pecahan {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Pecahan {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let teks = String::deserialize(d)?;
        Self::dari_teks(&teks).ok_or_else(|| serde::de::Error::custom("pecahan tidak sah"))
    }
}
