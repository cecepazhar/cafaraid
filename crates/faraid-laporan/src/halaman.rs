//! A small top-to-bottom page writer: paragraphs, tables, page breaks, running header and footer.

use crate::gambar::Ukuran;
use crate::huruf::{bungkus, lebar, sandikan};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};

const LEBAR: f32 = 595.0;
const TINGGI: f32 = 842.0;
const TEPI: f32 = 50.0;
const BAWAH: f32 = 70.0;
pub const LEBAR_ISI: f32 = LEBAR - 2.0 * TEPI;

type Warna = [f32; 3];
const HITAM: Warna = [0.1, 0.1, 0.1];
const ABU: Warna = [0.38, 0.38, 0.38];
const GARIS: Warna = [0.8, 0.8, 0.8];
const HIJAU: Warna = [0.02, 0.37, 0.27];
const MERAH: Warna = [0.6, 0.07, 0.07];

pub struct Logo<'a> {
    pub isi: &'a [u8],
    pub ukuran: Ukuran,
}

pub struct Kolom {
    pub judul: &'static str,
    /// Share of the content width; the shares of one table add up to 1.
    pub bagian: f32,
    pub kanan: bool,
}

pub struct Dokumen {
    halaman: Vec<Content>,
    y: f32,
    spanduk: Option<String>,
}

impl Dokumen {
    pub fn baru(spanduk: Option<String>) -> Self {
        let mut d = Self {
            halaman: Vec::new(),
            y: 0.0,
            spanduk,
        };
        d.halaman_baru();
        d
    }

    fn c(&mut self) -> &mut Content {
        if self.halaman.is_empty() {
            self.halaman.push(Content::new());
        }
        let akhir = self.halaman.len().saturating_sub(1);
        &mut self.halaman[akhir]
    }

    pub fn halaman_baru(&mut self) {
        self.halaman.push(Content::new());
        self.y = TINGGI - TEPI;
        if let Some(s) = self.spanduk.clone() {
            self.kotak(TEPI, self.y - 14.0, LEBAR_ISI, 22.0, MERAH);
            self.tulis(&s, TEPI + 8.0, self.y - 7.0, 9.5, true, [1.0, 1.0, 1.0]);
            self.y -= 34.0;
        }
    }

    /// Starts a new page when less than `tinggi` is left.
    pub fn butuh(&mut self, tinggi: f32) {
        if self.y - tinggi < BAWAH {
            self.halaman_baru();
        }
    }

    pub fn jarak(&mut self, n: f32) {
        self.y -= n;
    }

    fn tulis(&mut self, teks: &str, x: f32, y: f32, ukuran: f32, tebal: bool, w: Warna) {
        let huruf: &[u8] = if tebal { b"F2" } else { b"F1" };
        let c = self.c();
        c.set_fill_rgb(w[0], w[1], w[2]);
        c.begin_text();
        c.set_font(Name(huruf), ukuran);
        c.next_line(x, y);
        c.show(Str(&sandikan(teks)));
        c.end_text();
    }

    fn kotak(&mut self, x: f32, y: f32, l: f32, t: f32, w: Warna) {
        let c = self.c();
        c.set_fill_rgb(w[0], w[1], w[2]);
        c.rect(x, y, l, t);
        c.fill_nonzero();
    }

    fn alinea(&mut self, teks: &str, ukuran: f32, tebal: bool, masuk: f32, w: Warna) {
        for b in bungkus(teks, ukuran, tebal, LEBAR_ISI - masuk) {
            let t = ukuran * 1.4;
            self.butuh(t);
            self.y -= t;
            let y = self.y;
            self.tulis(&b, TEPI + masuk, y, ukuran, tebal, w);
        }
    }

    pub fn judul(&mut self, teks: &str) {
        self.alinea(teks, 18.0, true, 0.0, HIJAU);
        self.jarak(9.0);
    }

    pub fn bab(&mut self, teks: &str) {
        self.jarak(14.0);
        self.butuh(60.0);
        self.alinea(teks, 12.5, true, 0.0, HIJAU);
        self.jarak(3.0);
    }

