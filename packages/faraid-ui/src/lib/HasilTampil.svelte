<script lang="ts">
  import { Alert, Button } from '@cecepazhar/caui';
  import KartuBagian from './KartuBagian.svelte';
  import PesanTanpaHasil from './PesanTanpaHasil.svelte';
  import TabelBanding from './TabelBanding.svelte';
  import { NAMA_PROFIL, type Hasil, type KasusTersimpan, type Pembagian, type Perbandingan, type Profil } from './jenis';
  import type { Layanan } from './mesin';
  import { rupiah } from './rupiah';
  let { hasil, banding, lain, sebelumnya, tersimpan, layanan, ondaftar, onubah, onganti }: {
    hasil: Hasil;
    banding: Perbandingan | null;
    lain: Profil[];
    sebelumnya: Pembagian | null;
    tersimpan: KasusTersimpan;
    layanan: Layanan;
    ondaftar: () => void;
    onubah: () => void;
    onganti: (p: Profil) => void;
  } = $props();

  const p = $derived('pembagian' in hasil ? hasil.pembagian : null);
  const urut = $derived(p ? [...p.penerima].sort((a, b) => b.permil_kelompok - a.permil_kelompok) : []);
  function berubah(kode: string): boolean {
    if (!sebelumnya || !p) return false;
    const inti = (x: Pembagian) => {
      const o = x.penerima.find((y) => y.kode === kode);
      return o ? `${o.pecahan_per_orang}|${o.rupiah_per_orang}` : '';
    };
    return inti(sebelumnya) !== inti(p);
  }
</script>

{#if !p}
  <PesanTanpaHasil {hasil} {lain} {onganti} />
{:else}
  <div class="fr-tumpuk">
    <section class="fr-panel fr-tumpuk" style="gap:.5rem">
      <div class="fr-baris">
        <span class="fr-lencana">Rujukan: {NAMA_PROFIL[hasil.profil]}</span>
        <span class="fr-lencana" data-uji="status">{hasil.status}</span>
        {#if hasil.status_review === 'draf'}<span class="fr-lencana">DRAF</span>{/if}
      </div>
      {#if p.harta}
        <p class="fr-samar">Warisan yang dibagi</p>
        <p class="fr-nominal fr-besar">{rupiah(p.harta.warisan_bersih)}</p>
      {:else}
        <p>Nilai harta belum diisi, jadi hasil tampil sebagai pecahan dan persen.</p>
      {/if}
    </section>
    {#if hasil.status === 'Sementara'}
      <Alert variant="warning" title="Hasil ini sementara. Yang ditunggu:">
        <ul>{#each hasil.menunggu as m, i (i)}<li>{m.pesan}</li>{/each}</ul>
      </Alert>
    {/if}

    <section class="fr-tumpuk">
      <h2>Bagian tiap orang</h2>
      {#each urut as x (x.kode)}<KartuBagian penerima={x} berubah={berubah(x.kode)} />{/each}
      {#if p.sisa_belum_ditentukan !== '0'}
        <p class="fr-panel">Sisa <strong>{p.sisa_belum_ditentukan}</strong> belum ditentukan penerimanya menurut rujukan ini.</p>
      {/if}
      {#if p.sisa_pembulatan}<p class="fr-samar">Sisa pembulatan: {rupiah(p.sisa_pembulatan)}. Bagikan sesuai kesepakatan keluarga.</p>{/if}
    </section>

    {#if p.terhalang.length}
      <section class="fr-panel">
        <h2>Yang tidak menerima</h2>
        <ul class="fr-tumpuk">
          {#each p.terhalang as t, i (i)}
            <li><strong>{t.nama} ({t.jumlah} orang)</strong><br />{t.alasan} <span class="fr-samar fr-kecil">({t.id_aturan})</span></li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if hasil.catatan.length}
      <section class="fr-panel">
        <h2>Catatan</h2>
        <ul class="fr-tumpuk">{#each hasil.catatan as c, i (i)}<li>{c.pesan} <span class="fr-samar fr-kecil">({c.id_aturan})</span></li>{/each}</ul>
      </section>
    {/if}
    {#if banding}
      <details class="fr-rinci fr-panel"><summary>Bandingkan rujukan</summary><TabelBanding {banding} /></details>
    {/if}
    <details class="fr-rinci fr-panel">
      <summary>Lihat perhitungan lengkap</summary>
      <ol class="fr-tumpuk">
        {#each hasil.langkah as l (l.urutan)}
          <li><strong>{l.judul}</strong><br />{l.kalimat} <span class="fr-samar fr-kecil">({l.id_aturan})</span></li>
        {/each}
      </ol>
      <p class="fr-samar fr-kecil">Versi aturan: {hasil.versi_aturan}</p>
    </details>
  </div>
{/if}
<p class="fr-samar" style="margin-top:1rem">Hasil ini alat bantu, bukan putusan hukum.</p>
<div class="fr-aksi">
  <Button size="lg" class="fr-tombol fr-utama" onclick={ondaftar}>Simpan</Button>
  <Button size="lg" variant="outline" class="fr-tombol" onclick={onubah}>Ubah data</Button>
  {#if p && layanan.laporanPdf}<Button size="lg" variant="outline" class="fr-tombol" onclick={() => layanan.laporanPdf?.(tersimpan)}>Laporan PDF</Button>{/if}
  {#if p && layanan.catatan}<Button size="lg" variant="outline" class="fr-tombol" onclick={() => layanan.catatan?.(tersimpan)}>Catatan musyawarah</Button>{/if}
  {#if p && layanan.jelaskan}<Button size="lg" variant="outline" class="fr-tombol" onclick={() => layanan.jelaskan?.(tersimpan)}>Jelaskan dengan AI</Button>{/if}
</div>
