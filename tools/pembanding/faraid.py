"""Second implementation of docs/aturan.md, written from the rules file with fractions.Fraction.

It shares no code with the Rust engine and is organised differently on purpose: it builds a set
of surviving heirs with declarative blocking rules, then resolves shares per class.
"""
from fractions import Fraction as P

PROFIL = ["khi", "syafii", "hanafi", "maliki", "hanbali"]
JAUH = ["NB", "NA", "PB", "PA", "QB", "QA"]
MAKS = 9_007_199_254_740_991


class Tolak(Exception):
    pass


class Salah(Exception):
    pass


def harta_bersih(h, profil):
    """Bab 2. Returns ('kurang', a, b) or ('siap', net, provisional)."""
    pribadi = sum(a["nilai"] for a in h["pribadi"])
    bersama = sum(h["bersama"])
    milik = sum(b // 2 for b in h["bersama"])
    minta = [0 if w["ke_ahli_waris"] and not h["semua_setuju"] else w["jumlah"] for w in h["wasiat"]]
    peninggalan = pribadi + milik + h["piutang_tertagih"]
    hutang = sum(x["jumlah"] for x in h["hutang"])
    kewajiban = h["biaya_sakit"] + h["biaya_jenazah"] + hutang
    if max(pribadi, bersama, peninggalan, hutang, kewajiban) > MAKS:
        raise Salah
    if kewajiban > peninggalan:
        return ("kurang", peninggalan, kewajiban - peninggalan)
    setelah = peninggalan - kewajiban
    if sum(minta) > MAKS:
        raise Salah
    batas = setelah // 3
    wasiat = min(sum(minta), setelah if h["semua_setuju"] else batas)
    sisa = setelah - wasiat
    sementara = False
    if profil == "khi" and h["wasiat_wajibah"]:
        sementara = wasiat > 0
        sisa -= min(h["wasiat_wajibah"], batas, sisa)
    return ("siap", sisa, sementara)


def saring(kasus, profil):
    """Bab 3. Returns the people who can still inherit."""
    n = {k: v for k, v in kasus["ahli"].items() if v}
    tolak = False
    for d in kasus["dikeluarkan"]:
        s = d["sebab"]
        keluar = True
        if s["jenis"] == "perbuatan":
            jenis = s["perbuatan"]
            if profil == "khi":
                keluar = s["putusan_tetap"]
                if keluar and jenis == "pembunuhan_tidak_sengaja":
                    tolak, keluar = True, False
            elif jenis != "pembunuhan_sengaja":
                tolak, keluar = True, False
        if keluar:
            n[d["kode"]] -= d["jumlah"]
    return {k: v for k, v in n.items() if v}, tolak


def kerabat_tanpa_kode(x, n, khi):
    """Bab 1: other relatives are refused unless somebody certainly blocks them."""
    asabah = bool(n.keys() & {"S", "SS", "F", "GF", "FB", "CB"}) or bool(
        n.keys() & {"FS", "CS"} and n.keys() & {"D", "SD"}
    )
    ada_sisa = asabah or bool(n.keys() & set(JAUH))
    aman = {
        "cucu_dari_anak_perempuan": ada_sisa,
        "kerabat_jauh": ada_sisa,
        "cicit": bool(n.keys() & {"S", "SS"}),
        "buyut": {"F", "M"} <= n.keys(),
        "laki_laki_pihak_ayah": asabah,
    }
    return any(x[k] and (khi or not aman[k]) for k in aman)


def hajb(n, profil):
    """Bab 5. Yields the survivors after rules 1-7, then after 8-12."""
    khi, hanafi, hanbali = profil == "khi", profil == "hanafi", profil == "hanbali"
    ada = n.keys()
    mati = set()
    awal = [
        ("F" in ada, {"GF"} if hanbali else {"GF", "GMp"}),
        ("M" in ada, {"GMm", "GMp"}),
        ("S" in ada, {"SS", "SD"}),
        (ada & {"S", "D", "SS", "SD", "F", "GF"}, {"U"}),
        (ada & {"S", "SS", "F"}, {"FB", "FS", "CB", "CS"}),
        (hanafi and "GF" in ada, {"FB", "FS", "CB", "CS"}),
        (khi and ada & {"S", "D"}, {"FB", "FS", "CB", "CS"}),
    ]
    for syarat, korban in awal:
        if syarat:
            mati |= korban & ada
    sisa = ada - mati
    kandung, seayah = sisa & {"FB", "FS"}, sisa & {"CB", "CS"}
    if kandung and seayah and ("GF" in sisa or khi):
        raise Tolak  # X-05, and the KHI case PRD appendix A leaves to the reviewer
    putri = ada & {"D", "SD"}
    if "FB" in sisa or ("FS" in sisa and putri):
        sisa -= {"CB", "CS"}
    if "FS" in sisa and n["FS"] >= 2 and "CB" not in sisa:
        sisa -= {"CS"}
    if "D" in sisa and n["D"] >= 2 and "SS" not in sisa:
        sisa -= {"SD"}
    if ada & {"S", "SS", "F", "GF", "FB", "CB"} or (putri and ada & {"FS", "CS"}):
        sisa -= set(JAUH)
    dekat = [k for k in JAUH if k in sisa]
    sisa -= set(dekat[1:])
    return sisa


def bagian(n, profil):
    """Bab 4 to 8. Returns ({code: group share}, undecided rest, blocked)."""
    if not n:
        raise Tolak
    khi = profil == "khi"
    if khi and (
        n.keys() & {"SS", "SD"}
        or ("GF" in n and "F" not in n)
        or (n.keys() & {"GMm", "GMp"} and "M" not in n)
        or n.keys() & set(JAUH)
    ):
        raise Tolak
    banyak_saudara = sum(n.get(k, 0) for k in ("FB", "FS", "CB", "CS", "U")) >= 2
    a = hajb(n, profil)
    halang = sorted(n.keys() - a)
    turun = bool(n.keys() & {"S", "D", "SS", "SD"})
    putri = bool(n.keys() & {"D", "SD"})
    kakek_saudara = "GF" in a and bool(a & {"FB", "FS", "CB", "CS"})

    def satu_atau_lebih(k):
        return P(1, 2) if n[k] == 1 else P(2, 3)

    t = {}
    if "H" in a:
        t["H"] = P(1, 4) if turun else P(1, 2)
    if "W" in a:
        t["W"] = P(1, 8) if turun else P(1, 4)
    pasangan = sum(t.values(), P(0))
    if "M" in a:
        if turun or banyak_saudara:
            t["M"] = P(1, 6)
        elif "F" in a and pasangan:
            t["M"] = (1 - pasangan) / 3
        else:
            t["M"] = P(1, 3)
    nenek = a & {"GMm", "GMp"}
    for k in nenek:
        t[k] = P(1, 6) / len(nenek)
    if turun and "F" in a:
        t["F"] = P(1, 6)
    if turun and "GF" in a and not kakek_saudara:
        t["GF"] = P(1, 6)
    if "D" in a and "S" not in a:
        t["D"] = satu_atau_lebih("D")
    if "SD" in a and "SS" not in a:
        t["SD"] = P(1, 6) if "D" in n else satu_atau_lebih("SD")
    if not putri and "GF" not in a:
        if "FS" in a and "FB" not in a:
            t["FS"] = satu_atau_lebih("FS")
        if "CS" in a and "CB" not in a:
            t["CS"] = P(1, 6) if "FS" in a else satu_atau_lebih("CS")
    if "U" in a:
        t["U"] = P(1, 6) if n["U"] == 1 else P(1, 3)

    total = sum(t.values(), P(0))
    r = 1 - total

    def pasang(lk, pr, nilai):
        bobot = {k: b * n[k] for k, b in ((lk, 2), (pr, 1)) if k in a}
        for k, b in bobot.items():
            t[k] = t.get(k, 0) + nilai * b / sum(bobot.values())

    if kakek_saudara:
        lk, pr = ("FB", "FS") if a & {"FB", "FS"} else ("CB", "CS")
        orang = 2 + 2 * (n[lk] if lk in a else 0) + (n[pr] if pr in a else 0)
        pilihan = [2 * r / orang] + ([r / 3, P(1, 6)] if total else [P(1, 3)])
        gf = max(pilihan)
        if gf >= r:
            raise Tolak  # X-06
        t["GF"] = gf
        pasang(lk, pr, r - gf)
        return t, P(0), halang

    if {"H", "FB"} <= a and a & {"M", "GMm", "GMp"} and n.get("U", 0) >= 2 and "U" in a \
            and not turun and "F" not in n and "GF" not in n and r == 0:
        if khi:
            raise Tolak
        if profil in ("syafii", "maliki"):
            kepala = {k: n[k] for k in ("U", "FB", "FS") if k in a}
            for k, v in kepala.items():
                t[k] = P(v, 3 * sum(kepala.values()))
            return t, P(0), halang

    lebih = max(r, P(0))
    calon = [
        ("S" in a, ("S", "D")),
        ("SS" in a, ("SS", "SD")),
        ("F" in a, ("F", None)),
        ("GF" in a, ("GF", None)),
        ("FB" in a, ("FB", "FS")),
        ("FS" in a and putri, ("FS", None)),
        ("CB" in a, ("CB", "CS")),
        ("CS" in a and putri, ("CS", None)),
    ] + [(k in a, (k, None)) for k in JAUH]
    penerima = next((x for ya, x in calon if ya), None)
    if penerima:
        pasang(*penerima, lebih)
    if total > 1:
        return {k: v / total for k, v in t.items()}, P(0), halang
    if penerima or r == 0:
        return t, P(0), halang
    lain = {k: v for k, v in t.items() if k not in ("H", "W")}
    if not lain:
        if khi:
            raise Tolak  # X-07
        return t, r, halang
    if khi:
        return {k: v / total for k, v in t.items()}, P(0), halang
    isi = sum(lain.values())
    return {k: (v * (1 - pasangan) / isi if k in lain else v) for k, v in t.items()}, P(0), halang


def hitung(kasus, profil):
    h = kasus["harta"]
    if any(x > MAKS for x in [h["titipan"], h["piutang_tertagih"], h["piutang_ragu"], h["biaya_sakit"],
                              h["biaya_jenazah"], h["wasiat_wajibah"], h["hibah_anak"], *h["bersama"],
                              *(a["nilai"] for a in h["pribadi"]), *(a["jumlah"] for a in h["hutang"]),
                              *(a["jumlah"] for a in h["wasiat"])]):
        return {"s": "InputSalah"}
    bersih, sementara = None, False
    kurang = None
    if not h["tanpa_nilai"]:
        try:
            r = harta_bersih(h, profil)
        except Salah:
            return {"s": "InputSalah"}
        if r[0] == "kurang":
            kurang = list(r[1:])
        else:
            bersih, sementara = r[1], r[2]
    n, tolak = saring(kasus, profil)
    if tolak or kerabat_tanpa_kode(kasus["kerabat_lain"], n, profil == "khi"):
        return {"s": "TidakDidukung"}
    if kurang:
        return {"s": "HartaTidakCukup", "kurang": kurang}
    try:
        t, sisa, halang = bagian(n, profil)
    except Tolak:
        return {"s": "TidakDidukung"}
    orang = {k: (int(v / n[k] * bersih) if bersih is not None else None) for k, v in t.items()}
    hasil = {
        "s": "Sementara" if sisa or sementara else "Final",
        "b": {k: (str(v), orang[k]) for k, v in t.items()},
        "sisa": str(sisa),
        "bersih": bersih,
        "bulat": None,
        "t": halang,
    }
    if bersih is not None:
        hasil["bulat"] = bersih - sum(orang[k] * n[k] for k in t) - int(sisa * bersih)
    return hasil
