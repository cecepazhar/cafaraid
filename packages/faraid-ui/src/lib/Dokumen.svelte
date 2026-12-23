<script lang="ts">
  import { Button } from '@cecepazhar/caui';
  import Dialog from './Dialog.svelte';
  import InputRupiah from './InputRupiah.svelte';
  import type { BarisSepakat, KasusTersimpan, Pembagian } from './jenis';
  import { pesanGalat, unduh, type Layanan } from './mesin';
  import { rupiah } from './rupiah';
  let { tersimpan, pembagian, final, dokumen, onsimpan }: {
    tersimpan: KasusTersimpan;
    pembagian: Pembagian;
    final: boolean;
    dokumen: NonNullable<Layanan['dokumen']>;
    onsimpan: () => Promise<void>;
  } = $props();

  let tawaran = $state(false);
  let musyawarah = $state(false);
  let sibuk = $state(false);
  let galat = $state('');
  let pesan = $state('');
  let sah = $state<Record<string, boolean>>({});

  // The engine's amount per person, one row each. Nothing is calculated here.
  const orang = $derived(
    pembagian.penerima.flatMap((p) =>
      Array.from({ length: p.jumlah }, (_, i) => ({
        kode: p.kode,
        urut: i + 1,
        label: p.jumlah === 1 ? p.nama : `${p.nama} ${i + 1}`,
        asli: p.rupiah_per_orang ?? 0
      }))
    )
  );
  const warisan = $derived(pembagian.harta?.warisan_bersih ?? null);
  const baris = $derived(tersimpan.kesepakatan?.baris ?? []);
  const selisih = $derived((warisan ?? 0) - baris.reduce((t, b) => t + b.rupiah, 0));

  function isi(o: { kode: string; urut: number }): BarisSepakat | undefined {
    return baris.find((b) => b.kode === o.kode && b.urut === o.urut);
  }
  function mulaiIsi(ulang = false) {
    // Names and amounts already typed stay when the family is still the same.
    const lama = ulang ? undefined : tersimpan.kesepakatan;
    tersimpan.kesepakatan = {
      baris: orang.map((o) => {
        const l = lama?.baris.find((b) => b.kode === o.kode && b.urut === o.urut);
        return { kode: o.kode, urut: o.urut, nama: isi(o)?.nama ?? '', rupiah: l?.rupiah ?? o.asli };
      })
    };
    sah = {};
  }

  async function kerjakan(kerja: () => Promise<void>) {
    if (sibuk) return;
    sibuk = true;
    galat = pesan = '';
    try {
      await kerja();
    } catch (e) {
      galat = pesanGalat(e);
    } finally {
      sibuk = false;
    }
  }
  const nama = (awal: string) => `${awal}-${new Date().toISOString().slice(0, 10)}.pdf`;
  const cetak = () =>
    kerjakan(async () => {
      if ((await dokumen.paket()) === 'gratis') return void (tawaran = true);
      await onsimpan();
      unduh(await dokumen.laporan(tersimpan.id), nama('laporan-waris'), 'application/pdf');
      pesan = 'Laporan PDF dibuat di perangkat ini.';
    });
  const buka = () =>
    kerjakan(async () => {
      if ((await dokumen.paket()) === 'gratis') return void (tawaran = true);
      if (warisan === null) throw new Error('Isi nilai harta dulu, supaya hasil kesepakatan bisa dicocokkan.');
      if (!final) throw new Error('Hasil masih sementara. Lengkapi datanya dulu sebelum membuat catatan musyawarah.');
      mulaiIsi();
      musyawarah = true;
    });
  const cetakCatatan = () =>
    kerjakan(async () => {
      if (Object.values(sah).includes(false)) throw new Error('Masih ada nominal yang belum terbaca.');
      if (selisih !== 0) throw new Error('Jumlah kesepakatan belum sama dengan warisan yang dibagi.');
      await onsimpan();
      unduh(await dokumen.catatan(tersimpan.id), nama('catatan-musyawarah'), 'application/pdf');
      musyawarah = false;
      pesan = 'Catatan musyawarah dibuat di perangkat ini.';
    });
