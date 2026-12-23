<script lang="ts">
  import { Button } from '@cecepazhar/caui';
  import Dialog from './Dialog.svelte';
  import type { KasusTersimpan } from './jenis';
  import { pesanGalat, unduh, type Penyimpanan } from './mesin';
  let { daftar, simpanan, onbaru, onbuka, onberubah, onceritakan }: {
    daftar: KasusTersimpan[];
    simpanan: Penyimpanan;
    onbaru: () => void;
    onbuka: (k: KasusTersimpan) => void;
    onberubah: () => Promise<void>;
    onceritakan?: () => void;
  } = $props();

  let hapus = $state<KasusTersimpan | null>(null);
  let ganti = $state<KasusTersimpan | null>(null);
  let namaBaru = $state('');
  let cadangan = $state<'simpan' | 'pulihkan' | null>(null);
  let sandi = $state('');
  let ulang = $state('');
  let berkas = $state<File | null>(null);
  let pesan = $state('');
  let galat = $state('');
  let sibuk = $state(false);
  let cari = $state('');
  // Searching only helps once the list is longer than a screen.
  const BANYAK = 8;
  const tampil = $derived(daftar.filter((k) => k.nama.toLocaleLowerCase('id').includes(cari.trim().toLocaleLowerCase('id'))));

  async function jalankan(kerja: () => Promise<string>) {
    if (sibuk) return;
    sibuk = true;
    galat = '';
    try {
      pesan = await kerja();
      hapus = ganti = cadangan = null;
      sandi = ulang = '';
      berkas = null;
      await onberubah();
    } catch (e) {
      galat = pesanGalat(e);
    } finally {
      sibuk = false;
    }
  }

  const salin = (k: KasusTersimpan) =>
    jalankan(async () => {
      const kini = new Date().toISOString();
      await simpanan.simpan({ ...$state.snapshot(k), id: crypto.randomUUID(), nama: `${k.nama} (salinan)`, dibuat: kini, diubah: kini } as KasusTersimpan);
      return 'Kasus disalin.';
    });
  const simpanNama = () =>
    jalankan(async () => {
      if (!namaBaru.trim()) throw new Error('Nama tidak boleh kosong.');
      await simpanan.simpan({ ...($state.snapshot(ganti) as KasusTersimpan), nama: namaBaru.trim() });
      return 'Nama diganti.';
    });
  const buatCadangan = () =>
    jalankan(async () => {
      if (sandi !== ulang) throw new Error('Kedua kata sandi belum sama.');
      const isi = await simpanan.cadangkan(sandi);
      unduh(isi, `cadangan-${new Date().toISOString().slice(0, 10)}.cafaraid`, 'application/octet-stream');
      return 'Cadangan dibuat. Simpan kata sandinya, karena tidak bisa dipulihkan.';
    });
  const pulihkan = () =>
    jalankan(async () => {
      if (!berkas) throw new Error('Pilih berkas cadangan dulu.');
      const n = await simpanan.pulihkan(new Uint8Array(await berkas.arrayBuffer()), sandi);
      return `${n} kasus dipulihkan.`;
    });
  const waktu = (t: string) => new Date(t).toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric' });
</script>

