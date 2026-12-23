//! Estate stage, section 2 of the rules file.

use crate::model::{Harta, Nilai, Profil, RingkasanHarta, Tahap, WasiatDilaksanakan};
use crate::pecahan::DiLuarJangkauan;
use crate::telusur::{Telusur, rupiah};

/// Largest amount the engine accepts, so every JSON number stays exact in JavaScript.
pub const RUPIAH_MAKS: u64 = 9_007_199_254_740_991;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HasilHarta {
    Siap(RingkasanHarta),
    TidakCukup { peninggalan: u64, kekurangan: u64 },
}

fn jumlahkan(nilai: impl IntoIterator<Item = u64>) -> Result<u64, DiLuarJangkauan> {
    let total = nilai
        .into_iter()
        .try_fold(0u64, |t, n| t.checked_add(n))
        .ok_or(DiLuarJangkauan)?;
    if total > RUPIAH_MAKS {
        Err(DiLuarJangkauan)
    } else {
        Ok(total)
    }
}

/// Splits `tersedia` in proportion to what each person asked for, rounded down.
fn sebanding(diminta: u64, total: u64, tersedia: u64) -> Result<u64, DiLuarJangkauan> {
    if total <= tersedia {
        return Ok(diminta);
    }
    let bagian = u128::from(diminta)
        .checked_mul(u128::from(tersedia))
        .and_then(|n| n.checked_div(u128::from(total)))
        .ok_or(DiLuarJangkauan)?;
    u64::try_from(bagian).map_err(|_| DiLuarJangkauan)
}

