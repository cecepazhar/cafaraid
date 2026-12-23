"""Render PDF pages to PNG for visual inspection: render-pdf.py <out dir> <file.pdf>..."""
import pathlib
import sys

import pymupdf

keluar = pathlib.Path(sys.argv[1])
keluar.mkdir(parents=True, exist_ok=True)
for berkas in sys.argv[2:]:
    dok = pymupdf.open(berkas)
    for i, hal in enumerate(dok, 1):
        hal.get_pixmap(dpi=90).save(keluar / f"{pathlib.Path(berkas).stem}-{i}.png")
    print(f"{berkas}: {len(dok)} halaman, judul {dok.metadata['title']!r}")