    pub fn teks(&mut self, teks: &str) {
        self.alinea(teks, 9.5, false, 0.0, HITAM);
    }

    pub fn tebal(&mut self, teks: &str) {
        self.butuh(30.0);
        self.alinea(teks, 9.5, true, 0.0, HITAM);
    }

    pub fn samar(&mut self, teks: &str) {
        self.alinea(teks, 8.5, false, 0.0, ABU);
    }

    /// Label on the left, value on the right side of it.
    pub fn pasangan(&mut self, kiri: &str, kanan: &str) {
        self.baris(
            &[(kiri, 0.42, false, false), (kanan, 0.58, false, false)],
            false,
        );
    }

    pub fn tabel(&mut self, kolom: &[Kolom], isi: &[Vec<String>], tebal_akhir: bool) {
        let kepala: Vec<_> = kolom
            .iter()
            .map(|k| (k.judul, k.bagian, k.kanan, true))
            .collect();
        self.butuh(45.0);
        self.baris(&kepala, true);
        for (i, sel) in isi.iter().enumerate() {
            let tebal = tebal_akhir && i + 1 == isi.len();
            let baris: Vec<_> = kolom
                .iter()
                .zip(sel)
                .map(|(k, s)| (s.as_str(), k.bagian, k.kanan, tebal))
                .collect();
            let halaman = self.halaman.len();
            let tinggi = Self::tinggi_baris(&baris);
            self.butuh(tinggi);
            // The header is repeated, so a row on a later page still says what it means.
            if self.halaman.len() != halaman {
                self.baris(&kepala, true);
            }
            self.baris(&baris, true);
        }
    }

    fn tinggi_baris(sel: &[(&str, f32, bool, bool)]) -> f32 {
        let n = sel
            .iter()
            .map(|(s, b, _, t)| bungkus(s, 9.0, *t, LEBAR_ISI * b - 8.0).len())
            .max()
            .unwrap_or(1);
        n as f32 * 12.5 + 5.0
    }

    /// Cells are (text, share of width, right aligned, bold).
    fn baris(&mut self, sel: &[(&str, f32, bool, bool)], garis: bool) {
        let tinggi = Self::tinggi_baris(sel);
        self.butuh(tinggi);
        let atas = self.y;
        let mut x = TEPI;
        for (s, bagian, kanan, tebal) in sel {
            let l = LEBAR_ISI * bagian;
            for (i, b) in bungkus(s, 9.0, *tebal, l - 8.0).iter().enumerate() {
                let geser = if *kanan {
                    l - 4.0 - lebar(b, 9.0, *tebal)
                } else {
                    if garis { 4.0 } else { 0.0 }
                };
                self.tulis(
                    b,
                    x + geser,
                    atas - 11.0 - i as f32 * 12.5,
                    9.0,
                    *tebal,
                    HITAM,
                );
            }
            x += l;
        }
        self.y = atas - tinggi;
        if garis {
            let y = self.y;
            self.kotak(TEPI, y, LEBAR_ISI, 0.6, GARIS);
        }
    }

    /// A blank line to sign on, with the person's label under it.
    pub fn tanda_tangan(&mut self, orang: &[String]) {
        for dua in orang.chunks(2) {
            self.butuh(62.0);
            self.y -= 40.0;
            let y = self.y;
            for (i, nama) in dua.iter().enumerate() {
                let x = TEPI + i as f32 * (LEBAR_ISI / 2.0 + 10.0);
                let l = LEBAR_ISI / 2.0 - 10.0;
                self.kotak(x, y, l, 0.7, HITAM);
                for (j, b) in bungkus(nama, 8.5, false, l).iter().take(2).enumerate() {
                    self.tulis(b, x, y - 11.0 - j as f32 * 11.0, 8.5, false, ABU);
                }
            }
            self.y -= 22.0;
        }
    }

