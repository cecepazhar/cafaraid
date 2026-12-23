//! Rule registry. Every share, exclusion and step refers to an ID in this table.
//!
//! Only the owner may add a profile to `disetujui`, and only with a signed review.

use crate::model::{Profil, StatusReview};
use serde::Serialize;

pub const VERSI_ATURAN: &str = "0.2.0-draf";

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Aturan {
    pub id: &'static str,
    pub profil: &'static [Profil],
    /// Profiles whose reviewer approved this rule.
    pub disetujui: &'static [Profil],
    pub sumber: &'static str,
    pub penjelasan: &'static str,
}

const SEMUA: &[Profil] = &Profil::SEMUA;
const MAZHAB: &[Profil] = &Profil::MAZHAB;
const KHI: &[Profil] = &[Profil::Khi];
const HANAFI: &[Profil] = &[Profil::Hanafi];
const SYAFII_MALIKI: &[Profil] = &[Profil::Syafii, Profil::Maliki];
const HANAFI_HANBALI: &[Profil] = &[Profil::Hanafi, Profil::Hanbali];
const BERBAGI_KAKEK: &[Profil] = &[Profil::Syafii, Profil::Maliki, Profil::Hanbali];

macro_rules! aturan {
    ($($id:literal, $profil:expr, $sumber:literal, $jelas:literal;)*) => {
        pub const ATURAN: &[Aturan] = &[$(Aturan {
            id: $id, profil: $profil, disetujui: &[], sumber: $sumber, penjelasan: $jelas,
        }),*];
    };
}

