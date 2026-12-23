//! Input (`Kasus`) and output (`Hasil`) of the engine.

use crate::pecahan::Pecahan;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profil {
    Khi,
    Syafii,
    Hanafi,
    Maliki,
    Hanbali,
}

impl Profil {
    pub const SEMUA: [Self; 5] = [
        Self::Khi,
        Self::Syafii,
        Self::Hanafi,
        Self::Maliki,
        Self::Hanbali,
    ];
    pub const MAZHAB: [Self; 4] = [Self::Syafii, Self::Hanafi, Self::Maliki, Self::Hanbali];

    pub fn nama(self) -> &'static str {
        match self {
            Self::Khi => "KHI",
            Self::Syafii => "Syafi'i",
            Self::Hanafi => "Hanafi",
            Self::Maliki => "Maliki",
            Self::Hanbali => "Hanbali",
        }
    }
}

macro_rules! kode {
    ($($k:ident => $nama:literal, $maks:literal;)*) => {
        /// Heir codes, section 1 of the rules file.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[allow(non_camel_case_types)]
        pub enum Kode { $($k),* }

        impl Kode {
            pub const SEMUA: &'static [Self] = &[$(Self::$k),*];

            pub fn nama(self) -> &'static str {
                match self { $(Self::$k => $nama),* }
            }

            /// Largest number of people this code can hold.
            pub fn maksimum(self) -> u32 {
                match self { $(Self::$k => $maks),* }
            }

            pub fn sebagai_teks(self) -> &'static str {
                match self { $(Self::$k => stringify!($k)),* }
            }
        }
    };
}

kode! {
    H => "Suami", 1;
    W => "Istri", 4;
    S => "Anak laki-laki", 100;
    D => "Anak perempuan", 100;
    SS => "Cucu laki-laki dari anak laki-laki", 100;
    SD => "Cucu perempuan dari anak laki-laki", 100;
    F => "Ayah", 1;
    M => "Ibu", 1;
    GF => "Kakek dari ayah", 1;
    GMm => "Nenek dari ibu", 1;
    GMp => "Nenek dari ayah", 1;
    FB => "Saudara laki-laki kandung", 100;
    FS => "Saudara perempuan kandung", 100;
    CB => "Saudara laki-laki seayah", 100;
    CS => "Saudara perempuan seayah", 100;
    U => "Saudara seibu", 100;
    NB => "Anak laki-laki dari saudara kandung", 100;
    NA => "Anak laki-laki dari saudara seayah", 100;
    PB => "Paman kandung dari pihak ayah", 100;
    PA => "Paman seayah dari pihak ayah", 100;
    QB => "Anak laki-laki dari paman kandung", 100;
    QA => "Anak laki-laki dari paman seayah", 100;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Jenis {
    LakiLaki,
    Perempuan,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pewaris {
    pub nama: String,
    pub jenis: Option<Jenis>,
    pub muslim: Option<bool>,
    /// ISO date. Kept for the report, never used in a calculation.
    pub tanggal_wafat: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JenisPerbuatan {
    PembunuhanSengaja,
    PembunuhanTidakSengaja,
    /// Attempted killing, severe assault, or slander (KHI 173).
    Lain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "jenis", rename_all = "snake_case")]
pub enum Sebab {
    WafatLebihDulu,
    BukanMuslim,
    Bercerai,
    Perbuatan {
        perbuatan: JenisPerbuatan,
        putusan_tetap: bool,
    },
}

/// People counted in `Kasus::ahli` who drop out before anyone is blocked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dikeluarkan {
    pub kode: Kode,
    pub jumlah: u32,
    pub sebab: Sebab,
}

/// Relatives without a code in section 1 of the rules file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KerabatLain {
    pub cucu_dari_anak_perempuan: u32,
    pub cicit: bool,
    pub buyut: bool,
    /// Aunts and other distant relatives.
    pub kerabat_jauh: bool,
    /// Somebody among NB..QA exists, but the details were not asked.
    pub laki_laki_pihak_ayah: bool,
}

