//! Reads the size of a JPEG, so it can be embedded without decoding it.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ukuran {
    pub lebar: u16,
    pub tinggi: u16,
    pub kanal: u8,
}

pub fn ukuran_jpeg(isi: &[u8]) -> Option<Ukuran> {
    if isi.get(..2)? != [0xFF, 0xD8] || isi.get(isi.len().checked_sub(2)?..)? != [0xFF, 0xD9] {
        return None;
    }
    let mut i = 2usize;
    loop {
        if *isi.get(i)? != 0xFF {
            return None;
        }
        let tanda = *isi.get(i + 1)?;
        let panjang = usize::from(u16::from_be_bytes([*isi.get(i + 2)?, *isi.get(i + 3)?]));
        match tanda {
            // Baseline and progressive frames, the two kinds every PDF reader supports.
            0xC0 | 0xC2 => {
                let u = Ukuran {
                    tinggi: u16::from_be_bytes([*isi.get(i + 5)?, *isi.get(i + 6)?]),
                    lebar: u16::from_be_bytes([*isi.get(i + 7)?, *isi.get(i + 8)?]),
                    kanal: *isi.get(i + 9)?,
                };
                let sah = *isi.get(i + 4)? == 8
                    && u.lebar > 0
                    && u.tinggi > 0
                    && matches!(u.kanal, 1 | 3);
                return sah.then_some(u);
            }
            0xDA | 0xD9 => return None,
            _ => i = i.checked_add(2)?.checked_add(panjang.max(2))?,
        }
    }
}
