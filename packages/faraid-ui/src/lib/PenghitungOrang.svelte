<script lang="ts">
  import { uid } from './uid';
  let { label, nilai, maksimum, onubah }: {
    label: string;
    nilai: number;
    maksimum: number;
    onubah: (n: number) => void;
  } = $props();
  const id = uid('orang');

  function dariTeks(e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const n = /^\d+$/.test(el.value.trim()) ? Math.min(Number(el.value), maksimum) : 0;
    el.value = String(n);
    onubah(n);
  }
</script>

<div class="fr-orang">
  <label for={id}>{label}</label>
  <div class="fr-kendali">
    <button type="button" aria-label={`Kurangi ${label}`} disabled={nilai <= 0} onclick={() => onubah(nilai - 1)}>−</button>
    <input {id} inputmode="numeric" autocomplete="off" value={nilai} onchange={dariTeks} onfocus={(e) => e.currentTarget.select()} />
    <button type="button" aria-label={`Tambah ${label}`} disabled={nilai >= maksimum} onclick={() => onubah(nilai + 1)}>+</button>
  </div>
</div>