pub fn hitung_harta(
    harta: &Harta,
    profil: Profil,
    telusur: &mut Telusur,
) -> Result<HasilHarta, DiLuarJangkauan> {
    let pribadi = jumlahkan(harta.pribadi.iter().map(|a| a.nilai))?;
    let bersama = jumlahkan(harta.bersama.iter().copied())?;
    let separuh = jumlahkan(harta.bersama.iter().map(|n| n >> 1))?;
    let selisih = jumlahkan(harta.bersama.iter().map(|n| n & 1))?;
    let peninggalan = jumlahkan([pribadi, separuh, harta.piutang_tertagih])?;

    telusur.harta(
        "E-01",
        "Harta peninggalan",
        if bersama > 0 {
            format!(
                "Harta sendiri {}, ditambah separuh harta bersama {}, ditambah piutang yang bisa ditagih {}.",
                rupiah(pribadi), rupiah(separuh), rupiah(harta.piutang_tertagih)
            )
        } else {
            format!(
                "Harta sendiri {}, ditambah piutang yang bisa ditagih {}.",
                rupiah(pribadi),
                rupiah(harta.piutang_tertagih)
            )
        },
        None,
        peninggalan,
    );
    if selisih > 0 {
        telusur.catat(
            "E-01",
            format!("Harta bersama ganjil. Separuhnya dibulatkan ke bawah, selisih {} menjadi hak pasangan.", rupiah(selisih)),
        );
    }
    if harta.titipan > 0 {
        telusur.catat(
            "E-09",
            format!(
                "Titipan atau pinjaman {} dikembalikan kepada pemiliknya dan tidak dihitung.",
                rupiah(harta.titipan)
            ),
        );
    }
    if harta.piutang_ragu > 0 {
        telusur.catat("E-08", format!("Piutang ragu {} tidak dihitung. Bila nanti kembali, bagikan dengan pecahan yang sama.", rupiah(harta.piutang_ragu)));
    }
    if harta.hibah_anak > 0 {
        telusur.catat(
            "E-07",
            format!(
                "Hibah kepada anak {} dicatat saja dan tidak mengubah hitungan.",
                rupiah(harta.hibah_anak)
            ),
        );
    }

    let hutang = jumlahkan(harta.hutang.iter().map(|h| h.jumlah))?;
    let kewajiban = jumlahkan([harta.biaya_sakit, harta.biaya_jenazah, hutang])?;
    let mut sisa = i128::from(peninggalan);
    for (judul, nilai) in [
        ("Biaya pengobatan terakhir", harta.biaya_sakit),
        ("Biaya pemakaman", harta.biaya_jenazah),
        ("Hutang", hutang),
    ] {
        if nilai == 0 {
            continue;
        }
        let sebelum = u64::try_from(sisa).unwrap_or(0);
        sisa = sisa.checked_sub(i128::from(nilai)).ok_or(DiLuarJangkauan)?;
        telusur.harta(
            "E-02",
            judul,
            format!("{} dibayar lebih dulu dari peninggalan.", rupiah(nilai)),
            Some(sebelum),
            u64::try_from(sisa).unwrap_or(0),
        );
    }
    let Some(setelah) = peninggalan.checked_sub(kewajiban) else {
        let kekurangan = kewajiban.saturating_sub(peninggalan);
        telusur.catat("E-03", format!("Hutang dan biaya lebih besar dari harta sebesar {}. Ahli waris tidak wajib menutup melebihi harta peninggalan.", rupiah(kekurangan)));
        return Ok(HasilHarta::TidakCukup {
            peninggalan,
            kekurangan,
        });
    };

    let batas = setelah.checked_div(3).ok_or(DiLuarJangkauan)?;
    let berlaku: Vec<u64> = harta
        .wasiat
        .iter()
        .map(|w| {
            if w.ke_ahli_waris && !harta.semua_setuju {
                0
            } else {
                w.jumlah
            }
        })
        .collect();
    let total = jumlahkan(berlaku.iter().copied())?;
    let tersedia = if harta.semua_setuju { setelah } else { batas };
    let wasiat = total.min(tersedia);
    let mut rincian = Vec::new();
    for (w, minta) in harta.wasiat.iter().zip(&berlaku) {
        rincian.push(WasiatDilaksanakan {
            penerima: w.penerima.clone(),
            diminta: w.jumlah,
            dilaksanakan: sebanding(*minta, total, wasiat)?,
        });
    }
    let dibayar = jumlahkan(rincian.iter().map(|r| r.dilaksanakan))?;
    if harta.wasiat.iter().any(|w| w.ke_ahli_waris) && !harta.semua_setuju {
        telusur.catat(
            "E-05",
            "Wasiat kepada ahli waris tidak dilaksanakan karena belum disetujui semua ahli waris."
                .into(),
        );
    }
    if total > tersedia {
        telusur.catat("E-04", format!("Wasiat yang diminta {} melebihi batas {}, jadi dikurangi sebanding antar penerima.", rupiah(total), rupiah(tersedia)));
    }
    let setelah_wasiat = setelah.checked_sub(wasiat).ok_or(DiLuarJangkauan)?;
    if !harta.wasiat.is_empty() {
        telusur.harta(
            "E-04",
            "Wasiat",
            format!("Wasiat yang dilaksanakan {}.", rupiah(wasiat)),
            Some(setelah),
            setelah_wasiat,
        );
    }

    let mut wajibah = 0;
    if harta.wasiat_wajibah > 0 {
        if profil == Profil::Khi {
            wajibah = harta.wasiat_wajibah.min(batas).min(setelah_wasiat);
            telusur.harta(
                "E-06",
                "Wasiat wajibah",
                format!("Untuk anak atau orang tua angkat {}.", rupiah(wajibah)),
                Some(setelah_wasiat),
                setelah_wasiat.saturating_sub(wajibah),
            );
            if wasiat > 0 {
                telusur.tunggu(
                    "E-06",
                    "Batas gabungan wasiat dan wasiat wajibah menunggu pakar.".into(),
                );
            }
        } else {
            telusur.catat(
                "E-06",
                "Wasiat wajibah hanya dikenal di KHI, jadi tidak dihitung di rujukan ini.".into(),
            );
        }
    }
    let bersih = setelah_wasiat.checked_sub(wajibah).ok_or(DiLuarJangkauan)?;
    telusur.langkah(
        Tahap::Harta,
        "E-02",
        "Warisan yang dibagi",
        "Sisa harta setelah kewajiban dan wasiat.".into(),
        None,
        Some(Nilai::Rupiah(bersih)),
    );

    Ok(HasilHarta::Siap(RingkasanHarta {
        peninggalan,
        selisih_harta_bersama: selisih,
        setelah_kewajiban: setelah,
        batas_wasiat: batas,
        wasiat_dilaksanakan: wasiat,
        rincian_wasiat: rincian,
        sisa_pembulatan_wasiat: wasiat.saturating_sub(dibayar),
        wasiat_wajibah: wajibah,
        warisan_bersih: bersih,
    }))
}
