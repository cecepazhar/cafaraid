<script lang="ts" generics="T extends string | boolean">
  import { uid } from './uid';
  let { judul, pilihan, nilai, onpilih, samping = false, sembunyiJudul = false }: {
    judul: string;
    pilihan: { nilai: T; label: string; keterangan?: string }[];
    nilai: T | null | undefined;
    onpilih: (n: T) => void;
    samping?: boolean;
    sembunyiJudul?: boolean;
  } = $props();
  const nama = uid('pilihan');
</script>

<fieldset class="fr-pilihan" class:fr-samping={samping}>
  <legend class:fr-tersembunyi={sembunyiJudul}>{judul}</legend>
  {#each pilihan as p (p.nilai)}
    <label>
      <input type="radio" name={nama} checked={nilai === p.nilai} onchange={() => onpilih(p.nilai)} />
      <span>
        {p.label}
        {#if p.keterangan}<br /><span class="fr-samar fr-kecil">{p.keterangan}</span>{/if}
      </span>
    </label>
  {/each}
</fieldset>
