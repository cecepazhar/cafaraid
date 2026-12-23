<script lang="ts">
  import { Wizard, pesanGalat } from '$faraid';
  import { mesinWasm } from '$faraid/mesin-wasm';
  import init, * as wasm from '$wasm/faraid_wasm.js';
  import alamat from '$wasm/faraid_wasm_bg.wasm?url';
  import { simpananWeb } from '$lib/simpanan';

  const siap = init({ module_or_path: alamat });
  const mesin = mesinWasm(wasm);
  const simpanan = simpananWeb(wasm, __BATAS_KASUS__);
</script>

{#await siap}
  <p role="status" style="padding:1rem">Memuat…</p>
{:then _}
  <Wizard
    {mesin}
    {simpanan}
    peringatanSimpanan="Kasus tersimpan terenkripsi di browser ini saja. Bila data browser dibersihkan, semua kasus ikut hilang. Buat cadangan dari daftar kasus."
  />
{:catch e}
  <p role="alert" style="padding:1rem">Kalkulator tidak bisa dibuka di browser ini. {pesanGalat(e)}</p>
{/await}
