<script lang="ts">
  import type { Penerima } from './jenis';
  import { rupiah } from './rupiah';
  let { penerima: p, berubah = false }: { penerima: Penerima; berubah?: boolean } = $props();
</script>

<article class="fr-panel fr-tumpuk" style="gap:.5rem" data-kode={p.kode}>
  <div class="fr-baris fr-antara">
    <h3>{p.nama} ({p.jumlah} orang)</h3>
    <span class="fr-nominal">{p.pecahan_kelompok} · {p.persen_kelompok}</span>
  </div>
  {#if berubah}<div><span class="fr-lencana">Berubah dari hitungan sebelumnya</span></div>{/if}
  {#if p.rupiah_kelompok !== null}<p class="fr-nominal fr-besar">{rupiah(p.rupiah_kelompok)}</p>{/if}
  <div class="fr-batang" aria-hidden="true"><div style:width={`${p.permil_kelompok / 10}%`}></div></div>
  {#if p.jumlah > 1}
    <p>
      Tiap orang: <span class="fr-nominal">{p.pecahan_per_orang}</span> ({p.persen_per_orang}){#if p.rupiah_per_orang !== null},
        <span class="fr-nominal">{rupiah(p.rupiah_per_orang)}</span>{/if}
    </p>
  {/if}
  <details class="fr-rinci">
    <summary>Kenapa segini?</summary>
    <p>{p.alasan}</p>
    <p class="fr-samar fr-kecil">Aturan: {p.id_aturan.join(', ')}</p>
  </details>
</article>
