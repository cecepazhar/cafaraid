<script lang="ts">
  import { NAMA_KODE, jumlah, sebutan } from './jawaban';
  import type { Kasus, Kode } from './jenis';
  let { kasus }: { kasus: Kasus } = $props();
  const generasi: Kode[][] = [
    ['GF', 'GMp', 'GMm'],
    ['F', 'M', 'PB', 'PA'],
    ['H', 'W', 'FB', 'FS', 'CB', 'CS', 'U', 'QB', 'QA'],
    ['S', 'D', 'NB', 'NA'],
    ['SS', 'SD']
  ];
  const isi = $derived(generasi.map((g) => g.filter((k) => jumlah(kasus, k) > 0)));
</script>

<section class="fr-panel" aria-label="Pohon keluarga">
  <h2>Keluarga</h2>
  <div class="fr-pohon">
    {#each isi as baris, i (i)}
      {#if baris.length || i === 2}
        <div class="fr-generasi">
          {#if i === 2}<span class="fr-simpul fr-pusat">{sebutan(kasus)}</span>{/if}
          {#each baris as k (k)}
            <span class="fr-simpul">{NAMA_KODE[k]}{jumlah(kasus, k) > 1 ? ` × ${jumlah(kasus, k)}` : ''}</span>
          {/each}
        </div>
      {/if}
    {/each}
  </div>
</section>
