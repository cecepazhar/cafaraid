//! What the family agreed on, next to what the calculation gives.

use crate::Galat;
use faraid_core::{Hasil, Isi, Kode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarisSepakat {
    pub kode: Kode,
    /// 1 for the first person of this kind.
    pub urut: u32,
    #[serde(default)]
    pub nama: String,
    pub rupiah: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kesepakatan {
    pub baris: Vec<BarisSepakat>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orang {
    pub kode: Kode,
    pub urut: u32,
    pub label: String,
    pub pecahan: String,
    pub asli: u64,
}

pub struct Dasar {
    pub orang: Vec<Orang>,
    pub warisan: u64,
    /// Rounding remainder and any part the rules leave undecided.
    pub sisa: u64,
}

/// One row per person, from the engine result.
pub fn dasar(hasil: &Hasil) -> Result<Dasar, Galat> {
    let p = match &hasil.isi {
        Isi::Final { pembagian } => pembagian,
        Isi::Sementara { .. } => return Err(Galat::BelumFinal),
        _ => return Err(Galat::TanpaPembagian),
    };
    let warisan = p.harta.as_ref().ok_or(Galat::TanpaNilai)?.warisan_bersih;
    let mut orang = Vec::new();
    let mut dibagikan = 0u64;
    for x in &p.penerima {
        let asli = x.rupiah_per_orang.ok_or(Galat::TanpaNilai)?;
        for urut in 1..=x.jumlah {
            dibagikan = dibagikan.saturating_add(asli);
            orang.push(Orang {
                kode: x.kode,
                urut,
                label: if x.jumlah == 1 {
                    x.nama.clone()
                } else {
                    format!("{} {urut}", x.nama)
                },
                pecahan: x.pecahan_per_orang.to_string(),
                asli,
            });
        }
    }
    Ok(Dasar {
        orang,
        warisan,
        sisa: warisan.saturating_sub(dibagikan),
    })
}

/// Every heir exactly once, and the agreed amounts add up to the divided estate.
pub fn cocokkan<'a>(
    dasar: &'a Dasar,
    k: &'a Kesepakatan,
) -> Result<Vec<(&'a Orang, &'a BarisSepakat)>, Galat> {
    if k.baris.is_empty() {
        return Err(Galat::KesepakatanKosong);
    }
    let isi: BTreeMap<_, _> = k.baris.iter().map(|b| ((b.kode, b.urut), b)).collect();
    if isi.len() != k.baris.len() || isi.len() != dasar.orang.len() {
        return Err(Galat::OrangBerbeda);
    }
    let pasangan = dasar
        .orang
        .iter()
        .map(|o| isi.get(&(o.kode, o.urut)).map(|b| (o, *b)))
        .collect::<Option<Vec<_>>>()
        .ok_or(Galat::OrangBerbeda)?;
    let diisi = k
        .baris
        .iter()
        .try_fold(0u64, |t, b| t.checked_add(b.rupiah))
        .unwrap_or(u64::MAX);
    if diisi != dasar.warisan {
        return Err(Galat::JumlahBerbeda {
            seharusnya: dasar.warisan,
            diisi,
        });
    }
    Ok(pasangan)
}
