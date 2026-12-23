<script lang="ts">
  import { onMount } from 'svelte';
  import { Button } from '@cecepazhar/caui';
  import AirTerjunHarta from './AirTerjunHarta.svelte';
  import PesanTanpaHasil from './PesanTanpaHasil.svelte';
  import { NAMA_PROFIL, type Hasil, type Profil } from './jenis';
  let { hasil, lain, onselesai, onubah, onganti }: {
    hasil: Hasil;
    lain: Profil[];
    onselesai: () => void;
    onubah: () => void;
    onganti: (p: Profil) => void;
  } = $props();

  const pembagian = $derived('pembagian' in hasil ? hasil.pembagian : null);
  const harta = $derived(hasil.langkah.filter((l) => l.tahap === 'harta'));
  const bagian = $derived(hasil.langkah.filter((l) => l.tahap === 'bagian'));
  const orang = $derived(
    pembagian
      ? [
          ...pembagian.penerima.map((p) => ({ kunci: `p${p.kode}`, nama: p.nama, status: 'berhak', alasan: p.alasan })),
          ...pembagian.terhalang.map((t, i) => ({ kunci: `t${i}`, nama: t.nama, status: 'tidak menerima', alasan: t.alasan }))
        ]
      : []
  );
  const total = $derived(harta.length + orang.length + bagian.length);
  let tampil = $state(0);

  // Paces what the engine already computed. The whole reveal never exceeds 6 seconds.
  onMount(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
      tampil = Infinity;
      return;
    }
    const jeda = Math.min(500, 5500 / Math.max(total, 1));
    const t = setInterval(() => {
      tampil += 1;
      if (tampil >= total) clearInterval(t);
    }, jeda);
    return () => clearInterval(t);
  });
</script>

{#if !pembagian}
  <PesanTanpaHasil {hasil} {lain} {onganti} />
  <div class="fr-aksi"><Button size="lg" class="fr-tombol fr-utama" onclick={onubah}>Ubah data</Button></div>
{:else}
  <div class="fr-tumpuk">
    {#if harta.length}
      <section class="fr-panel">
        <h2>Apa yang terjadi pada harta</h2>
        <AirTerjunHarta langkah={harta.slice(0, tampil)} />
      </section>
    {/if}
    {#if tampil > harta.length}
      <section class="fr-panel">
        <h2>Siapa yang berhak menurut {NAMA_PROFIL[hasil.profil]}?</h2>
        <ul>
          {#each orang.slice(0, tampil - harta.length) as o (o.kunci)}
            <li>
              <details class="fr-rinci">
                <summary><span class="fr-baris fr-antara" style="flex:1"><span>{o.nama}</span><span>{o.status === 'berhak' ? '✓' : '–'} {o.status}</span></span></summary>
                <p class="fr-samar">{o.alasan}</p>
              </details>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if tampil > harta.length + orang.length}
      <section class="fr-panel">
        <h2>Menyusun bagian</h2>
        <ol>
          {#each bagian.slice(0, tampil - harta.length - orang.length) as l (l.urutan)}
            <li>
              <details class="fr-rinci">
                <summary>{l.judul}</summary>
                <p class="fr-samar">{l.kalimat} <span class="fr-kecil">({l.id_aturan})</span></p>
              </details>
            </li>
          {/each}
        </ol>
      </section>
    {/if}
  </div>
  <div class="fr-aksi">
    <Button size="lg" class="fr-tombol fr-utama" onclick={onselesai}>{tampil >= total ? 'Lihat hasil' : 'Lewati'}</Button>
  </div>
{/if}
