//! Shared helpers for the integration tests.
#![allow(dead_code, clippy::disallowed_types)]

use faraid_core::*;
use std::collections::BTreeMap;

/// Small deterministic generator (xorshift64*), so a failing seed can be replayed.
pub struct Acak(u64);

impl Acak {
    pub fn baru(benih: u64) -> Self {
        Self(benih.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn lanjut(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn sampai(&mut self, n: u64) -> u64 {
        (self.lanjut() >> 11) % n
    }
    pub fn peluang(&mut self, satu_dari: u64) -> bool {
        self.sampai(satu_dari) == 0
    }
}

pub fn keluarga(isi: &[(Kode, u32)]) -> Kasus {
    dari_peta(isi.iter().copied().collect())
}

/// Family only: the result carries fractions and no amounts.
pub fn dari_peta(ahli: BTreeMap<Kode, u32>) -> Kasus {
    let suami = ahli.get(&Kode::H).copied().unwrap_or(0) > 0;
    Kasus {
        pewaris: Pewaris {
            jenis: Some(if suami {
                Jenis::Perempuan
            } else {
                Jenis::LakiLaki
            }),
            muslim: Some(true),
            ..Pewaris::default()
        },
        ahli,
        harta: Harta {
            tanpa_nilai: true,
            ..Harta::default()
        },
        ..Kasus::default()
    }
}

pub fn dengan_warisan(mut k: Kasus, bersih: u64) -> Kasus {
    k.harta = Harta {
        pribadi: vec![Aset {
            jenis: "lainnya".into(),
            nilai: bersih,
        }],
        ..Harta::default()
    };
    k
}

/// Each code appears with a probability that keeps families realistic but varied.
pub fn keluarga_acak(a: &mut Acak) -> Kasus {
    let mut m = BTreeMap::new();
    match a.sampai(3) {
        0 => drop(m.insert(Kode::H, 1)),
        1 => drop(m.insert(Kode::W, 1 + a.sampai(4) as u32)),
        _ => {}
    }
    let jarang = 2 + a.sampai(4);
    for k in Kode::SEMUA.iter().skip(2) {
        if a.peluang(jarang) {
            let n = if k.maksimum() == 1 {
                1
            } else if a.peluang(200) {
                k.maksimum()
            } else {
                1 + a.sampai(4) as u32
            };
            m.insert(*k, n);
        }
    }
    dari_peta(m)
}

pub fn nominal_acak(a: &mut Acak) -> u64 {
    match a.sampai(12) {
        0..=2 => 0,
        3 => a.sampai(100),
        4 => a.sampai(faraid_core::harta::RUPIAH_MAKS),
        5 if a.peluang(20) => a.lanjut(),
        _ => a.sampai(5_000_000_000),
    }
}

pub fn harta_acak(a: &mut Acak, pasangan: bool) -> Harta {
    let mut h = Harta {
        pribadi: (0..a.sampai(3))
            .map(|_| Aset {
                jenis: "tanah".into(),
                nilai: nominal_acak(a),
            })
            .collect(),
        titipan: nominal_acak(a),
        piutang_tertagih: nominal_acak(a),
        piutang_ragu: nominal_acak(a),
        biaya_jenazah: a.sampai(50_000_000),
        semua_setuju: a.peluang(3),
        ..Harta::default()
    };
    if pasangan {
        h.bersama = (0..a.sampai(3)).map(|_| nominal_acak(a)).collect();
    }
    if a.peluang(3) {
        h.biaya_sakit = nominal_acak(a) / 10;
        h.hutang = vec![Hutang {
            kepada: String::new(),
            jumlah: nominal_acak(a) / 4,
        }];
    }
    for _ in 0..a.sampai(4) {
        h.wasiat.push(Wasiat {
            penerima: "x".into(),
            jumlah: nominal_acak(a) / 4,
            ke_ahli_waris: a.peluang(3),
        });
    }
    if a.peluang(5) {
        h.wasiat_wajibah = nominal_acak(a);
    }
    h
}

pub fn keluarkan_acak(a: &mut Acak, k: &mut Kasus) {
    for (kode, n) in k.ahli.clone() {
        if n > 0 && a.peluang(8) {
            let sebab = match a.sampai(5) {
                0 => Sebab::WafatLebihDulu,
                1 | 2 => Sebab::BukanMuslim,
                3 if matches!(kode, Kode::H | Kode::W) => Sebab::Bercerai,
                _ => Sebab::Perbuatan {
                    perbuatan: match a.sampai(4) {
                        0 => JenisPerbuatan::PembunuhanTidakSengaja,
                        1 => JenisPerbuatan::Lain,
                        _ => JenisPerbuatan::PembunuhanSengaja,
                    },
                    putusan_tetap: a.peluang(2),
                },
            };
            k.dikeluarkan.push(Dikeluarkan {
                kode,
                jumlah: 1 + a.sampai(u64::from(n)) as u32,
                sebab,
            });
        }
    }
}

/// Status, non-zero shares and refusal IDs: what "the same result" means.
pub fn inti(h: &Hasil) -> (String, Vec<(Kode, Pecahan)>, Vec<String>) {
    let bagian = h
        .pembagian()
        .map(|p| {
            p.penerima
                .iter()
                .filter(|x| x.pecahan_kelompok.positif())
                .map(|x| (x.kode, x.pecahan_kelompok))
                .collect()
        })
        .unwrap_or_default();
    let mut id: Vec<String> = match &h.isi {
        Isi::TidakDidukung { alasan }
        | Isi::Sementara {
            menunggu: alasan, ..
        } => alasan.iter().map(|a| a.id_aturan.clone()).collect(),
        _ => Vec::new(),
    };
    id.sort();
    id.dedup();
    (h.nama_status().into(), bagian, id)
}

/// Runs `kerja(bagian, total_bagian)` on a few threads. Half the cores, to stay polite.
pub fn paralel(kerja: impl Fn(u64, u64) + Sync) {
    let n = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).max(1)) as u64;
    std::thread::scope(|s| {
        for i in 0..n {
            let kerja = &kerja;
            s.spawn(move || kerja(i, n));
        }
    });
}
