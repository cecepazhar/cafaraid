<script lang="ts">
  import { NAMA_PROFIL, type Perbandingan } from './jenis';
  let { banding }: { banding: Perbandingan } = $props();
</script>

<div class="fr-tumpuk">
  {#each banding.penyebab as p, i (i)}<p>{p}</p>{/each}
  {#if banding.penyebab.length === 0}<p>Kelima rujukan menghasilkan bagian yang sama untuk keluarga ini.</p>{/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="fr-tabel" role="region" aria-label="Perbandingan rujukan" tabindex="0">
    <table>
      <thead>
        <tr>
          <th scope="col">Ahli waris</th>
          {#each banding.hasil as h (h.profil)}<th scope="col">{NAMA_PROFIL[h.profil]}</th>{/each}
        </tr>
      </thead>
      <tbody>
        {#each banding.baris as b (b.kode)}
          <tr>
            <th scope="row">{b.nama}</th>
            {#each b.sel as s (s.profil)}
              <td class:fr-beda={s.berbeda}>{s.teks}{#if s.berbeda}<br /><span class="fr-kecil">≠ berbeda</span>{/if}</td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</div>
