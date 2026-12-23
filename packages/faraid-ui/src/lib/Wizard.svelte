<script lang="ts">
  import './gaya.css';
  import { onMount, tick } from 'svelte';
  import { Button } from '@cecepazhar/caui';
  import CeritaAi from './CeritaAi.svelte';
  import DaftarKasus from './DaftarKasus.svelte';
  import HasilTampil from './HasilTampil.svelte';
  import Layar from './Layar.svelte';
  import Periksa from './Periksa.svelte';
  import PohonKeluarga from './PohonKeluarga.svelte';
  import Proses from './Proses.svelte';
  import { isiContoh, kasusTersimpanBaru, kosongkan, namaKasus, tandai } from './jawaban';
  import type { ButirRencana, Hasil, IdTanya, KasusTersimpan, Pembagian, Perbandingan, Profil, RingkasanHarta, Tanya, TemuanCerita } from './jenis';
  import { judul } from './judul';
  import { pesanGalat, type Layanan, type MesinFaraid, type Penyimpanan } from './mesin';

  let { mesin, simpanan, layanan = {}, bukaId = null, peringatanSimpanan = '' }: {
    mesin: MesinFaraid;
    simpanan: Penyimpanan;
    layanan?: Layanan;
    /** Opens this case directly, for example after "Isi dari cerita". */
    bukaId?: string | null;
    /** Shown where cases are kept or finished, when the host storage can be lost easily. */
    peringatanSimpanan?: string;
  } = $props();

  type Tampilan = 'memuat' | 'sambutan' | 'lanjutkan' | 'daftar' | 'cerita' | 'wizard';
  let tampilan = $state<Tampilan>('memuat');
  let draf = $state(false);
  let daftar = $state<KasusTersimpan[]>([]);
  let aktif = $state<KasusTersimpan | null>(null);
  let rencana = $state<ButirRencana[]>([]);
  let tanya = $state<Tanya | null>(null);
  let ringkasan = $state<RingkasanHarta | null>(null);
  let hasil = $state<Hasil | null>(null);
  let banding = $state<Perbandingan | null>(null);
  let sebelumnya = $state<Pembagian | null>(null);
  let terakhir: { id: string; pembagian: Pembagian } | null = null;
  let galat = $state('');
  let kurang = $state('');
  let dariPeriksa = false;
  let periksaLayar = $state<() => string | null>(() => null);
  let akar: HTMLElement;

  const kursor = $derived(aktif?.kursor ?? 'A1');
  const fase = $derived(kursor === 'proses' ? 1 : kursor === 'hasil' ? 2 : 0);
  const lain = $derived((banding?.hasil ?? []).filter((h) => 'pembagian' in h && h.profil !== aktif?.kasus.profil).map((h) => h.profil));
  const selesaiNonMuslim = $derived(aktif?.kasus.pewaris.muslim === false);
  const KELOMPOK = [['almarhum', 'Almarhum'], ['keluarga', 'Keluarga'], ['harta', 'Harta'], ['kewajiban', 'Kewajiban']] as const;

  // Saves run one after another, so an older version can never overwrite a newer one.
  let antrean: Promise<void> = Promise.resolve();
  function simpan(): Promise<void> {
    if (!aktif) return antrean;
    aktif.diubah = new Date().toISOString();
    const salinan = $state.snapshot(aktif) as KasusTersimpan;
    antrean = antrean
      .then(() => simpanan.simpan(salinan))
      .catch((e) => {
        galat = `Isian belum tersimpan: ${pesanGalat(e)}`;
      });
    return antrean;
  }

  /** Like `simpan`, but a failure reaches the caller. */
  async function simpanPasti(): Promise<void> {
    if (!aktif) return;
    aktif.diubah = new Date().toISOString();
    const salinan = $state.snapshot(aktif) as KasusTersimpan;
    await antrean;
    await simpanan.simpan(salinan);
  }

  let urutan = 0;
  async function segarkan() {
    if (!aktif) return;
    const ini = ++urutan;
    const k = $state.snapshot(aktif.kasus);
    const q = aktif.kursor;
    try {
      const [r, t, h] = await Promise.all([
        mesin.rencana(k),
        /^[A-D]\d$/.test(q) ? mesin.pertanyaan(k, q as IdTanya) : null,
        q === 'D3' ? mesin.ringkasanHarta(k, k.profil) : null
      ]);
      if (ini !== urutan) return;
      rencana = r;
      tanya = t;
      ringkasan = h;
    } catch (e) {
      galat = pesanGalat(e);
    }
  }

  async function fokusJudul() {
    await tick();
    scrollTo({ top: 0 });
    akar?.querySelector<HTMLElement>('h1')?.focus({ preventScroll: true });
  }

  async function ke(tujuan: string) {
    if (!aktif) return;
    galat = '';
    kurang = '';
    aktif.kursor = tujuan;
    if (tujuan === 'proses' || tujuan === 'hasil') await hitung();
    await segarkan();
    void simpan();
    await fokusJudul();
  }

  async function hitung() {
    if (!aktif) return;
    const k = $state.snapshot(aktif.kasus);
    try {
      [hasil, banding] = await Promise.all([mesin.hitung(k, k.profil), mesin.bandingkan(k)]);
      const p = 'pembagian' in hasil ? hasil.pembagian : null;
      if (terakhir?.id !== aktif.id) sebelumnya = null;
      else if (p && JSON.stringify(p) !== JSON.stringify(terakhir.pembagian)) sebelumnya = terakhir.pembagian;
      if (p) terakhir = { id: aktif.id, pembagian: p };
    } catch (e) {
      hasil = null;
      galat = pesanGalat(e);
    }
  }

  function diubah() {
    if (!aktif) return;
    kurang = '';
    if (aktif.nama === namaTerakhir) aktif.nama = namaTerakhir = namaKasus(aktif.kasus);
    if (aktif.kursor === 'C1' && aktif.kasus.harta.pribadi.length) aktif.kasus.harta.tanpa_nilai = false;
    void simpan();
    void segarkan();
  }
  let namaTerakhir = '';

  async function lanjut(belumTahu = false) {
    if (!aktif) return;
    const q = aktif.kursor as IdTanya;
    if (belumTahu) kosongkan(aktif.kasus, q);
    else {
      const p = periksaLayar();
      if (p) {
        kurang = p;
        return;
      }
    }
    const baru = !aktif.kasus.dijawab.includes(q);
    if (q === 'B7') aktif.kasus.kerabat_lain.laki_laki_pihak_ayah = false;
    if (q === 'C1') aktif.kasus.harta.tanpa_nilai = belumTahu;
    tandai(aktif.kasus, q, belumTahu);
    const k = $state.snapshot(aktif.kasus);
    try {
      const berikut = await mesin.pertanyaanBerikutnya(k);
      if (baru || dariPeriksa || aktif.kasus.pewaris.muslim === false) {
        await ke(berikut?.id ?? 'periksa');
      } else {
        const r = await mesin.rencana(k);
        const i = r.findIndex((x) => x.id === q);
        await ke(r.slice(i + 1).find((x) => x.perlu)?.id ?? berikut?.id ?? 'periksa');
      }
    } catch (e) {
      galat = pesanGalat(e);
    }
  }

  async function kembali(): Promise<void> {
    if (!aktif) return;
    if (kursor === 'hasil' || kursor === 'proses') return ke('periksa');
    const perlu = rencana.filter((r) => r.perlu);
    const i = kursor === 'periksa' ? perlu.length : perlu.findIndex((r) => r.id === kursor);
    const tujuan = perlu[i - 1]?.id;
    return tujuan ? ke(tujuan) : keluar();
  }

  async function muatDaftar() {
    daftar = (await simpanan.daftar()).sort((a, b) => b.diubah.localeCompare(a.diubah));
  }

  async function keluar() {
    await antrean;
    aktif = null;
    await muatDaftar();
    tampilan = daftar.length ? 'daftar' : 'sambutan';
    await fokusJudul();
  }

  async function buka(k: KasusTersimpan) {
    aktif = k;
    namaTerakhir = namaKasus(k.kasus);
    dariPeriksa = false;
    tampilan = 'wizard';
    await ke(k.kursor === 'proses' && k.proses_dilihat ? 'hasil' : k.kursor || 'A1');
  }

  async function mulai(contoh = false) {
    try {
      const kasus = await mesin.kasusBaru();
      if (contoh) isiContoh(kasus);
      await buka(kasusTersimpanBaru(kasus, contoh ? 'periksa' : 'A1'));
    } catch (e) {
      galat = pesanGalat(e);
    }
  }

  function ceritakan() {
    galat = '';
    tampilan = 'cerita';
    void fokusJudul();
  }

  /** Only values the user confirmed arrive here. The wizard still asks every question, prefilled. */
  async function dariCerita(isian: TemuanCerita[]) {
    try {
      const kasus = await mesin.kasusBaru();
      for (const t of isian) {
        const [bagian, kunci] = t.jalur.split('.') as [string, string];
        (kasus as unknown as Record<string, Record<string, unknown>>)[bagian]![kunci] = t.nilai;
      }
      await buka(kasusTersimpanBaru(kasus, 'A1'));
    } catch (e) {
      galat = pesanGalat(e);
    }
  }

  function gantiProfil(p: Profil) {
    if (!aktif) return;
    aktif.kasus.profil = p;
    void ke(kursor);
  }

  onMount(() => {
    void (async () => {
      try {
        draf = await mesin.menampilkanDraf();
        await muatDaftar();
        const langsung = daftar.find((k) => k.id === bukaId);
        if (langsung) return await buka(langsung);
        if (daftar.length === 0) tampilan = 'sambutan';
        else tampilan = daftar[0]!.kursor === 'hasil' ? 'daftar' : 'lanjutkan';
      } catch (e) {
        galat = pesanGalat(e);
        tampilan = 'sambutan';
      }
    })();
    // The Android back button steps back one question instead of closing the app.
    const jaga = () => history.pushState({ ...history.state, faraid: true }, '');
    jaga();
    const mundur = () => {
      if (tampilan === 'wizard') {
        jaga();
        void kembali();
      } else history.back();
    };
    addEventListener('popstate', mundur);
    return () => removeEventListener('popstate', mundur);
  });
