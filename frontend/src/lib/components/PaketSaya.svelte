<script lang="ts">
  import '../../../../packages/faraid-ui/src/lib/gaya.css';
  import { onMount } from 'svelte';
  import { Button } from '@cecepazhar/caui';
  import { proLogin, proLogout, proRegister } from '$lib/api/pro';
  import { getLocale } from '$lib/i18n/index.svelte';
  import { panggil } from '$lib/faraid/galat';
  import { HARGA, bacaLembaga, logoJpeg, segarkanPaket, simpanLembaga, statusPaket, type Lembaga, type StatusPaket } from '$lib/faraid/mesin-tauri';

  const NAMA = { gratis: 'Gratis', keluarga: 'Keluarga', profesional: 'Profesional' };
  // Store rules: the Android app shows no price and no way to buy.
  const android = /Android/i.test(navigator.userAgent);

  let status = $state<StatusPaket | null>(null);
  let lembaga = $state<Lembaga>({ nama: '', logo: null });
  let adaLembaga = $state(false);
  let email = $state('');
  let kode = $state('');
  let terkirim = $state(false);
  let sibuk = $state(false);
  let galat = $state('');
  let pesan = $state('');

  const tanggal = (t: string) => new Date(t).toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric' });
  const logoUrl = $derived(lembaga.logo ? `data:image/jpeg;base64,${btoa(lembaga.logo.map((n) => String.fromCharCode(n)).join(''))}` : '');

  async function kerjakan(kerja: () => Promise<string>) {
    if (sibuk) return;
    sibuk = true;
    galat = pesan = '';
    try {
      pesan = await kerja();
    } catch (e) {
      galat = e instanceof Error ? e.message : String(e);
    } finally {
      sibuk = false;
    }
  }
  async function muat() {
    status = await statusPaket();
    const l = await bacaLembaga();
    adaLembaga = l !== null;
    if (l) lembaga = l;
  }
  onMount(() => void kerjakan(async () => (await muat(), '')));

  const kirimKode = () =>
    kerjakan(async () => {
      if (!email.includes('@')) throw new Error('Isi alamat email dulu.');
      await panggil(proRegister(email.trim(), '', '', getLocale()));
      terkirim = true;
      return 'Kode masuk dikirim ke email Anda.';
    });
  const masuk = () =>
    kerjakan(async () => {
      await panggil(proLogin(email.trim(), kode.trim()), { 'FRD-HTTP-006': 'Kode salah atau sudah tidak berlaku.' });
      kode = '';
      terkirim = false;
      await muat();
      return 'Anda sudah masuk.';
    });
  const keluar = () =>
    kerjakan(async () => {
      await panggil(proLogout());
      await muat();
      return 'Anda sudah keluar. Semua kasus tetap ada di perangkat ini.';
    });
  const segarkan = () =>
    kerjakan(async () => {
      status = await segarkanPaket();
      return 'Status paket sudah diperiksa.';
    });
  const simpan = () =>
    kerjakan(async () => {
      await simpanLembaga($state.snapshot(lembaga));
      adaLembaga = true;
      return 'Identitas lembaga disimpan.';
    });
  const hapus = () =>
    kerjakan(async () => {
      await simpanLembaga(null);
      lembaga = { nama: '', logo: null };
      adaLembaga = false;
      return 'Identitas lembaga dihapus.';
    });
</script>

