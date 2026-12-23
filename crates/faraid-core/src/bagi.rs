//! Share algorithm, sections 4 to 8 of the rules file.

use crate::model::{Alasan, Kode, Nilai, Profil, Tahap, Terhalang};
use crate::pecahan::{DiLuarJangkauan, Pecahan};
use crate::telusur::Telusur;
use core::cmp::Ordering;
use std::collections::BTreeMap;

pub type Jumlah = BTreeMap<Kode, u32>;

/// Male relatives on the father's side, nearest first.
pub const KERABAT_AYAH: [Kode; 6] = [Kode::NB, Kode::NA, Kode::PB, Kode::PA, Kode::QB, Kode::QA];

#[derive(Debug, Clone)]
pub struct Kelompok {
    pub kode: Kode,
    pub jumlah: u32,
    pub pecahan: Pecahan,
    pub id_aturan: Vec<&'static str>,
    pub alasan: String,
}

#[derive(Debug, Clone)]
pub struct Bagian {
    pub kelompok: Vec<Kelompok>,
    pub terhalang: Vec<Terhalang>,
    pub sisa: Pecahan,
}

#[derive(Debug, Clone)]
pub enum HasilBagi {
    Ada(Bagian),
    Tolak(Vec<Alasan>),
}

struct Hitungan<'a> {
    profil: Profil,
    /// Everybody who passed screening.
    awal: &'a Jumlah,
    /// Those who are not blocked.
    hidup: Jumlah,
    terhalang: Vec<Terhalang>,
    kelompok: Vec<Kelompok>,
    telusur: &'a mut Telusur,
}

fn ambil(j: &Jumlah, k: Kode) -> u32 {
    j.get(&k).copied().unwrap_or(0)
}

fn pecahan(atas: i128, bawah: i128) -> Result<Pecahan, DiLuarJangkauan> {
    Pecahan::baru(atas, bawah)
}

fn tolak(id: &'static str) -> Alasan {
    let pesan = crate::aturan::cari(id).map_or("", |a| a.penjelasan);
    Alasan {
        id_aturan: id.into(),
        pesan: pesan.into(),
    }
}

pub fn daftar_nama(kode: &[Kode]) -> String {
    kode.iter()
        .map(|k| k.nama().to_lowercase())
        .collect::<Vec<_>>()
        .join(", ")
}

