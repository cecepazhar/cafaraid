<script lang="ts">
  import { Alert } from '@cecepazhar/caui';
  import PilihanTunggal from './PilihanTunggal.svelte';
  import { judul, ringkas } from './judul';
  import type { ButirRencana, IdTanya, Kasus, Profil } from './jenis';
  let { kasus, rencana, onubah, onprofil }: {
    kasus: Kasus;
    rencana: ButirRencana[];
    onubah: (q: IdTanya) => void;
    onprofil: (p: Profil) => void;
  } = $props();
  const KELOMPOK = [['almarhum', 'Almarhum'], ['keluarga', 'Keluarga'], ['harta', 'Harta'], ['kewajiban', 'Kewajiban']] as const;
  const belum = $derived(rencana.filter((r) => r.perlu && r.belum_tahu));
</script>

<div class="fr-tumpuk" data-layar="periksa">
  {#if belum.length}
    <Alert variant="warning" title="Yang belum diketahui">
      <ul>{#each belum as b (b.id)}<li>{b.akibat}</li>{/each}</ul>
    </Alert>
  {/if}
  {#each KELOMPOK as [id, nama] (id)}
    {@const isi = rencana.filter((r) => r.kelompok === id && r.perlu && r.dijawab)}
    {#if isi.length}
      <section class="fr-panel">
        <h2>{nama}</h2>
        <ul>
          {#each isi as r (r.id)}
            <li class="fr-baris fr-antara" style="flex-wrap:nowrap">
              <span><span class="fr-samar fr-kecil">{judul(r.id, kasus)}</span><br />{ringkas(r.id, kasus)}</span>
              <button type="button" class="fr-ubah" aria-label={`Ubah: ${judul(r.id, kasus)}`} onclick={() => onubah(r.id)}>Ubah</button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {/each}
  <PilihanTunggal
    judul="Rujukan yang dipakai"
    pilihan={[
      { nilai: 'khi', label: 'KHI (dipakai Pengadilan Agama)' },
      { nilai: 'syafii', label: "Mazhab Syafi'i" },
      { nilai: 'hanafi', label: 'Mazhab Hanafi' },
      { nilai: 'maliki', label: 'Mazhab Maliki' },
      { nilai: 'hanbali', label: 'Mazhab Hanbali' }
    ]}
    nilai={kasus.profil}
    onpilih={(p) => onprofil(p as Profil)}
  />
  <p class="fr-samar">Anda bisa membandingkan semuanya nanti.</p>
</div>
