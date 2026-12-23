//! Prints random cases with the engine's answers, one JSON object per line, for the
//! independent Python implementation in `tools/pembanding`.
//! Usage: kasus_acak <seed start> <count>
#![allow(clippy::unwrap_used)]

#[path = "../tests/bantu/mod.rs"]
mod bantu;
use bantu::*;
use faraid_core::*;
use std::io::Write;

fn main() {
    let mut arg = std::env::args().skip(1).map(|a| a.parse::<u64>().unwrap());
    let (awal, banyak) = (arg.next().unwrap(), arg.next().unwrap());
    let mut keluar = std::io::BufWriter::new(std::io::stdout().lock());
    for benih in awal..awal + banyak {
        let mut a = Acak::baru(benih + 1);
        let mut k = keluarga_acak(&mut a);
        if a.peluang(4) {
            keluarkan_acak(&mut a, &mut k);
        }
        if a.peluang(10) {
            k.kerabat_lain.kerabat_jauh = a.peluang(2);
            k.kerabat_lain.cicit = a.peluang(3);
            k.kerabat_lain.buyut = a.peluang(3);
            k.kerabat_lain.laki_laki_pihak_ayah = a.peluang(3);
            k.kerabat_lain.cucu_dari_anak_perempuan = a.sampai(2) as u32;
        }
        if a.peluang(2) {
            let pasangan = k.ahli.contains_key(&Kode::H) || k.ahli.contains_key(&Kode::W);
            k.harta = harta_acak(&mut a, pasangan);
        }
        let hasil: Vec<serde_json::Value> = Profil::SEMUA
            .iter()
            .map(|p| {
                let h = hitung(&k, *p);
                let mut v = serde_json::json!({ "s": h.nama_status() });
                if let Isi::HartaTidakCukup {
                    peninggalan,
                    kekurangan,
                } = h.isi
                {
                    v["kurang"] = serde_json::json!([peninggalan, kekurangan]);
                }
                if let Some(b) = h.pembagian() {
                    v["b"] = b
                        .penerima
                        .iter()
                        .map(|x| {
                            serde_json::json!([x.kode, x.pecahan_kelompok, x.rupiah_per_orang])
                        })
                        .collect();
                    v["sisa"] = serde_json::json!(b.sisa_belum_ditentukan);
                    v["bulat"] = serde_json::json!(b.sisa_pembulatan);
                    v["bersih"] = serde_json::json!(b.harta.as_ref().map(|x| x.warisan_bersih));
                    let mut t: Vec<&str> = b
                        .terhalang
                        .iter()
                        .filter(|x| !x.penghalang.is_empty())
                        .map(|x| x.kode.sebagai_teks())
                        .collect();
                    t.sort_unstable();
                    v["t"] = serde_json::json!(t);
                }
                v
            })
            .collect();
        writeln!(
            keluar,
            "{}",
            serde_json::json!({ "benih": benih, "kasus": k, "hasil": hasil })
        )
        .unwrap();
    }
}