<div class="fr-tumpuk" data-layar="daftar">
  <h1 tabindex="-1">Kasus warisan</h1>
  <div class="fr-baris">
    <Button size="lg" class="fr-tombol" onclick={onbaru}>Hitung warisan baru</Button>
    {#if onceritakan}<Button size="lg" variant="outline" class="fr-tombol" onclick={onceritakan}>Isi dari cerita (AI)</Button>{/if}
  </div>
  <p role="status">{pesan}</p>
  {#if galat && !hapus && !ganti && !cadangan}<p class="fr-galat" role="alert">{galat}</p>{/if}
  {#if daftar.length > BANYAK}
    <div class="fr-isian"><label for="fr-cari">Cari kasus</label><input id="fr-cari" type="search" autocomplete="off" bind:value={cari} /></div>
    <p class="fr-samar" role="status">{tampil.length} dari {daftar.length} kasus</p>
  {/if}
  <ul class="fr-tumpuk">
    {#each tampil as k (k.id)}
      <li class="fr-panel fr-tumpuk" style="gap:.5rem">
        <h2 style="margin:0">{k.nama}</h2>
        <p class="fr-samar fr-kecil">Diubah {waktu(k.diubah)} · {k.kursor === 'hasil' ? 'Sudah dihitung' : 'Belum selesai'}</p>
        <div class="fr-baris">
          <Button variant="secondary" class="fr-tombol" onclick={() => onbuka(k)}>Buka<span class="fr-tersembunyi">&nbsp;{k.nama}</span></Button>
          <Button variant="ghost" class="fr-tombol" onclick={() => { galat = ''; namaBaru = k.nama; ganti = k; }}>Ganti nama<span class="fr-tersembunyi">&nbsp;{k.nama}</span></Button>
          <Button variant="ghost" class="fr-tombol" onclick={() => salin(k)}>Salin<span class="fr-tersembunyi">&nbsp;{k.nama}</span></Button>
          <Button variant="ghost" class="fr-tombol" onclick={() => { galat = ''; hapus = k; }}>Hapus<span class="fr-tersembunyi">&nbsp;{k.nama}</span></Button>
        </div>
      </li>
    {/each}
  </ul>
  <section class="fr-panel fr-tumpuk">
    <h2 style="margin:0">Cadangan</h2>
    <p class="fr-samar">Satu berkas terenkripsi berisi semua kasus. Bisa dibuka di aplikasi maupun di web.</p>
    <div class="fr-baris">
      <Button variant="outline" class="fr-tombol" disabled={daftar.length === 0} onclick={() => { galat = ''; cadangan = 'simpan'; }}>Buat cadangan</Button>
      <Button variant="outline" class="fr-tombol" onclick={() => { galat = ''; cadangan = 'pulihkan'; }}>Pulihkan cadangan</Button>
    </div>
  </section>
</div>

{#snippet kesalahan()}{#if galat}<p class="fr-galat" role="alert">{galat}</p>{/if}{/snippet}

<Dialog buka={hapus !== null} judul="Hapus kasus ini?" ontutup={() => (hapus = null)}>
  <div class="fr-tumpuk">
    <p>"{hapus?.nama}" akan dihapus dari perangkat ini.</p>
    {@render kesalahan()}
    <div class="fr-baris">
      <Button variant="danger" class="fr-tombol" onclick={() => jalankan(async () => { await simpanan.hapus(hapus!.id); return 'Kasus dihapus.'; })}>Ya, hapus</Button>
      <Button variant="outline" class="fr-tombol" onclick={() => (hapus = null)}>Batal</Button>
    </div>
  </div>
</Dialog>

<Dialog buka={ganti !== null} judul="Ganti nama kasus" ontutup={() => (ganti = null)}>
  <form class="fr-tumpuk" onsubmit={(e) => { e.preventDefault(); void simpanNama(); }}>
    <div class="fr-isian"><label for="fr-nama-kasus">Nama kasus</label><input id="fr-nama-kasus" maxlength="80" bind:value={namaBaru} /></div>
    {@render kesalahan()}
    <Button type="submit" class="fr-tombol">Simpan nama</Button>
  </form>
</Dialog>

<Dialog buka={cadangan !== null} judul={cadangan === 'pulihkan' ? 'Pulihkan cadangan' : 'Buat cadangan'} ontutup={() => (cadangan = null)}>
  <form class="fr-tumpuk" onsubmit={(e) => { e.preventDefault(); void (cadangan === 'pulihkan' ? pulihkan() : buatCadangan()); }}>
    {#if cadangan === 'pulihkan'}
      <div class="fr-isian"><label for="fr-berkas">Berkas .cafaraid</label><input id="fr-berkas" type="file" accept=".cafaraid" onchange={(e) => (berkas = e.currentTarget.files?.[0] ?? null)} /></div>
    {/if}
    <div class="fr-isian"><label for="fr-sandi">Kata sandi cadangan</label><input id="fr-sandi" type="password" autocomplete="new-password" bind:value={sandi} /><span class="fr-samar fr-kecil">Minimal 8 karakter.</span></div>
    {#if cadangan === 'simpan'}
      <div class="fr-isian"><label for="fr-ulang">Ulangi kata sandi</label><input id="fr-ulang" type="password" autocomplete="new-password" bind:value={ulang} /></div>
    {/if}
    {@render kesalahan()}
    <Button type="submit" class="fr-tombol" loading={sibuk}>{cadangan === 'pulihkan' ? 'Pulihkan' : 'Buat cadangan'}</Button>
  </form>
</Dialog>
