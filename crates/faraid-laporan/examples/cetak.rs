//! Prints sample documents: `cetak <case.json> <out dir> [logo.jpg]`.
use faraid_berkas::KasusTersimpan;
use faraid_laporan::{BarisSepakat, Kesepakatan, Lembaga, catatan, kesepakatan::dasar, laporan};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let [_, berkas, keluar, sisa @ ..] = a.as_slice() else {
        return Err("cetak <case.json> <out dir> [logo.jpg]".into());
    };
    let k: KasusTersimpan = serde_json::from_slice(&std::fs::read(berkas)?)?;
    let lembaga = match sisa.first() {
        Some(l) => Some(Lembaga {
            nama: "Kantor Konsultasi Waris Contoh".into(),
            logo: Some(std::fs::read(l)?),
        }),
        None => None,
    };
    let hari = "2026-12-24";
    let ke = Path::new(keluar);
    std::fs::write(ke.join("laporan.pdf"), laporan(&k, lembaga.as_ref(), hari)?)?;
    let d = dasar(&faraid_core::hitung(&k.kasus, k.kasus.profil))?;
    let rata = d.warisan / d.orang.len() as u64;
    let mut baris: Vec<_> = d
        .orang
        .iter()
        .map(|o| BarisSepakat {
            kode: o.kode,
            urut: o.urut,
            nama: String::new(),
            rupiah: rata,
        })
        .collect();
    baris[0].rupiah += d.warisan - rata * d.orang.len() as u64;
    baris[0].nama = "Ibu Contoh".into();
    std::fs::write(
        ke.join("catatan.pdf"),
        catatan(&k, &Kesepakatan { baris }, lembaga.as_ref(), hari)?,
    )?;
    Ok(())
}