    pub fn kop(&mut self, nama: &str, logo: Option<&Logo>) {
        let mut x = TEPI;
        if let Some(l) = logo {
            let (w, h) = (f32::from(l.ukuran.lebar), f32::from(l.ukuran.tinggi));
            let skala = (120.0 / w).min(48.0 / h);
            let y = self.y - 48.0;
            let c = self.c();
            c.save_state();
            c.transform([w * skala, 0.0, 0.0, h * skala, TEPI, y]);
            c.x_object(Name(b"Logo"));
            c.restore_state();
            x += w * skala + 14.0;
        }
        let maks = LEBAR - TEPI - x;
        let baris = bungkus(nama, 13.0, true, maks);
        let n = baris.len().min(3) as f32;
        for (i, b) in baris.iter().take(3).enumerate() {
            let y = self.y - 28.5 + (n - 1.0) * 8.0 - i as f32 * 16.0;
            self.tulis(b, x, y, 13.0, true, HITAM);
        }
        self.y -= 56.0;
        let y = self.y;
        self.kotak(TEPI, y, LEBAR_ISI, 1.0, HIJAU);
        self.y -= 12.0;
    }

    pub fn selesai(mut self, judul: &str, kaki: &str, logo: Option<&Logo>) -> Vec<u8> {
        let jumlah = self.halaman.len();
        let semua = core::mem::take(&mut self.halaman);
        let mut isi = Vec::with_capacity(jumlah);
        for (i, h) in semua.into_iter().enumerate() {
            self.halaman = vec![h];
            self.kotak(TEPI, 48.0, LEBAR_ISI, 0.6, GARIS);
            self.tulis(kaki, TEPI, 35.0, 8.0, false, ABU);
            let no = format!("Halaman {} dari {jumlah}", i + 1);
            let x = LEBAR - TEPI - lebar(&no, 8.0, false);
            self.tulis(&no, x, 35.0, 8.0, false, ABU);
            isi.extend(self.halaman.pop());
        }

        let mut nomor = 0;
        let mut baru = || {
            nomor += 1;
            Ref::new(nomor)
        };
        let (katalog, pohon, info, f1, f2, id_logo) =
            (baru(), baru(), baru(), baru(), baru(), baru());
        let id_halaman: Vec<_> = isi.iter().map(|_| (baru(), baru())).collect();
        let mut pdf = Pdf::new();
        pdf.catalog(katalog).pages(pohon).lang(TextStr("id"));
        pdf.document_info(info)
            .title(TextStr(judul))
            .creator(TextStr("CAFaraid"));
        pdf.pages(pohon)
            .kids(id_halaman.iter().map(|(h, _)| *h))
            .count(i32::try_from(jumlah).unwrap_or(i32::MAX));
        for (id, nama) in [(f1, &b"Helvetica"[..]), (f2, &b"Helvetica-Bold"[..])] {
            pdf.type1_font(id)
                .base_font(Name(nama))
                .encoding_predefined(Name(b"WinAnsiEncoding"));
        }
        if let Some(l) = logo {
            let mut g = pdf.image_xobject(id_logo, l.isi);
            g.filter(Filter::DctDecode);
            g.width(i32::from(l.ukuran.lebar));
            g.height(i32::from(l.ukuran.tinggi));
            g.bits_per_component(8);
            if l.ukuran.kanal == 1 {
                g.color_space().device_gray();
            } else {
                g.color_space().device_rgb();
            }
            g.finish();
        }
        for ((id, id_isi), c) in id_halaman.into_iter().zip(isi) {
            let mut h = pdf.page(id);
            h.parent(pohon)
                .media_box(Rect::new(0.0, 0.0, LEBAR, TINGGI))
                .contents(id_isi);
            let mut r = h.resources();
            r.fonts().pair(Name(b"F1"), f1).pair(Name(b"F2"), f2);
            if logo.is_some() {
                r.x_objects().pair(Name(b"Logo"), id_logo);
            }
            r.finish();
            h.finish();
            pdf.stream(id_isi, &c.finish());
        }
        pdf.finish()
    }
}