<div class="fr fr-tumpuk" style="padding-inline:0" data-layar="paket">
  <section class="fr-panel fr-tumpuk">
    <h2 style="margin:0">Paket Anda: {status ? NAMA[status.paket] : 'memuat…'}</h2>
    {#if status?.peringatan === 'masa_tenggang'}
      <p class="fr-galat">Paket berakhir {status.berlakuSampai ? tanggal(status.berlakuSampai) : ''}. Fitur masih bisa dipakai sebentar. Perpanjang sebelum masa tenggang habis.</p>
    {:else if status?.peringatan === 'berakhir'}
      <p class="fr-galat">Paket sudah berakhir. Semua kasus dan cadangan tetap bisa dibuka.</p>
    {:else if status?.peringatan === 'perlu_daring'}
      <p class="fr-galat">Paket perlu diperiksa ulang lewat internet. Sambungkan internet, lalu tekan "Periksa status".</p>
    {:else if status?.berlakuSampai}
      <p>Berlaku sampai {tanggal(status.berlakuSampai)}.</p>
    {/if}
    {#if status?.email}
      <p class="fr-samar">Masuk sebagai {status.email}</p>
      <div class="fr-baris">
        <Button variant="outline" class="fr-tombol" onclick={segarkan}>Periksa status</Button>
        <Button variant="ghost" class="fr-tombol" onclick={keluar}>Keluar</Button>
      </div>
    {:else if status?.layananAda}
      <form class="fr-tumpuk" style="max-width:24rem" onsubmit={(e) => { e.preventDefault(); void (terkirim ? masuk() : kirimKode()); }}>
        <p>Sudah membeli? Masuk dengan email yang dipakai saat membeli.</p>
        <div class="fr-isian"><label for="pk-email">Email</label><input id="pk-email" type="email" autocomplete="email" bind:value={email} disabled={terkirim} /></div>
        {#if terkirim}
          <div class="fr-isian"><label for="pk-kode">Kode dari email</label><input id="pk-kode" inputmode="numeric" autocomplete="one-time-code" bind:value={kode} /></div>
        {/if}
        <div class="fr-baris">
          <Button type="submit" class="fr-tombol">{terkirim ? 'Masuk' : 'Kirim kode'}</Button>
          {#if terkirim}<Button variant="ghost" class="fr-tombol" onclick={() => (terkirim = false)}>Ganti email</Button>{/if}
        </div>
      </form>
    {:else if status}
      <p>Pembelian belum dibuka. Fitur gratis tetap bisa dipakai penuh.</p>
    {/if}
    <p role="status">{pesan}</p>
    {#if galat}<p class="fr-galat" role="alert">{galat}</p>{/if}
  </section>

  <section class="fr-panel fr-tumpuk">
    <h2 style="margin:0">Isi paket</h2>
    <div><h3>Gratis</h3><p>Hitung, alasan, perbandingan lima rujukan, cadangan terenkripsi, dan {status?.batasKasusGratis ?? 3} kasus tersimpan.</p></div>
    <div><h3>Keluarga{#if HARGA.keluarga && !android}: {HARGA.keluarga} sekali bayar (harga usulan){/if}</h3><p>Laporan PDF, catatan musyawarah, dan kasus tanpa batas.</p></div>
    <div><h3>Profesional{#if HARGA.profesional && !android}: {HARGA.profesional} per tahun (harga usulan){/if}</h3><p>Semua isi Keluarga, ditambah nama dan logo lembaga di dokumen.</p></div>
  </section>

  {#if status?.paket === 'profesional' || adaLembaga}
    <form class="fr-panel fr-tumpuk" data-uji="lembaga" onsubmit={(e) => { e.preventDefault(); void simpan(); }}>
      <h2 style="margin:0">Identitas lembaga</h2>
      {#if status?.paket !== 'profesional'}<p>Identitas ini tidak dicetak karena Paket Profesional tidak aktif.</p>{/if}
      <div class="fr-isian"><label for="pk-lembaga">Nama lembaga</label><input id="pk-lembaga" maxlength="100" bind:value={lembaga.nama} /></div>
      <div class="fr-isian">
        <label for="pk-logo">Logo (boleh kosong)</label>
        <input id="pk-logo" type="file" accept="image/png,image/jpeg" onchange={(e) => { const f = e.currentTarget.files?.[0]; if (f) void kerjakan(async () => { lembaga.logo = await logoJpeg(f); return 'Logo siap disimpan.'; }); }} />
      </div>
      {#if logoUrl}<img src={logoUrl} alt="Logo lembaga" style="max-width:12rem;max-height:5rem;background:#fff" />{/if}
      <div class="fr-baris">
        {#if status?.paket === 'profesional'}<Button type="submit" class="fr-tombol">Simpan identitas</Button>{/if}
        {#if adaLembaga}<Button variant="ghost" class="fr-tombol" onclick={hapus}>Hapus identitas</Button>{/if}
      </div>
    </form>
  {/if}
</div>