</script>

<section class="fr-panel fr-tumpuk" style="margin-top:1rem" data-uji="dokumen">
  <h2 style="margin:0">Dokumen untuk keluarga</h2>
  <div class="fr-baris">
    <Button size="lg" variant="outline" class="fr-tombol" onclick={cetak}>Laporan PDF</Button>
    <Button size="lg" variant="outline" class="fr-tombol" onclick={buka}>Catatan musyawarah</Button>
  </div>
  <p role="status">{pesan}</p>
  {#if galat && !musyawarah}<p class="fr-galat" role="alert">{galat}</p>{/if}
</section>

<Dialog buka={tawaran} judul="Fitur Paket Keluarga" ontutup={() => (tawaran = false)}>
  <div class="fr-tumpuk">
    <p>Hasil hitung, alasan, dan perbandingan tetap gratis. Paket Keluarga menambahkan:</p>
    <ul class="fr-tumpuk" style="gap:.25rem">
      <li>• Laporan PDF lengkap</li>
      <li>• Catatan musyawarah dengan kolom tanda tangan</li>
      <li>• Kasus tersimpan tanpa batas</li>
    </ul>
    {#if dokumen.harga}<p><strong>{dokumen.harga}</strong>, sekali bayar <span class="fr-samar">(harga usulan)</span></p>{/if}
    <div class="fr-baris">
      <Button class="fr-tombol" onclick={() => { tawaran = false; dokumen.bukaPaket(); }}>Lihat paket</Button>
      <Button variant="outline" class="fr-tombol" onclick={() => (tawaran = false)}>Nanti saja</Button>
    </div>
  </div>
</Dialog>

<Dialog buka={musyawarah} judul="Catatan musyawarah" ontutup={() => { musyawarah = false; void onsimpan().catch((e) => (galat = pesanGalat(e))); }}>
  <form class="fr-tumpuk" novalidate onsubmit={(e) => { e.preventDefault(); void cetakCatatan(); }}>
    <p>Isi pembagian yang disepakati keluarga. Bagian menurut perhitungan tetap dicetak di sebelahnya.</p>
    {#each orang as o (`${o.kode}${o.urut}`)}
      {@const b = isi(o)}
      {#if b}
        <fieldset class="fr-pilihan" data-orang={`${o.kode}${o.urut}`}>
          <legend>{o.label}</legend>
          <p class="fr-samar">Menurut perhitungan: <span class="fr-nominal">{rupiah(o.asli)}</span></p>
          <div class="fr-isian">
            <span class="fr-label" id={`fr-nama-${o.kode}${o.urut}`}>Nama (boleh kosong)</span>
            <input maxlength="60" autocomplete="off" aria-labelledby={`fr-nama-${o.kode}${o.urut}`} bind:value={b.nama} />
          </div>
          <InputRupiah label="Hasil kesepakatan" nilai={b.rupiah} onubah={(n) => (b.rupiah = n)} bind:sah={() => sah[`${o.kode}${o.urut}`] ?? true, (v) => (sah[`${o.kode}${o.urut}`] = v)} />
        </fieldset>
      {/if}
    {/each}
    <p role="status" data-uji="selisih">
      {#if selisih > 0}Masih ada <strong>{rupiah(selisih)}</strong> yang belum dibagikan.
      {:else if selisih < 0}Kelebihan <strong>{rupiah(-selisih)}</strong> dari warisan yang dibagi.
      {:else}Jumlahnya sudah sama dengan warisan yang dibagi, {rupiah(warisan ?? 0)}.{/if}
    </p>
    {#if galat}<p class="fr-galat" role="alert">{galat}</p>{/if}
    <div class="fr-baris">
      <Button type="submit" class="fr-tombol" loading={sibuk}>Buat PDF</Button>
      <Button variant="outline" class="fr-tombol" onclick={() => mulaiIsi(true)}>Samakan dengan perhitungan</Button>
    </div>
  </form>
</Dialog>