/// Circumstances that stop the whole case (section 3), and adoption, which does not.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Keadaan {
    pub janin: bool,
    pub orang_hilang: bool,
    pub wafat_bersamaan: bool,
    pub ahli_waris_wafat_kemudian: bool,
    pub khuntsa: bool,
    pub masa_iddah: bool,
    pub talak_saat_sakit: bool,
    pub anak_luar_kawin: bool,
    pub anak_angkat: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aset {
    pub jenis: String,
    pub nilai: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hutang {
    #[serde(default)]
    pub kepada: String,
    pub jumlah: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wasiat {
    #[serde(default)]
    pub penerima: String,
    pub jumlah: u64,
    #[serde(default)]
    pub ke_ahli_waris: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Harta {
    /// The user only wants fractions.
    pub tanpa_nilai: bool,
    pub pribadi: Vec<Aset>,
    /// One value per household (one per wife when there are several).
    pub bersama: Vec<u64>,
    /// Goods that belong to somebody else. Reported, never counted.
    pub titipan: u64,
    pub piutang_tertagih: u64,
    pub piutang_ragu: u64,
    pub biaya_sakit: u64,
    pub biaya_jenazah: u64,
    pub hutang: Vec<Hutang>,
    pub wasiat: Vec<Wasiat>,
    pub semua_setuju: bool,
    /// KHI only, amount chosen by the family.
    pub wasiat_wajibah: u64,
    /// Note only, never changes a number.
    pub hibah_anak: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Pertanyaan {
    A1,
    A2,
    A3,
    B1,
    B2,
    B3,
    B4,
    B5,
    B6,
    B7,
    B8,
    C1,
    C2,
    C3,
    C4,
    D1,
    D2,
    D3,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Kasus {
    pub versi_skema: u32,
    pub pewaris: Pewaris,
    /// Living relatives. A missing code means zero.
    pub ahli: BTreeMap<Kode, u32>,
    pub dikeluarkan: Vec<Dikeluarkan>,
    pub kerabat_lain: KerabatLain,
    pub keadaan: Keadaan,
    pub harta: Harta,
    pub profil: Profil,
    pub dijawab: BTreeSet<Pertanyaan>,
    pub belum_tahu: BTreeSet<Pertanyaan>,
}

pub const VERSI_SKEMA: u32 = 1;

impl Default for Kasus {
    fn default() -> Self {
        Self {
            versi_skema: VERSI_SKEMA,
            pewaris: Pewaris::default(),
            ahli: BTreeMap::new(),
            dikeluarkan: Vec::new(),
            kerabat_lain: KerabatLain::default(),
            keadaan: Keadaan::default(),
            harta: Harta::default(),
            profil: Profil::Khi,
            dijawab: BTreeSet::new(),
            belum_tahu: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alasan {
    pub id_aturan: String,
    pub pesan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kesalahan {
    pub kolom: String,
    pub pesan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "jenis", content = "nilai", rename_all = "snake_case")]
pub enum Nilai {
    Rupiah(u64),
    Pecahan(Pecahan),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tahap {
    Harta,
    AhliWaris,
    Bagian,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Langkah {
    pub urutan: u32,
    pub tahap: Tahap,
    pub id_aturan: String,
    pub judul: String,
    pub kalimat: String,
    pub sebelum: Option<Nilai>,
    pub sesudah: Option<Nilai>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Penerima {
    pub kode: Kode,
    pub nama: String,
    pub jumlah: u32,
    pub pecahan_kelompok: Pecahan,
    pub pecahan_per_orang: Pecahan,
    pub persen_kelompok: String,
    pub persen_per_orang: String,
    /// Group share out of 1000, for bar widths.
    pub permil_kelompok: u32,
    pub rupiah_per_orang: Option<u64>,
    pub rupiah_kelompok: Option<u64>,
    pub id_aturan: Vec<String>,
    pub alasan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terhalang {
    pub kode: Kode,
    pub nama: String,
    pub jumlah: u32,
    /// Empty when the person was screened out rather than blocked by an heir.
    pub penghalang: Vec<Kode>,
    pub id_aturan: String,
    pub alasan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catatan {
    pub id_aturan: String,
    pub pesan: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasiatDilaksanakan {
    pub penerima: String,
    pub diminta: u64,
    pub dilaksanakan: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RingkasanHarta {
    pub peninggalan: u64,
    pub selisih_harta_bersama: u64,
    pub setelah_kewajiban: u64,
    pub batas_wasiat: u64,
    pub wasiat_dilaksanakan: u64,
    pub rincian_wasiat: Vec<WasiatDilaksanakan>,
    pub sisa_pembulatan_wasiat: u64,
    pub wasiat_wajibah: u64,
    pub warisan_bersih: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pembagian {
    pub harta: Option<RingkasanHarta>,
    pub penerima: Vec<Penerima>,
    pub terhalang: Vec<Terhalang>,
    pub sisa_belum_ditentukan: Pecahan,
    /// `None` when the user gave no amounts.
    pub sisa_pembulatan: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum Isi {
    Final {
        pembagian: Pembagian,
    },
    Sementara {
        pembagian: Pembagian,
        menunggu: Vec<Alasan>,
    },
    TidakDidukung {
        alasan: Vec<Alasan>,
    },
    HartaTidakCukup {
        peninggalan: u64,
        kekurangan: u64,
    },
    InputSalah {
        kesalahan: Vec<Kesalahan>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusReview {
    Draf,
    Disetujui,
}

/// Output only: `serde(flatten)` deserialization would pull float types into this crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hasil {
    pub versi_engine: String,
    pub versi_aturan: String,
    pub profil: Profil,
    pub status_review: StatusReview,
    #[serde(flatten)]
    pub isi: Isi,
    pub langkah: Vec<Langkah>,
    pub catatan: Vec<Catatan>,
}

impl Hasil {
    pub fn pembagian(&self) -> Option<&Pembagian> {
        match &self.isi {
            Isi::Final { pembagian } | Isi::Sementara { pembagian, .. } => Some(pembagian),
            _ => None,
        }
    }

    pub fn nama_status(&self) -> &'static str {
        match self.isi {
            Isi::Final { .. } => "Final",
            Isi::Sementara { .. } => "Sementara",
            Isi::TidakDidukung { .. } => "TidakDidukung",
            Isi::HartaTidakCukup { .. } => "HartaTidakCukup",
            Isi::InputSalah { .. } => "InputSalah",
        }
    }
}