impl Hitungan<'_> {
    fn n(&self, k: Kode) -> u32 {
        ambil(&self.hidup, k)
    }

    fn ada(&self, k: Kode) -> bool {
        self.n(k) > 0
    }

    fn semula(&self, k: Kode) -> bool {
        ambil(self.awal, k) > 0
    }

    fn salah_satu(&self, kode: &[Kode]) -> Vec<Kode> {
        kode.iter().copied().filter(|k| self.semula(*k)).collect()
    }

    fn keturunan(&self) -> bool {
        use Kode::{D, S, SD, SS};
        [S, D, SS, SD].iter().any(|k| self.semula(*k))
    }

    fn putri(&self) -> bool {
        self.semula(Kode::D) || self.semula(Kode::SD)
    }

    fn halangi(&mut self, id: &'static str, target: &[Kode], penghalang: &[Kode]) {
        if penghalang.is_empty() {
            return;
        }
        for k in target {
            let Some(jumlah) = self.hidup.remove(k) else {
                continue;
            };
            let alasan = format!(
                "{} tidak menerima karena ada {}.",
                k.nama(),
                daftar_nama(penghalang)
            );
            self.telusur.langkah(
                Tahap::AhliWaris,
                id,
                k.nama(),
                alasan.clone(),
                None,
                Some(Nilai::Pecahan(Pecahan::NOL)),
            );
            self.terhalang.push(Terhalang {
                kode: *k,
                nama: k.nama().into(),
                jumlah,
                penghalang: penghalang.to_vec(),
                id_aturan: id.into(),
                alasan,
            });
        }
    }

    fn hajb_awal(&mut self) {
        use Kode::{CB, CS, D, F, FB, FS, GF, GMm, GMp, M, S, SD, SS, U};
        let ayah = self.salah_satu(&[F]);
        self.halangi("HJ-01", &[GF], &ayah);
        if self.profil != Profil::Hanbali {
            self.halangi("HJ-01", &[GMp], &ayah);
        }
        let ibu = self.salah_satu(&[M]);
        self.halangi("HJ-02", &[GMm, GMp], &ibu);
        let putra = self.salah_satu(&[S]);
        self.halangi("HJ-03", &[SS, SD], &putra);
        let p = self.salah_satu(&[S, D, SS, SD, F, GF]);
        self.halangi("HJ-04", &[U], &p);
        let p = self.salah_satu(&[S, SS, F]);
        self.halangi("HJ-05", &[FB, FS, CB, CS], &p);
        if self.profil == Profil::Hanafi {
            let p = self.salah_satu(&[GF]);
            self.halangi("HJ-06", &[FB, FS, CB, CS], &p);
        }
        if self.profil == Profil::Khi {
            let p = self.salah_satu(&[S, D]);
            self.halangi("HJ-07", &[FB, FS, CB, CS], &p);
        }
    }

    fn hajb_akhir(&mut self) {
        use Kode::{CB, CS, D, F, FB, FS, GF, S, SD, SS};
        if self.ada(FB) {
            self.halangi("HJ-08", &[CB, CS], &[FB]);
        }
        if self.ada(FS) && self.putri() {
            self.halangi("HJ-09", &[CB, CS], &[FS]);
        }
        if self.n(FS) >= 2 && !self.ada(CB) {
            self.halangi("HJ-10", &[CS], &[FS]);
        }
        if self.n(D) >= 2 && !self.ada(SS) {
            self.halangi("HJ-11", &[SD], &[D]);
        }
        let mut p = self.salah_satu(&[S, SS, F, GF, FB, CB]);
        if self.putri() {
            p.extend(self.salah_satu(&[FS, CS]));
        }
        self.halangi("HJ-12", &KERABAT_AYAH, &p);
        let terdekat = KERABAT_AYAH.iter().position(|k| self.ada(*k));
        if let Some((depan, belakang)) =
            terdekat.and_then(|i| KERABAT_AYAH.split_at_checked(i.saturating_add(1)))
            && let Some(dekat) = depan.last()
        {
            self.halangi("HJ-12", belakang, &[*dekat]);
        }
    }

    fn beri(
        &mut self,
        kode: Kode,
        bagian: Pecahan,
        id: &'static str,
        alasan: String,
    ) -> Result<(), DiLuarJangkauan> {
        let sebelum = self
            .kelompok
            .iter()
            .find(|g| g.kode == kode)
            .map(|g| g.pecahan);
        let sesudah = sebelum.unwrap_or(Pecahan::NOL).tambah(bagian)?;
        self.telusur.langkah(
            Tahap::Bagian,
            id,
            kode.nama(),
            alasan.clone(),
            sebelum.map(Nilai::Pecahan),
            Some(Nilai::Pecahan(sesudah)),
        );
        if let Some(g) = self.kelompok.iter_mut().find(|g| g.kode == kode) {
            g.pecahan = sesudah;
            g.id_aturan.push(id);
            g.alasan = format!("{} {}", g.alasan, alasan);
        } else {
            let jumlah = self.n(kode);
            self.kelompok.push(Kelompok {
                kode,
                jumlah,
                pecahan: sesudah,
                id_aturan: vec![id],
                alasan,
            });
        }
        Ok(())
    }

    fn jumlah_bagian(&self) -> Result<Pecahan, DiLuarJangkauan> {
        self.kelompok
            .iter()
            .try_fold(Pecahan::NOL, |t, g| t.tambah(g.pecahan))
    }

    fn bagian_tetap(&mut self, saudara: u32, kakek_berbagi: bool) -> Result<(), DiLuarJangkauan> {
        use Kode::{CB, CS, D, F, FB, FS, GF, GMm, GMp, H, M, S, SS, U, W};
        let turun = self.keturunan();
        let setengah = pecahan(1, 2)?;
        let dua_pertiga = pecahan(2, 3)?;
        let sepertiga = pecahan(1, 3)?;
        let seperenam = pecahan(1, 6)?;
        let ket = if turun {
            "ada keturunan"
        } else {
            "tidak ada keturunan"
        };

        let mut pasangan = Pecahan::NOL;
        if self.ada(H) {
            pasangan = if turun { pecahan(1, 4)? } else { setengah };
            self.beri(
                H,
                pasangan,
                "T-01",
                format!("Suami menerima {pasangan} karena {ket}."),
            )?;
        }
        if self.ada(W) {
            pasangan = if turun {
                pecahan(1, 8)?
            } else {
                pecahan(1, 4)?
            };
            self.beri(
                W,
                pasangan,
                "T-02",
                format!("Istri menerima {pasangan} karena {ket}."),
            )?;
        }
        if self.ada(M) {
            if turun || saudara >= 2 {
                let sebab = if turun {
                    "ada keturunan"
                } else {
                    "ada dua saudara atau lebih"
                };
                self.beri(
                    M,
                    seperenam,
                    "T-03",
                    format!("Ibu menerima 1/6 karena {sebab}."),
                )?;
            } else if self.ada(F) && pasangan.positif() {
                let b = Pecahan::SATU.kurang(pasangan)?.kali(sepertiga)?;
                self.beri(M, b, "T-04", format!("Ibu menerima 1/3 dari sisa setelah bagian pasangan, yaitu {b}, karena bersama ayah."))?;
            } else {
                self.beri(
                    M,
                    sepertiga,
                    "T-05",
                    "Ibu menerima 1/3 karena tidak ada keturunan dan saudara kurang dari dua."
                        .into(),
                )?;
            }
        }
        let nenek = self.n(GMm).saturating_add(self.n(GMp));
        for k in [GMm, GMp] {
            if self.ada(k) {
                let b = seperenam.bagi_orang(nenek)?;
                let teks = if nenek > 1 {
                    "Bagian nenek 1/6 dibagi rata."
                } else {
                    "Nenek menerima 1/6."
                };
                self.beri(k, b, "T-06", teks.into())?;
            }
        }
        if self.ada(F) && turun {
            self.beri(
                F,
                seperenam,
                "T-07",
                "Ayah menerima 1/6 karena ada keturunan.".into(),
            )?;
        }
        if self.ada(GF) && turun && !kakek_berbagi {
            self.beri(
                GF,
                seperenam,
                "T-08",
                "Kakek menerima 1/6 karena ada keturunan.".into(),
            )?;
        }
        if self.ada(D) && !self.ada(S) {
            let b = if self.n(D) == 1 {
                setengah
            } else {
                dua_pertiga
            };
            self.beri(
                D,
                b,
                "T-09",
                format!("Anak perempuan menerima {b} karena tidak ada anak laki-laki."),
            )?;
        }
        if self.ada(Kode::SD) && !self.ada(SS) {
            let (b, sebab) = match (self.semula(D), self.n(Kode::SD)) {
                (true, _) => (seperenam, "bersama satu anak perempuan"),
                (false, 1) => (setengah, "tidak ada anak"),
                (false, _) => (dua_pertiga, "tidak ada anak"),
            };
            self.beri(
                Kode::SD,
                b,
                "T-10",
                format!("Cucu perempuan menerima {b} karena {sebab}."),
            )?;
        }
        let tanpa_putri_dan_kakek = !self.putri() && !self.ada(GF);
        if self.ada(FS) && !self.ada(FB) && tanpa_putri_dan_kakek {
            let b = if self.n(FS) == 1 {
                setengah
            } else {
                dua_pertiga
            };
            self.beri(FS, b, "T-11", format!("Saudari kandung menerima {b} karena tidak ada saudara laki-laki kandung dan keturunan."))?;
        }
        if self.ada(CS) && !self.ada(CB) && tanpa_putri_dan_kakek {
            let (b, sebab) = match (self.ada(FS), self.n(CS)) {
                (true, _) => (seperenam, "bersama satu saudari kandung"),
                (false, 1) => (setengah, "tidak ada saudara lain yang menghalangi"),
                (false, _) => (dua_pertiga, "tidak ada saudara lain yang menghalangi"),
            };
            self.beri(
                CS,
                b,
                "T-12",
                format!("Saudari seayah menerima {b} karena {sebab}."),
            )?;
        }
        if self.ada(U) {
            let (b, teks) = if self.n(U) == 1 {
                (
                    seperenam,
                    "Saudara seibu menerima 1/6 karena hanya satu orang.",
                )
            } else {
                (
                    sepertiga,
                    "Saudara seibu berbagi rata 1/3 karena dua orang atau lebih.",
                )
            };
            self.beri(U, b, "T-13", teks.into())?;
        }
        Ok(())
    }

    /// Gives `sisa` to a male and female group, two parts to one.
    fn dua_banding_satu(
        &mut self,
        id: &'static str,
        putra: Kode,
        putri: Kode,
        sisa: Pecahan,
    ) -> Result<(), DiLuarJangkauan> {
        let (l, p) = (self.n(putra), self.n(putri));
        let bobot_l = i128::from(l).saturating_mul(2);
        let total = bobot_l.saturating_add(i128::from(p));
        for (k, orang, bobot) in [(putra, l, bobot_l), (putri, p, i128::from(p))] {
            if orang == 0 {
                continue;
            }
            let b = sisa.kali(pecahan(bobot, total)?)?;
            let teks = if sisa.nol() {
                habis(k)
            } else if l > 0 && p > 0 {
                format!(
                    "{} menerima sisa {sisa} bersama, laki-laki dua kali perempuan.",
                    k.nama()
                )
            } else {
                format!("{} menerima seluruh sisa, yaitu {sisa}.", k.nama())
            };
            self.beri(k, b, id, teks)?;
        }
        Ok(())
    }

    fn satu_penerima_sisa(
        &mut self,
        id: &'static str,
        k: Kode,
        sisa: Pecahan,
    ) -> Result<(), DiLuarJangkauan> {
        let teks = if sisa.nol() {
            habis(k)
        } else {
            format!("{} menerima sisa, yaitu {sisa}.", k.nama())
        };
        self.beri(k, sisa, id, teks)
    }

    /// Returns `false` when nobody takes the residue.
    fn bagi_sisa(&mut self, sisa: Pecahan) -> Result<bool, DiLuarJangkauan> {
        use Kode::{CB, CS, D, F, FB, FS, GF, S, SD, SS};
        if self.ada(S) {
            self.dua_banding_satu("SI-01", S, D, sisa)?;
        } else if self.ada(SS) {
            self.dua_banding_satu("SI-02", SS, SD, sisa)?;
        } else if self.ada(F) {
            self.satu_penerima_sisa("SI-03", F, sisa)?;
        } else if self.ada(GF) {
            self.satu_penerima_sisa("SI-04", GF, sisa)?;
        } else if self.ada(FB) {
            self.dua_banding_satu("SI-06", FB, FS, sisa)?;
        } else if self.ada(FS) && self.putri() {
            self.satu_penerima_sisa("SI-07", FS, sisa)?;
        } else if self.ada(CB) {
            self.dua_banding_satu("SI-08", CB, CS, sisa)?;
        } else if self.ada(CS) && self.putri() {
            self.satu_penerima_sisa("SI-09", CS, sisa)?;
        } else if let Some(k) = KERABAT_AYAH.iter().copied().find(|k| self.ada(*k)) {
            self.satu_penerima_sisa("SI-10", k, sisa)?;
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    /// Section 7.1. Returns a refusal when the grandfather would use up the residue.
    fn kakek_dan_saudara(&mut self) -> Result<Option<Alasan>, DiLuarJangkauan> {
        use Kode::{CB, CS, FB, FS, GF};
        let tetap = self.jumlah_bagian()?;
        let r = Pecahan::SATU.kurang(tetap)?;
        let (putra, putri) = if self.ada(FB) || self.ada(FS) {
            (FB, FS)
        } else {
            (CB, CS)
        };
        let n = i128::from(self.n(putra))
            .saturating_mul(2)
            .saturating_add(i128::from(self.n(putri)))
            .saturating_add(2);
        let berbagi = r.kali(pecahan(2, n)?)?;
        let sepertiga = pecahan(1, 3)?;
        let kakek = if tetap.nol() {
            berbagi.terbesar(sepertiga)?
        } else {
            berbagi
                .terbesar(r.kali(sepertiga)?)?
                .terbesar(pecahan(1, 6)?)?
        };
        if kakek.banding(r)? != Ordering::Less {
            return Ok(Some(tolak("X-06")));
        }
        self.beri(
            GF,
            kakek,
            "SI-05",
            format!("Kakek berbagi dengan saudara. Bagian terbesar baginya adalah {kakek}."),
        )?;
        self.dua_banding_satu("SI-05", putra, putri, r.kurang(kakek)?)?;
        Ok(None)
    }

    fn musytarakah(&self, sisa: Pecahan) -> bool {
        use Kode::{F, FB, GF, GMm, GMp, H, M, U};
        self.ada(H)
            && (self.ada(M) || self.ada(GMm) || self.ada(GMp))
            && self.n(U) >= 2
            && self.ada(FB)
            && !self.keturunan()
            && !self.semula(F)
            && !self.semula(GF)
            && sisa.nol()
    }

    fn berbagi_sepertiga(&mut self) -> Result<(), DiLuarJangkauan> {
        use Kode::{FB, FS, U};
        let orang = self
            .n(U)
            .saturating_add(self.n(FB))
            .saturating_add(self.n(FS));
        let per_orang = pecahan(1, 3)?.bagi_orang(orang)?;
        for k in [U, FB, FS] {
            if !self.ada(k) {
                continue;
            }
            let b = per_orang.kali(pecahan(i128::from(self.n(k)), 1)?)?;
            self.ubah(
                k,
                b,
                "MS-01",
                format!(
                    "{} berbagi rata dalam 1/3, setiap orang {per_orang}.",
                    k.nama()
                ),
            );
        }
        Ok(())
    }

    fn ubah(&mut self, k: Kode, baru: Pecahan, id: &'static str, alasan: String) {
        let Some(g) = self.kelompok.iter_mut().find(|g| g.kode == k) else {
            return;
        };
        let lama = g.pecahan;
        g.pecahan = baru;
        g.id_aturan.push(id);
        g.alasan = if lama.nol() {
            alasan.clone()
        } else {
            format!("{} {}", g.alasan, alasan)
        };
        self.telusur.langkah(
            Tahap::Bagian,
            id,
            k.nama(),
            alasan,
            Some(Nilai::Pecahan(lama)),
            Some(Nilai::Pecahan(baru)),
        );
    }

    /// Multiplies the chosen groups so they fill `target`.
    fn skala(
        &mut self,
        id: &'static str,
        kode: &[Kode],
        faktor: Pecahan,
        kata: &str,
    ) -> Result<(), DiLuarJangkauan> {
        for k in kode {
            let Some(lama) = self
                .kelompok
                .iter()
                .find(|g| g.kode == *k)
                .map(|g| g.pecahan)
            else {
                continue;
            };
            if lama.nol() {
                continue;
            }
            let baru = lama.kali(faktor)?;
            self.ubah(
                *k,
                baru,
                id,
                format!(
                    "Bagian {} {kata} dari {lama} menjadi {baru}.",
                    k.nama().to_lowercase()
                ),
            );
        }
        Ok(())
    }
}

fn habis(k: Kode) -> String {
    format!(
        "{} tidak menerima karena bagian tetap sudah menghabiskan harta.",
        k.nama()
    )
}

pub fn bagi(
    awal: &Jumlah,
    profil: Profil,
    telusur: &mut Telusur,
) -> Result<HasilBagi, DiLuarJangkauan> {
    use Kode::{CB, CS, F, FB, FS, GF, GMm, GMp, H, M, SD, SS, U, W};
    let khi = profil == Profil::Khi;
    let ada = |k: Kode| ambil(awal, k) > 0;

    if !awal.values().any(|n| *n > 0) {
        return Ok(HasilBagi::Tolak(vec![tolak("L-02")]));
    }

    // Step 1: count siblings before anybody is blocked.
    let saudara = [FB, FS, CB, CS, U]
        .iter()
        .fold(0u32, |t, k| t.saturating_add(ambil(awal, *k)));

    // Step 2: X-01 to X-04.
    if khi {
        let mut alasan = Vec::new();
        if ada(SS) || ada(SD) {
            alasan.push(tolak("X-01"));
        }
        if ada(GF) && !ada(F) {
            alasan.push(tolak("X-02"));
        }
        if (ada(GMm) || ada(GMp)) && !ada(M) {
            alasan.push(tolak("X-03"));
        }
        if KERABAT_AYAH.iter().any(|k| ada(*k)) {
            alasan.push(tolak("X-04"));
        }
        if !alasan.is_empty() {
            return Ok(HasilBagi::Tolak(alasan));
        }
    }

    let hidup: Jumlah = awal
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(k, n)| (*k, *n))
        .collect();
    let mut h = Hitungan {
        profil,
        awal,
        hidup,
        terhalang: Vec::new(),
        kelompok: Vec::new(),
        telusur,
    };

    // Step 3: rules 1 to 7, then X-05, then rules 8 to 12.
    h.hajb_awal();
    let kandung = h.ada(FB) || h.ada(FS);
    let seayah = h.ada(CB) || h.ada(CS);
    if h.ada(GF) && kandung && seayah {
        return Ok(HasilBagi::Tolak(vec![tolak("X-05")]));
    }
    if khi && kandung && seayah {
        return Ok(HasilBagi::Tolak(vec![tolak("X-08")]));
    }
    let kakek_berbagi = h.ada(GF) && (kandung || seayah);
    h.hajb_akhir();

    // Step 4: fixed shares.
    h.bagian_tetap(saudara, kakek_berbagi)?;

    // Step 5 and 6: residue, then the special cases.
    if kakek_berbagi {
        if let Some(a) = h.kakek_dan_saudara()? {
            return Ok(HasilBagi::Tolak(vec![a]));
        }
        return Ok(HasilBagi::Ada(selesai(h, Pecahan::NOL)));
    }
    let tetap = h.jumlah_bagian()?;
    let sisa = Pecahan::SATU.kurang(tetap)?;
    let sisa_positif = if sisa.positif() { sisa } else { Pecahan::NOL };
    if h.musytarakah(sisa) {
        match profil {
            Profil::Khi => return Ok(HasilBagi::Tolak(vec![tolak("MS-03")])),
            Profil::Syafii | Profil::Maliki => {
                h.bagi_sisa(sisa_positif)?;
                h.berbagi_sepertiga()?;
            }
            Profil::Hanafi | Profil::Hanbali => {
                h.bagi_sisa(sisa_positif)?;
                let sumber = if profil == Profil::Hanbali {
                    "Sumber berselisih: sebagian menyatakan saudara kandung ikut berbagi dalam 1/3 milik saudara seibu."
                } else {
                    "Saudara kandung tidak ikut berbagi dalam 1/3 milik saudara seibu."
                };
                h.telusur.catat("MS-02", sumber.into());
            }
        }
        return Ok(HasilBagi::Ada(selesai(h, Pecahan::NOL)));
    }
    let ada_penerima_sisa = h.bagi_sisa(sisa_positif)?;
    let semua: Vec<Kode> = h.kelompok.iter().map(|g| g.kode).collect();

    if tetap.banding(Pecahan::SATU)? == Ordering::Greater {
        h.skala("AU-01", &semua, Pecahan::SATU.bagi(tetap)?, "dikecilkan")?;
        return Ok(HasilBagi::Ada(selesai(h, Pecahan::NOL)));
    }
    if ada_penerima_sisa || sisa.nol() {
        return Ok(HasilBagi::Ada(selesai(h, Pecahan::NOL)));
    }
    let selain_pasangan: Vec<Kode> = semua
        .iter()
        .copied()
        .filter(|k| !matches!(k, H | W))
        .collect();
    if selain_pasangan.is_empty() {
        if khi {
            return Ok(HasilBagi::Tolak(vec![tolak("X-07")]));
        }
        h.telusur.tunggu(
            "RD-03",
            format!("Sisa {sisa} belum ditentukan. Penerimanya menunggu pakar."),
        );
        return Ok(HasilBagi::Ada(selesai(h, sisa)));
    }
    if khi {
        h.skala("RD-01", &semua, Pecahan::SATU.bagi(tetap)?, "ditambah")?;
    } else {
        let pasangan = h
            .kelompok
            .iter()
            .filter(|g| matches!(g.kode, H | W))
            .try_fold(Pecahan::NOL, |t, g| t.tambah(g.pecahan))?;
        let faktor = Pecahan::SATU
            .kurang(pasangan)?
            .bagi(tetap.kurang(pasangan)?)?;
        h.skala("RD-02", &selain_pasangan, faktor, "ditambah")?;
        if matches!(profil, Profil::Syafii | Profil::Maliki) {
            h.telusur.catat("RD-02", "Pendapat awal mazhab ini menyerahkan sisa harta ke baitul mal. Hitungan ini memakai pendapat ulama belakangan.".into());
        }
    }
    Ok(HasilBagi::Ada(selesai(h, Pecahan::NOL)))
}

fn selesai(h: Hitungan<'_>, sisa: Pecahan) -> Bagian {
    Bagian {
        kelompok: h.kelompok,
        terhalang: h.terhalang,
        sisa,
    }
}
