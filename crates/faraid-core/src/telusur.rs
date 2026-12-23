//! Collects the trace, notes, pending items and every rule ID a calculation touches.

use crate::model::{Alasan, Catatan, Langkah, Nilai, Tahap};
use std::collections::BTreeSet;

#[derive(Debug, Default, Clone)]
pub struct Telusur {
    pub langkah: Vec<Langkah>,
    pub catatan: Vec<Catatan>,
    pub menunggu: Vec<Alasan>,
    pub dipakai: BTreeSet<&'static str>,
}

impl Telusur {
    pub fn langkah(
        &mut self,
        tahap: Tahap,
        id: &'static str,
        judul: &str,
        kalimat: String,
        sebelum: Option<Nilai>,
        sesudah: Option<Nilai>,
    ) {
        self.dipakai.insert(id);
        let urutan = u32::try_from(self.langkah.len())
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        self.langkah.push(Langkah {
            urutan,
            tahap,
            id_aturan: id.into(),
            judul: judul.into(),
            kalimat,
            sebelum,
            sesudah,
        });
    }

    pub fn harta(
        &mut self,
        id: &'static str,
        judul: &str,
        kalimat: String,
        sebelum: Option<u64>,
        sesudah: u64,
    ) {
        self.langkah(
            Tahap::Harta,
            id,
            judul,
            kalimat,
            sebelum.map(Nilai::Rupiah),
            Some(Nilai::Rupiah(sesudah)),
        );
    }

    pub fn catat(&mut self, id: &'static str, pesan: String) {
        self.dipakai.insert(id);
        self.catatan.push(Catatan {
            id_aturan: id.into(),
            pesan,
        });
    }

    pub fn tunggu(&mut self, id: &'static str, pesan: String) {
        self.dipakai.insert(id);
        self.menunggu.push(Alasan {
            id_aturan: id.into(),
            pesan,
        });
    }
}

/// `1234567` becomes `Rp1.234.567`.
pub fn rupiah(nilai: u64) -> String {
    let angka = nilai.to_string();
    let mut keluar = String::from("Rp");
    for (i, c) in angka.chars().enumerate() {
        if i > 0 && angka.len().saturating_sub(i).is_multiple_of(3) {
            keluar.push('.');
        }
        keluar.push(c);
    }
    keluar
}
