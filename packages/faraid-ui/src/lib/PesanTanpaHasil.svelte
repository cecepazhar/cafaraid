<script lang="ts">
  import { Alert } from '@cecepazhar/caui';
  import { NAMA_PROFIL, type Hasil, type Profil } from './jenis';
  import { rupiah } from './rupiah';
  let { hasil, lain, onganti }: { hasil: Hasil; lain: Profil[]; onganti: (p: Profil) => void } = $props();
</script>

<div class="fr-tumpuk" data-status={hasil.status}>
  {#if hasil.status === 'HartaTidakCukup'}
    <h2>Harta belum cukup untuk menutup kewajiban</h2>
    <p>
      Kewajiban lebih besar dari harta sebesar <strong class="fr-nominal">{rupiah(hasil.kekurangan)}</strong>. Harta
      peninggalan {rupiah(hasil.peninggalan)} dipakai lebih dulu untuk membayar kewajiban, jadi belum ada yang dibagi.
    </p>
    <p>Ahli waris tidak wajib menutup hutang melebihi harta peninggalan (KHI Pasal 175).</p>
  {:else if hasil.status === 'InputSalah'}
    <h2>Ada isian yang perlu diperbaiki</h2>
    <ul class="fr-tumpuk">{#each hasil.kesalahan as k, i (i)}<li>{k.pesan}</li>{/each}</ul>
  {:else if hasil.status === 'TidakDidukung'}
    <h2>Kasus ini belum bisa dihitung dengan {NAMA_PROFIL[hasil.profil]}</h2>
    <p>Kami tidak menebak. Penyebabnya:</p>
    <ul class="fr-tumpuk">
      {#each hasil.alasan as a (a.id_aturan)}
        <li class="fr-panel">{a.pesan} <span class="fr-samar fr-kecil">({a.id_aturan})</span></li>
      {/each}
    </ul>
    {#if lain.length}
      <h3>Rujukan yang masih bisa menghitung</h3>
      <div class="fr-baris">
        {#each lain as p (p)}
          <button type="button" class="fr-panel" onclick={() => onganti(p)}>Hitung dengan {NAMA_PROFIL[p]}</button>
        {/each}
      </div>
    {/if}
    <Alert variant="info" title="Siapa yang bisa ditanya?">
      Pengadilan Agama setempat, penyuluh di KUA, atau dosen ilmu faraid. Bawa data keluarga dan daftar harta yang sudah Anda isi.
    </Alert>
  {/if}
</div>