</script>

<div class="fr" bind:this={akar}>
  {#if draf}
    <p class="fr-draf">DRAF: aturan belum direview pakar. Jangan dipakai untuk membagi harta sungguhan.</p>
  {/if}
  {#if galat}<p class="fr-galat" role="alert">{galat}</p>{/if}
  {#if peringatanSimpanan && (tampilan === 'sambutan' || tampilan === 'lanjutkan' || tampilan === 'daftar' || (tampilan === 'wizard' && kursor === 'hasil'))}
    <p class="fr-panel fr-kecil" data-peringatan style="margin-bottom:1rem">{peringatanSimpanan}</p>
  {/if}

  {#if tampilan === 'memuat'}
    <p role="status">Membuka data di perangkat ini…</p>
  {:else if tampilan === 'sambutan'}
    <div class="fr-tumpuk" style="max-width:32rem;margin:10vh auto 0" data-layar="sambutan">
      <h1 tabindex="-1">Hitung pembagian warisan</h1>
      <p>Kami pandu langkah demi langkah. Sekitar 5 menit.</p>
      <p>Data tersimpan di perangkat ini, tidak dikirim ke mana pun{layanan.ai ? ', kecuali Anda menyetujui bantuan AI' : ''}.</p>
      <div class="fr-baris">
        <Button size="lg" class="fr-tombol" onclick={() => mulai()}>Mulai</Button>
        <Button size="lg" variant="outline" class="fr-tombol" onclick={() => mulai(true)}>Lihat contoh</Button>
        {#if layanan.ai}<Button size="lg" variant="outline" class="fr-tombol" onclick={ceritakan}>Isi dari cerita (AI)</Button>{/if}
      </div>
    </div>
  {:else if tampilan === 'lanjutkan'}
    <div class="fr-tumpuk" style="max-width:32rem;margin:10vh auto 0" data-layar="lanjutkan">
      <h1 tabindex="-1">Lanjutkan dari pertanyaan terakhir?</h1>
      <p>Kasus "{daftar[0]?.nama}" belum selesai. Semua isian masih ada.</p>
      <div class="fr-baris">
        <Button size="lg" class="fr-tombol" onclick={() => buka(daftar[0]!)}>Lanjutkan kasus</Button>
        <Button size="lg" variant="outline" class="fr-tombol" onclick={() => mulai()}>Mulai baru</Button>
        <Button size="lg" variant="ghost" class="fr-tombol" onclick={() => (tampilan = 'daftar')}>Lihat semua kasus</Button>
      </div>
    </div>
  {:else if tampilan === 'daftar'}
    <DaftarKasus {daftar} {simpanan} onbaru={() => mulai()} onbuka={buka} onberubah={muatDaftar} onceritakan={layanan.ai ? ceritakan : undefined} />
  {:else if tampilan === 'cerita' && layanan.ai}
    <CeritaAi ai={layanan.ai} onbatal={keluar} onpakai={dariCerita} />
  {:else if aktif}
    <ol class="fr-fase" aria-label="Tahap">
      {#each ['Input', 'Proses', 'Output'] as f, i (f)}
        <li aria-current={i === fase ? 'step' : undefined}>{i + 1}. {f}</li>
      {/each}
    </ol>
    {#if fase === 0}
      <nav class="fr-langkah" aria-label="Langkah input">
        {#each KELOMPOK as [id, nama] (id)}
          {@const isi = rencana.filter((r) => r.kelompok === id && r.perlu)}
          <button type="button" aria-current={isi.some((r) => r.id === kursor) ? 'step' : undefined} disabled={!isi[0]?.dijawab} onclick={() => { dariPeriksa = false; void ke(isi[0]!.id); }}>{nama}</button>
        {/each}
        <button type="button" aria-current={kursor === 'periksa' ? 'step' : undefined} disabled={rencana.some((r) => r.perlu && !r.dijawab)} onclick={() => ke('periksa')}>Periksa</button>
      </nav>
    {/if}

    {#if kursor === 'periksa' && selesaiNonMuslim}
      <div class="fr-tumpuk" data-layar="bukan-muslim">
        <h1 tabindex="-1">Kami belum bisa membantu untuk kasus ini</h1>
        <p>Kalkulator ini hanya memuat aturan waris Islam. Untuk almarhum yang bukan Muslim, pembagian mengikuti hukum perdata atau hukum adat.</p>
        <p>Notaris atau Pengadilan Negeri setempat bisa membantu keluarga.</p>
      </div>
      <div class="fr-aksi">
        <Button size="lg" variant="outline" class="fr-tombol" onclick={() => ke('A2')}>Kembali</Button>
        <Button size="lg" class="fr-tombol fr-utama" onclick={keluar}>Selesai</Button>
      </div>
    {:else if kursor === 'periksa'}
      <form onsubmit={(e) => { e.preventDefault(); void ke(aktif?.proses_dilihat ? 'hasil' : 'proses'); }}>
        <h1 tabindex="-1" style="margin-bottom:1rem">Periksa kembali</h1>
        <div class="fr-dua">
          <Periksa kasus={aktif.kasus} {rencana} onubah={(q) => { dariPeriksa = true; void ke(q); }} onprofil={(p) => { aktif!.kasus.profil = p; diubah(); }} />
          <PohonKeluarga kasus={aktif.kasus} />
        </div>
        <div class="fr-aksi">
          <Button size="lg" variant="outline" class="fr-tombol" onclick={kembali}>Kembali</Button>
          <Button size="lg" type="submit" class="fr-tombol fr-utama">Hitung pembagian</Button>
        </div>
      </form>
    {:else if kursor === 'proses'}
      <h1 tabindex="-1" style="margin-bottom:1rem">Proses perhitungan</h1>
      {#if hasil}
        {#key hasil}
          <div data-layar="proses">
            <Proses {hasil} {lain} onselesai={() => { aktif!.proses_dilihat = true; void ke('hasil'); }} onubah={() => ke('periksa')} onganti={gantiProfil} />
          </div>
        {/key}
      {/if}
    {:else if kursor === 'hasil'}
      <h1 tabindex="-1" style="margin-bottom:1rem">Hasil pembagian</h1>
      {#if hasil}
        <div data-layar="hasil">
          <HasilTampil {hasil} {banding} {lain} {sebelumnya} tersimpan={aktif} {layanan} onsimpan={simpanPasti} ondaftar={keluar} onubah={() => ke('periksa')} onganti={gantiProfil} />
        </div>
      {/if}
    {:else if tanya && tanya.id === kursor}
      <form novalidate onsubmit={(e) => { e.preventDefault(); void lanjut(); }}>
        <h1 tabindex="-1" style="margin-bottom:1rem">{judul(tanya.id, aktif.kasus)}</h1>
        <div class="fr-dua">
          <div class="fr-tumpuk">
            {#key tanya.id}
              <Layar kasus={aktif.kasus} {tanya} {ringkasan} onubah={diubah} bind:periksa={periksaLayar} />
            {/key}
            {#if tanya.id === 'C1'}
              <Button size="lg" variant="outline" class="fr-tombol" onclick={() => lanjut(true)}>Belum tahu nilainya, lihat bagiannya saja</Button>
            {/if}
            {#if kurang}<p class="fr-galat" role="alert">{kurang}</p>{/if}
          </div>
          <PohonKeluarga kasus={aktif.kasus} />
        </div>
        <div class="fr-aksi">
          <Button size="lg" variant="outline" class="fr-tombol" onclick={kembali}>Kembali</Button>
          {#if !['A1', 'A2', 'C1'].includes(tanya.id)}
            <Button size="lg" variant="outline" class="fr-tombol" onclick={() => lanjut(true)}>Belum tahu</Button>
          {/if}
          <Button size="lg" type="submit" class="fr-tombol fr-utama">Lanjut</Button>
        </div>
      </form>
    {/if}
  {/if}
</div>
