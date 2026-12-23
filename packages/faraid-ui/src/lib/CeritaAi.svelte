<script lang="ts">
  import { Button } from '@cecepazhar/caui';
  import PersetujuanAi from './PersetujuanAi.svelte';
  import { AlurAi } from './ai.svelte';
  import type { SiapAi, TemuanCerita, TerisiCerita } from './jenis';
  import type { Layanan } from './mesin';
  let { ai, onbatal, onpakai }: {
    ai: NonNullable<Layanan['ai']>;
    onbatal: () => void;
    onpakai: (isian: TemuanCerita[]) => void;
  } = $props();

  let cerita = $state('');
  let nama = $state('');
  let benar = $state<Record<string, boolean>>({});
  let samaran: SiapAi['nama'] = [];
  // svelte-ignore state_referenced_locally
  const alur = new AlurAi<TerisiCerita>(ai, (teks, kunci) => ai.cerita(teks, kunci));
  const dipilih = $derived((alur.hasil?.isian ?? []).filter((t) => benar[t.kunci]));

  const kirim = () =>
    alur.siapkan(async () => {
      const s = await ai.siapkanCerita(cerita, nama.split(/[,\n]/).map((n) => n.trim()).filter(Boolean));
      samaran = s.nama;
      benar = {};
      return s;
    });
  /** Names return only on this screen. */
  const asli = (teks: string) => samaran.reduce((t, [label, n]) => t.replaceAll(label, n), teks);
  const tampil = (n: TemuanCerita['nilai']) =>
    n === true ? 'Ya' : n === false ? 'Tidak' : n === 'laki_laki' ? 'Laki-laki' : n === 'perempuan' ? 'Perempuan' : n === 0 ? 'Tidak ada' : `${n} orang`;
</script>

<div class="fr-tumpuk" data-layar="cerita" style="max-width:40rem">
  {#if alur.hasil}
    <h1 tabindex="-1">Periksa satu per satu</h1>
    <p>AI bisa keliru. Centang hanya yang benar. Yang tidak dicentang akan ditanyakan seperti biasa.</p>
    {#each alur.hasil.isian as t (t.kunci)}
      <label class="fr-panel fr-baris" style="align-items:flex-start;flex-wrap:nowrap" data-temuan={t.kunci}>
        <input type="checkbox" bind:checked={() => benar[t.kunci] ?? false, (v) => (benar[t.kunci] = v)} />
        <span><strong>{t.label}: {tampil(t.nilai)}</strong><br /><span class="fr-samar">Dari cerita: "{asli(t.kutipan)}"</span></span>
      </label>
    {:else}
      <p>Tidak ada data keluarga yang terbaca dari cerita ini.</p>
    {/each}
    <details>
      <summary>Belum diketahui: {alur.hasil.belum_diketahui.length} hal</summary>
      <p>{alur.hasil.belum_diketahui.join(', ')}.</p>
    </details>
    <div class="fr-aksi">
      <Button size="lg" variant="outline" class="fr-tombol" onclick={() => (alur.hasil = null)}>Ubah cerita</Button>
      <Button size="lg" class="fr-tombol fr-utama" onclick={() => onpakai($state.snapshot(dipilih) as TemuanCerita[])}>{dipilih.length ? `Pakai ${dipilih.length} isian` : 'Lanjut tanpa isian'}</Button>
    </div>
  {:else}
    <h1 tabindex="-1">Ceritakan keluarganya</h1>
    <form class="fr-tumpuk" novalidate onsubmit={(e) => { e.preventDefault(); void kirim(); }}>
      <div class="fr-isian">
        <label for="fr-cerita">Siapa yang wafat, dan siapa saja keluarganya?</label>
        <textarea id="fr-cerita" rows="7" maxlength="4000" bind:value={cerita} aria-describedby="fr-cerita-ket"></textarea>
        <p class="fr-samar" id="fr-cerita-ket">Contoh: Bapak wafat bulan lalu, meninggalkan seorang istri, dua anak laki-laki, dan ibunya masih hidup.</p>
      </div>
      <div class="fr-isian">
        <label for="fr-samar-nama">Nama yang harus disembunyikan (pisahkan dengan koma)</label>
        <input id="fr-samar-nama" autocomplete="off" bind:value={nama} />
        <p class="fr-samar">Nama berhuruf besar dan nominal disembunyikan otomatis. Tulis di sini bila ada nama berhuruf kecil.</p>
      </div>
      {#if alur.kurang}<p role="status">{alur.kurang}</p>{/if}
      {#if alur.galat && !alur.siap}<p class="fr-galat" role="alert">{alur.galat}</p>{/if}
      <div class="fr-aksi">
        <Button size="lg" variant="outline" class="fr-tombol" onclick={onbatal}>Batal</Button>
        {#if alur.kurang}<Button size="lg" variant="outline" class="fr-tombol" onclick={ai.bukaPengaturan}>Buka Pengaturan</Button>{/if}
        <Button size="lg" type="submit" class="fr-tombol fr-utama" loading={alur.sibuk && !alur.siap}>Lihat yang akan dikirim</Button>
      </div>
    </form>
  {/if}
</div>
<PersetujuanAi siap={alur.siap} dewasa={alur.dewasa} sibuk={alur.sibuk} galat={alur.galat} ontutup={() => (alur.siap = null)} onsetuju={() => alur.setuju()} />