aturan! {
    "E-01", SEMUA, "KHI 96; aturan engine Bab 2", "Separuh harta bersama milik pasangan yang masih hidup. Separuh lainnya masuk peninggalan.";
    "E-02", SEMUA, "KHI 171, 175; aturan engine Bab 2", "Biaya sakit, biaya jenazah, dan hutang dibayar lebih dulu dari peninggalan.";
    "E-03", SEMUA, "KHI 175; aturan engine Bab 2", "Hutang yang melebihi harta tidak menjadi beban pribadi ahli waris.";
    "E-04", SEMUA, "KHI 195, 201; aturan engine Bab 2", "Wasiat paling banyak sepertiga, kecuali semua ahli waris setuju.";
    "E-05", SEMUA, "KHI 195; aturan engine Bab 2", "Wasiat kepada ahli waris hanya berlaku bila semua ahli waris setuju.";
    "E-06", KHI, "KHI 209; aturan engine Bab 2", "Anak angkat atau orang tua angkat dapat menerima wasiat wajibah, paling banyak sepertiga.";
    "E-07", SEMUA, "KHI 211; aturan engine Bab 2", "Hibah kepada anak dicatat, tetapi tidak mengubah hitungan.";
    "E-08", SEMUA, "Aturan engine Bab 2", "Piutang yang diragukan kembali tidak dihitung.";
    "E-09", SEMUA, "PRD Bab 4", "Titipan dan pinjaman milik orang lain bukan harta warisan.";
    "P-01", SEMUA, "KHI 171; aturan engine Bab 3", "Pewaris harus Muslim.";
    "P-02", SEMUA, "KHI 171; aturan engine Bab 3", "Orang yang wafat lebih dulu dari pewaris bukan ahli waris.";
    "P-03", SEMUA, "KHI 171; aturan engine Bab 3", "Orang yang bukan Muslim bukan ahli waris.";
    "P-04", SEMUA, "Aturan engine Bab 3", "Pasangan yang sudah bercerai bukan ahli waris.";
    "P-05", SEMUA, "KHI 173; aturan engine Bab 3", "Orang yang berbuat jahat terhadap pewaris terhalang. Di KHI, ini butuh putusan hakim berkekuatan tetap.";
    "P-06", SEMUA, "Aturan engine Bab 3", "Keadaan ini belum boleh dihitung sampai pakar menetapkan caranya.";
    "HJ-01", SEMUA, "Aturan engine Bab 5 no. 1", "Ayah menghalangi kakek. Ayah juga menghalangi nenek dari ayah, kecuali di Hanbali.";
    "HJ-02", SEMUA, "Aturan engine Bab 5 no. 2", "Ibu menghalangi semua nenek.";
    "HJ-03", SEMUA, "Aturan engine Bab 5 no. 3", "Anak laki-laki menghalangi cucu.";
    "HJ-04", SEMUA, "KHI 181; aturan engine Bab 5 no. 4", "Keturunan, ayah, dan kakek menghalangi saudara seibu.";
    "HJ-05", SEMUA, "Aturan engine Bab 5 no. 5", "Anak laki-laki, cucu laki-laki, dan ayah menghalangi saudara kandung dan seayah.";
    "HJ-06", HANAFI, "Aturan engine Bab 5 no. 6", "Di Hanafi, kakek menghalangi saudara kandung dan seayah.";
    "HJ-07", KHI, "KHI 181-182; aturan engine Bab 5 no. 7", "Di KHI, anak laki-laki maupun perempuan menghalangi saudara.";
    "HJ-08", SEMUA, "Aturan engine Bab 5 no. 8", "Saudara laki-laki kandung menghalangi saudara seayah.";
    "HJ-09", MAZHAB, "Aturan engine Bab 5 no. 9", "Saudari kandung yang menerima sisa bersama anak perempuan menghalangi saudara seayah.";
    "HJ-10", SEMUA, "Aturan engine Bab 5 no. 10", "Dua saudari kandung atau lebih menghalangi saudari seayah bila tidak ada saudara laki-laki seayah.";
    "HJ-11", MAZHAB, "Aturan engine Bab 5 no. 11", "Dua anak perempuan atau lebih menghalangi cucu perempuan bila tidak ada cucu laki-laki.";
    "HJ-12", MAZHAB, "Aturan engine Bab 5 no. 12", "Kerabat laki-laki yang lebih dekat menghalangi yang lebih jauh.";
    "T-01", SEMUA, "KHI 179; aturan engine Bab 6", "Suami menerima 1/2 bila tidak ada keturunan, dan 1/4 bila ada.";
    "T-02", SEMUA, "KHI 180; aturan engine Bab 6", "Istri menerima 1/4 bila tidak ada keturunan, dan 1/8 bila ada. Dibagi rata bila lebih dari satu.";
    "T-03", SEMUA, "KHI 178; aturan engine Bab 6", "Ibu menerima 1/6 bila ada keturunan, atau ada dua saudara atau lebih.";
    "T-04", SEMUA, "KHI 178; aturan engine Bab 6", "Ibu menerima 1/3 dari sisa setelah bagian pasangan bila bersama ayah.";
    "T-05", SEMUA, "KHI 178; aturan engine Bab 6", "Ibu menerima 1/3 bila tidak ada keturunan dan saudara kurang dari dua.";
    "T-06", MAZHAB, "Aturan engine Bab 6", "Nenek menerima 1/6, dibagi rata bila lebih dari satu.";
    "T-07", SEMUA, "KHI 177; aturan engine Bab 6", "Ayah menerima 1/6 bila ada keturunan.";
    "T-08", MAZHAB, "Aturan engine Bab 6", "Kakek menerima 1/6 bila ada keturunan dan tidak ada saudara yang berhak.";
    "T-09", SEMUA, "KHI 176; aturan engine Bab 6", "Satu anak perempuan menerima 1/2. Dua atau lebih menerima 2/3.";
    "T-10", MAZHAB, "Aturan engine Bab 6", "Cucu perempuan menerima 1/2 atau 2/3 bila tidak ada anak, dan 1/6 bila bersama satu anak perempuan.";
    "T-11", SEMUA, "KHI 182; aturan engine Bab 6", "Satu saudari kandung menerima 1/2. Dua atau lebih menerima 2/3.";
    "T-12", SEMUA, "KHI 182; aturan engine Bab 6", "Satu saudari seayah menerima 1/2, dua atau lebih 2/3, dan 1/6 bila bersama satu saudari kandung.";
    "T-13", SEMUA, "KHI 181; aturan engine Bab 6", "Satu saudara seibu menerima 1/6. Dua atau lebih berbagi rata 1/3.";
    "SI-01", SEMUA, "KHI 176; aturan engine Bab 7 no. 1", "Anak laki-laki dan anak perempuan menerima sisa, laki-laki dua kali perempuan.";
    "SI-02", MAZHAB, "Aturan engine Bab 7 no. 2", "Cucu laki-laki dan cucu perempuan menerima sisa, laki-laki dua kali perempuan.";
    "SI-03", SEMUA, "KHI 177; aturan engine Bab 7 no. 3", "Ayah menerima sisa bila tidak ada keturunan laki-laki.";
    "SI-04", MAZHAB, "Aturan engine Bab 7 no. 4", "Kakek menerima sisa bila tidak ada ayah, keturunan laki-laki, atau saudara yang berhak.";
    "SI-05", BERBAGI_KAKEK, "Aturan engine Bab 7.1", "Kakek berbagi dengan saudara dan menerima pilihan yang paling besar baginya.";
    "SI-06", SEMUA, "KHI 182; aturan engine Bab 7 no. 6", "Saudara dan saudari kandung menerima sisa, laki-laki dua kali perempuan.";
    "SI-07", MAZHAB, "Aturan engine Bab 7 no. 7", "Saudari kandung menerima sisa bila ada anak atau cucu perempuan.";
    "SI-08", SEMUA, "KHI 182; aturan engine Bab 7 no. 8", "Saudara dan saudari seayah menerima sisa, laki-laki dua kali perempuan.";
    "SI-09", MAZHAB, "Aturan engine Bab 7 no. 9", "Saudari seayah menerima sisa bila ada anak atau cucu perempuan.";
    "SI-10", MAZHAB, "Aturan engine Bab 7 no. 10", "Kerabat laki-laki terdekat dari pihak ayah menerima sisa.";
    "MS-01", SYAFII_MALIKI, "Aturan engine Bab 7.2", "Saudara kandung ikut berbagi rata dalam 1/3 milik saudara seibu.";
    "MS-02", HANAFI_HANBALI, "Aturan engine Bab 7.2", "Saudara kandung tidak ikut berbagi dalam 1/3 milik saudara seibu.";
    "MS-03", KHI, "PRD Bab 5.4", "KHI: saudara kandung bersama saudara seibu saat harta habis menunggu pakar.";
    "AU-01", SEMUA, "KHI 192; aturan engine Bab 7.3", "Jumlah bagian melebihi harta, jadi semua bagian dikecilkan sebanding.";
    "RD-01", KHI, "KHI 193; aturan engine Bab 7.3", "Di KHI, kelebihan harta dikembalikan sebanding kepada semua, termasuk suami atau istri.";
    "RD-02", MAZHAB, "Aturan engine Bab 7.3", "Di empat mazhab, kelebihan harta dikembalikan sebanding kepada ahli waris selain suami atau istri.";
    "RD-03", MAZHAB, "Aturan engine Bab 7.3", "Hanya ada suami atau istri. Penerima sisa harta menunggu pakar.";
    "X-01", KHI, "KHI 185; aturan engine Bab 8", "KHI: bagian cucu dan ahli waris pengganti menunggu pakar.";
    "X-02", KHI, "KHI 174; aturan engine Bab 8", "KHI tidak merinci bagian kakek.";
    "X-03", KHI, "KHI 174; aturan engine Bab 8", "KHI tidak merinci bagian nenek.";
    "X-04", KHI, "KHI 174; aturan engine Bab 8", "KHI: bagian keponakan, paman, dan sepupu menunggu pakar.";
    "X-05", BERBAGI_KAKEK, "Aturan engine Bab 8", "Kakek bersama saudara kandung dan saudara seayah sekaligus menunggu pakar.";
    "X-06", BERBAGI_KAKEK, "Aturan engine Bab 8", "Kakek menghabiskan sisa harta, sehingga bagian saudara menunggu pakar.";
    "X-07", KHI, "Aturan engine Bab 8", "KHI: hanya ada suami atau istri, penerima sisa menunggu pakar.";
    "X-08", KHI, "PRD Lampiran A (U-14)", "KHI: saudara kandung bersama saudara seayah menunggu pakar.";
    "L-01", SEMUA, "Aturan engine Bab 1", "Kerabat ini belum punya aturan hitung, dan tidak ada ahli waris yang pasti menghalanginya.";
    "L-02", SEMUA, "KHI 191; PRD Bab 1.2", "Tidak ada ahli waris yang bisa dihitung.";
    "BL-01", SEMUA, "Aturan engine Bab 9", "Rupiah dibulatkan ke bawah per orang. Sisa pembulatan dimusyawarahkan.";
}

pub fn cari(id: &str) -> Option<&'static Aturan> {
    ATURAN.iter().find(|a| a.id == id)
}

pub fn status(id: &str, profil: Profil) -> StatusReview {
    match cari(id) {
        Some(a) if a.disetujui.contains(&profil) => StatusReview::Disetujui,
        _ => StatusReview::Draf,
    }
}
