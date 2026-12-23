//! Helvetica metrics and WinAnsi encoding. The fonts are built into every PDF reader.

/// Widths of ASCII 32 to 126, in thousandths of the font size (Adobe AFM).
const BIASA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
];
const TEBAL: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
];

/// Characters outside Latin-1 that WinAnsi still has.
const TAMBAHAN: [(char, u8); 9] = [
    ('€', 0x80),
    ('…', 0x85),
    ('‘', 0x91),
    ('’', 0x92),
    ('“', 0x93),
    ('”', 0x94),
    ('•', 0x95),
    ('–', 0x96),
    ('—', 0x97),
];

pub fn bita(c: char) -> Option<u8> {
    match c {
        ' '..='~' | '\u{a0}'..='\u{ff}' => u8::try_from(u32::from(c)).ok(),
        _ => TAMBAHAN.iter().find(|(x, _)| *x == c).map(|(_, b)| *b),
    }
}

pub fn sandikan(teks: &str) -> Vec<u8> {
    teks.chars().filter_map(bita).collect()
}

fn lebar_huruf(c: char, tebal: bool) -> f32 {
    let tabel = if tebal { &TEBAL } else { &BIASA };
    // Accented capitals and small letters share the width of a wide plain letter here; the
    // small overestimate only makes a line break a little earlier.
    let w = (u32::from(c).checked_sub(32))
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| tabel.get(i).copied())
        .unwrap_or(if c.is_uppercase() || matches!(c, '…' | '—') {
            1000
        } else {
            611
        });
    f32::from(w) / 1000.0
}

pub fn lebar(teks: &str, ukuran: f32, tebal: bool) -> f32 {
    teks.chars().map(|c| lebar_huruf(c, tebal)).sum::<f32>() * ukuran
}

/// Greedy line breaking. A word longer than the line is cut, never pushed past the edge.
pub fn bungkus(teks: &str, ukuran: f32, tebal: bool, maks: f32) -> Vec<String> {
    let mut baris = Vec::new();
    let mut kini = String::new();
    for kata in teks.split_whitespace() {
        let calon = if kini.is_empty() {
            kata.to_string()
        } else {
            format!("{kini} {kata}")
        };
        if lebar(&calon, ukuran, tebal) <= maks {
            kini = calon;
            continue;
        }
        if !kini.is_empty() {
            baris.push(core::mem::take(&mut kini));
        }
        for c in kata.chars() {
            kini.push(c);
            if lebar(&kini, ukuran, tebal) > maks && kini.chars().count() > 1 {
                kini.pop();
                baris.push(core::mem::take(&mut kini));
                kini.push(c);
            }
        }
    }
    if !kini.is_empty() || baris.is_empty() {
        baris.push(kini);
    }
    baris
}
