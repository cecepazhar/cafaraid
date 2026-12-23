<script lang="ts">
  import type { Langkah, Nilai } from './jenis';
  import { rupiah } from './rupiah';
  let { langkah }: { langkah: Langkah[] } = $props();
  const uang = (n: Nilai | null) => (n?.jenis === 'rupiah' ? n.nilai : null);
  const puncak = $derived(Math.max(1, ...langkah.map((l) => Math.max(uang(l.sebelum) ?? 0, uang(l.sesudah) ?? 0))));
</script>

<ol class="fr-tumpuk">
  {#each langkah as l (l.urutan)}
    {@const akhir = uang(l.sesudah)}
    <li>
      <details class="fr-rinci">
        <summary>
          <span class="fr-baris fr-antara" style="flex:1">
            <span>{l.judul}</span>
            {#if akhir !== null}<span class="fr-nominal">{rupiah(akhir)}</span>{/if}
          </span>
        </summary>
        <p class="fr-samar">{l.kalimat} <span class="fr-kecil">({l.id_aturan})</span></p>
      </details>
      {#if akhir !== null}
        <div class="fr-batang" aria-hidden="true"><div style:width={`${(akhir / puncak) * 100}%`}></div></div>
      {/if}
    </li>
  {/each}
</ol>
