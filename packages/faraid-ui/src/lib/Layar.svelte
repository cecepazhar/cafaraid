<script lang="ts">
  // One question per screen. Which fields appear comes from the engine (`tanya.kolom`).
  import { Alert } from '@cecepazhar/caui';
  import InputRupiah from './InputRupiah.svelte';
  import PenghitungOrang from './PenghitungOrang.svelte';
  import PilihanTunggal from './PilihanTunggal.svelte';
  import {
    NAMA_KODE, URUTAN_KODE, aturJenis, aturJumlah, aturKeluar, hapusSebab, jumlah, jumlahKeluar, kosongkanKeadaan, sebutan, tandai
  } from './jawaban';
  import type { JenisPerbuatan, Kasus, Kode, RingkasanHarta, Sebab, Tanya } from './jenis';
  import { rupiah } from './rupiah';

  let { kasus, tanya, ringkasan, onubah, periksa = $bindable() }: {
    kasus: Kasus;
    tanya: Tanya;
    ringkasan: RingkasanHarta | null;
    /** Called after every change, so it is saved at once. */
    onubah: () => void;
    /** Returns what is still missing on this screen, or null. */
    periksa: () => string | null;
  } = $props();

  const s = $derived(sebutan(kasus));
  const ada = (k: string) => tanya.kolom.includes(k);
  const JENIS_ASET = [
    ['rumah', 'Rumah'], ['tanah', 'Tanah'], ['kendaraan', 'Kendaraan'], ['tabungan', 'Tabungan dan uang tunai'],
    ['emas', 'Emas dan perhiasan'], ['usaha', 'Usaha'], ['lainnya', 'Lainnya']
  ] as const;

  let rusak = $state<Record<string, boolean>>({});
  function tulis(ubah: () => void) {
    ubah();
    onubah();
  }
  const orang = (k: Kode, n: number) => tulis(() => aturJumlah(kasus, k, n));
  const yaTidak = [{ nilai: true, label: 'Masih hidup' }, { nilai: false, label: 'Sudah wafat' }];
  const hidup = (k: Kode) => (kasus.ahli[k] === undefined ? null : jumlah(kasus, k) > 0);

  const nilaiAset = (jenis: string) => kasus.harta.pribadi.filter((a) => a.jenis === jenis).reduce((a, b) => a + b.nilai, 0);
  function aturAset(jenis: string, nilai: number) {
    tulis(() => {
      const lain = kasus.harta.pribadi.filter((a) => a.jenis !== jenis);
      kasus.harta.pribadi = nilai > 0 ? [...lain, { jenis, nilai }] : lain;
    });
  }

  // B8 -----------------------------------------------------------------------------------------
  const KEADAAN: [string, string][] = [
    ['janin', 'Ada yang sedang hamil (calon ahli waris)'],
    ['orang_hilang', 'Ada ahli waris yang tidak diketahui keberadaannya'],
    ['ahli_waris_wafat_kemudian', 'Ada ahli waris yang wafat setelah beliau'],
    ['wafat_bersamaan', 'Ada keluarga yang wafat bersamaan'],
    ['masa_iddah', 'Pasangan sedang dalam masa cerai'],
    ['talak_saat_sakit', 'Perceraian terjadi saat beliau sakit keras'],
    ['anak_angkat', 'Ada anak angkat'],
    ['anak_luar_kawin', 'Ada anak di luar perkawinan'],
    ['khuntsa', 'Ada ahli waris yang jenis kelaminnya belum jelas'],
    ['cicit', 'Ada cicit dari garis laki-laki'],
    ['buyut', 'Ada kakek buyut atau nenek buyut'],
    ['laki_laki_pihak_ayah', 'Ada keponakan, paman, atau sepupu laki-laki dari pihak ayah'],
    ['kerabat_jauh', 'Ada kerabat lain yang lebih jauh']
  ];
  type Bendera = Record<string, boolean>;
  const bendera = $derived({ ...kasus.keadaan, ...kasus.kerabat_lain } as unknown as Bendera);
  function aturBendera(k: string, v: boolean) {
    tulis(() => {
      tidakAda = false;
      const tujuan = (k in kasus.keadaan ? kasus.keadaan : kasus.kerabat_lain) as unknown as Bendera;
      tujuan[k] = v;
    });
  }
  const punya = (j: Sebab['jenis']) => kasus.dikeluarkan.some((d) => d.sebab.jenis === j);
  let bukaAgama = $state(punya('bukan_muslim'));
  let bukaPidana = $state(punya('perbuatan'));
  let tidakAda = $state(kasus.dijawab.includes('B8') && !kasus.belum_tahu.includes('B8') && !adaKeadaan());
  function adaKeadaan() {
    const { cucu_dari_anak_perempuan: _, ...lain } = kasus.kerabat_lain;
    return Object.values(kasus.keadaan).some(Boolean) || Object.values(lain).some(Boolean) || punya('bukan_muslim') || punya('perbuatan');
  }
  const awalPidana = kasus.dikeluarkan.find((d) => d.sebab.jenis === 'perbuatan')?.sebab;
  let perbuatan = $state<JenisPerbuatan | null>(awalPidana?.jenis === 'perbuatan' ? awalPidana.perbuatan : null);
  let putusan = $state<boolean | null>(awalPidana?.jenis === 'perbuatan' ? awalPidana.putusan_tetap : null);
  const hadir = $derived(URUTAN_KODE.filter((k) => jumlah(kasus, k) > 0));
  const sisaOrang = (k: Kode, j: Sebab['jenis']) =>
    jumlah(kasus, k) - kasus.dikeluarkan.filter((d) => d.kode === k && d.sebab.jenis !== j).reduce((a, d) => a + d.jumlah, 0);
  const sebabPidana = (): Sebab => ({ jenis: 'perbuatan', perbuatan: perbuatan ?? 'lain', putusan_tetap: putusan ?? false });
  function aturPidana() {
    tulis(() => {
      for (const k of hadir) {
        const n = jumlahKeluar(kasus, k, 'perbuatan');
        if (n) aturKeluar(kasus, k, sebabPidana(), n);
      }
    });
  }

  const totalWasiat = $derived(kasus.harta.wasiat.reduce((a, w) => a + w.jumlah, 0));
  const perluSetuju = $derived(
    kasus.harta.wasiat.some((w) => w.ke_ahli_waris && w.jumlah > 0) || (ringkasan !== null && totalWasiat > ringkasan.batas_wasiat)
  );

  periksa = () => {
    if (Object.values(rusak).some(Boolean)) return 'Ada nominal yang belum terbaca.';
    switch (tanya.id) {
      case 'A1': return kasus.pewaris.jenis ? null : 'Pilih laki-laki atau perempuan.';
      case 'A2': return kasus.pewaris.muslim === null ? 'Pilih ya atau tidak.' : null;
      case 'A3': return kasus.pewaris.tanggal_wafat ? null : 'Isi tanggalnya, atau pilih "Belum tahu".';
      case 'B1': return kasus.ahli.H === undefined && kasus.ahli.W === undefined ? 'Pilih salah satu.' : null;
      case 'B2': return hidup('F') === null || hidup('M') === null ? 'Jawab untuk ayah dan ibu.' : null;
      case 'B6':
        return tanya.kolom.some((k) => hidup(k as Kode) === null) ? 'Jawab untuk setiap orang.' : null;
      case 'B8':
        if (bukaAgama && !punya('bukan_muslim')) return 'Pilih siapa yang bukan Muslim.';
        if (bukaPidana && (!punya('perbuatan') || perbuatan === null || putusan === null)) return 'Lengkapi data putusan pidana.';
        return adaKeadaan() || tidakAda ? null : 'Pilih yang sesuai, atau "Tidak ada".';
      default: return null;
    }
  };
</script>

{#snippet hitung(kode: Kode[])}
  {#each kode as k (k)}
    <PenghitungOrang label={NAMA_KODE[k]} nilai={jumlah(kasus, k)} maksimum={100} onubah={(n) => orang(k, n)} />
  {/each}
{/snippet}

{#snippet centang(label: string, nilai: boolean, ubah: (v: boolean) => void)}
  <label>
    <input type="checkbox" checked={nilai} onchange={(e) => ubah(e.currentTarget.checked)} />
    <span>{label}</span>
  </label>
{/snippet}

{#snippet uang(kunci: string, label: string, nilai: number, ubah: (n: number) => void, keterangan = '')}
  <InputRupiah {label} {nilai} {keterangan} onubah={(n) => tulis(() => ubah(n))} bind:sah={() => !rusak[kunci], (v) => (rusak[kunci] = !v)} />
{/snippet}

<div class="fr-tumpuk" data-layar={tanya.id}>
  {#if tanya.id === 'A1'}
    <PilihanTunggal
      judul="Siapa yang wafat?" sembunyiJudul
      pilihan={[{ nilai: 'laki_laki', label: 'Laki-laki' }, { nilai: 'perempuan', label: 'Perempuan' }]}
      nilai={kasus.pewaris.jenis}
      onpilih={(n) => tulis(() => aturJenis(kasus, n as 'laki_laki' | 'perempuan'))}
    />
    <div class="fr-isian">
      <label for="fr-nama">Nama panggilan (boleh dikosongkan)</label>
      <input id="fr-nama" autocomplete="off" maxlength="60" value={kasus.pewaris.nama} oninput={(e) => tulis(() => (kasus.pewaris.nama = e.currentTarget.value))} />
    </div>
  {:else if tanya.id === 'A2'}
    <PilihanTunggal judul="Agama Islam" sembunyiJudul pilihan={[{ nilai: true, label: 'Ya' }, { nilai: false, label: 'Tidak' }]} nilai={kasus.pewaris.muslim} onpilih={(n) => tulis(() => (kasus.pewaris.muslim = n))} />
  {:else if tanya.id === 'A3'}
    <div class="fr-isian">
      <label for="fr-tanggal">Tanggal wafat</label>
      <input id="fr-tanggal" type="date" value={kasus.pewaris.tanggal_wafat ?? ''} onchange={(e) => tulis(() => (kasus.pewaris.tanggal_wafat = e.currentTarget.value || null))} />
    </div>
  {:else if tanya.id === 'B1'}
    {#if kasus.pewaris.jenis === 'perempuan'}
      <PilihanTunggal judul="Suami" sembunyiJudul pilihan={[{ nilai: true, label: 'Ya, suami masih hidup' }, { nilai: false, label: 'Tidak ada suami saat wafat' }]} nilai={hidup('H')} onpilih={(n) => orang('H', n ? 1 : 0)} />
    {:else}
      <PilihanTunggal judul="Istri" sembunyiJudul pilihan={[{ nilai: 'ya', label: 'Ya, istri masih hidup' }, { nilai: 'tidak', label: 'Tidak ada istri saat wafat' }]} nilai={hidup('W') === null ? null : hidup('W') ? 'ya' : 'tidak'} onpilih={(n) => orang('W', n === 'ya' ? 1 : 0)} />
      {#if hidup('W')}<PenghitungOrang label="Jumlah istri" nilai={jumlah(kasus, 'W')} maksimum={4} onubah={(n) => orang('W', n)} />{/if}
    {/if}
  {:else if tanya.id === 'B2'}
    <PilihanTunggal samping judul="Ayah" pilihan={yaTidak} nilai={hidup('F')} onpilih={(n) => orang('F', n ? 1 : 0)} />
    <PilihanTunggal samping judul="Ibu" pilihan={yaTidak} nilai={hidup('M')} onpilih={(n) => orang('M', n ? 1 : 0)} />
  {:else if tanya.id === 'B3'}
    {@render hitung(['S', 'D'])}
  {:else if tanya.id === 'B4'}
    <p class="fr-samar">Isi jumlah cucu yang masih hidup dari anak yang wafat lebih dulu. Bila tidak ada, biarkan nol.</p>
    {@render hitung(['SS', 'SD'])}
    <PenghitungOrang label="Cucu dari anak perempuan" nilai={kasus.kerabat_lain.cucu_dari_anak_perempuan} maksimum={100} onubah={(n) => tulis(() => (kasus.kerabat_lain.cucu_dari_anak_perempuan = n))} />
  {:else if tanya.id === 'B5'}
    <p class="fr-samar">Kandung: seayah dan seibu. Seayah: ibunya berbeda. Seibu: ayahnya berbeda.</p>
    {@render hitung(['FB', 'FS', 'CB', 'CS', 'U'])}
  {:else if tanya.id === 'B6'}
    {#each tanya.kolom as k (k)}
      <PilihanTunggal samping judul={NAMA_KODE[k as Kode]} pilihan={yaTidak} nilai={hidup(k as Kode)} onpilih={(n) => orang(k as Kode, n ? 1 : 0)} />
    {/each}
  {:else if tanya.id === 'B7'}
    <p class="fr-samar">Hanya kerabat laki-laki yang terhubung lewat garis ayah.</p>
    {@render hitung(['NB', 'NA', 'PB', 'PA', 'QB', 'QA'])}
    <div class="fr-pilihan">{@render centang('Ada kerabat lain yang lebih jauh', kasus.kerabat_lain.kerabat_jauh, (v) => tulis(() => (kasus.kerabat_lain.kerabat_jauh = v)))}</div>
  {:else if tanya.id === 'B8'}
    <fieldset class="fr-pilihan">
      <legend>Pilih semua yang sesuai</legend>
      {#each KEADAAN as [k, label] (k)}
        {#if ada(k) && (k !== 'masa_iddah' || jumlah(kasus, 'H') + jumlah(kasus, 'W') > 0 || bendera[k])}{@render centang(label, bendera[k] ?? false, (v) => aturBendera(k, v))}{/if}
      {/each}
      {@render centang('Ada ahli waris yang bukan Muslim', bukaAgama, (v) => { bukaAgama = v; tidakAda = false; if (!v) tulis(() => hapusSebab(kasus, 'bukan_muslim')); })}
      {#if bukaAgama}
        <div class="fr-panel fr-tumpuk" role="group" aria-label="Siapa yang bukan Muslim?">
          {#each hadir as k (k)}<PenghitungOrang label={`${NAMA_KODE[k]} yang bukan Muslim`} nilai={jumlahKeluar(kasus, k, 'bukan_muslim')} maksimum={sisaOrang(k, 'bukan_muslim')} onubah={(n) => tulis(() => aturKeluar(kasus, k, { jenis: 'bukan_muslim' }, n))} />{/each}
        </div>
      {/if}
      {@render centang('Ada ahli waris yang terkait perkara pidana atas wafatnya beliau', bukaPidana, (v) => { bukaPidana = v; tidakAda = false; if (!v) tulis(() => hapusSebab(kasus, 'perbuatan')); })}
      {#if bukaPidana}
        <div class="fr-panel fr-tumpuk" role="group" aria-label="Perkara pidana">
          {#each hadir as k (k)}<PenghitungOrang label={`${NAMA_KODE[k]} yang terkait`} nilai={jumlahKeluar(kasus, k, 'perbuatan')} maksimum={sisaOrang(k, 'perbuatan')} onubah={(n) => tulis(() => aturKeluar(kasus, k, sebabPidana(), n))} />{/each}
          <PilihanTunggal judul="Perbuatannya" pilihan={[{ nilai: 'pembunuhan_sengaja', label: 'Pembunuhan dengan sengaja' }, { nilai: 'pembunuhan_tidak_sengaja', label: 'Menyebabkan wafat tanpa sengaja' }, { nilai: 'lain', label: 'Percobaan, penganiayaan berat, atau fitnah' }]} nilai={perbuatan} onpilih={(n) => { perbuatan = n as JenisPerbuatan; aturPidana(); }} />
          <PilihanTunggal judul="Apakah sudah ada putusan hakim yang tetap?" pilihan={[{ nilai: true, label: 'Sudah' }, { nilai: false, label: 'Belum' }]} nilai={putusan} onpilih={(n) => { putusan = n; aturPidana(); }} />
        </div>
      {/if}
      {@render centang('Tidak ada', tidakAda, (v) => { if (v) { bukaAgama = false; bukaPidana = false; tulis(() => { kosongkanKeadaan(kasus); tandai(kasus, 'B8', false); }); } else tulis(() => (kasus.dijawab = kasus.dijawab.filter((q) => q !== 'B8'))); tidakAda = v; })}
    </fieldset>
  {:else if tanya.id === 'C1'}
    <p class="fr-samar">Isi perkiraan nilainya. Harta bersama pasangan ditanyakan di layar berikutnya.</p>
    {#each JENIS_ASET as [j, label] (j)}{@render uang(`aset-${j}`, label, nilaiAset(j), (n) => aturAset(j, n))}{/each}
  {:else if tanya.id === 'C2'}
    <p>Separuhnya milik {kasus.pewaris.jenis === 'perempuan' ? 'suami' : 'istri'}, bukan warisan.</p>
    {#each { length: Math.max(1, jumlah(kasus, 'H') + jumlah(kasus, 'W')) }, i (i)}
      {@render uang(`bersama-${i}`, jumlah(kasus, 'W') > 1 ? `Harta bersama dengan istri ke-${i + 1}` : 'Nilai seluruh harta bersama', kasus.harta.bersama[i] ?? 0, (n) => {
        const b = [...kasus.harta.bersama];
        while (b.length <= i) b.push(0);
        b[i] = n;
        kasus.harta.bersama = b;
      })}
    {/each}
  {:else if tanya.id === 'C3'}
    <p>Barang titipan dan pinjaman dikembalikan kepada pemiliknya, jadi tidak ikut dibagi.</p>
    {@render uang('titipan', 'Nilai barang titipan atau pinjaman', kasus.harta.titipan, (n) => (kasus.harta.titipan = n), 'Kosongkan bila tidak ada.')}
  {:else if tanya.id === 'C4'}
    {@render uang('tertagih', 'Kemungkinan besar kembali', kasus.harta.piutang_tertagih, (n) => (kasus.harta.piutang_tertagih = n), 'Ikut dihitung sebagai harta.')}
    {@render uang('ragu', 'Diragukan kembali', kasus.harta.piutang_ragu, (n) => (kasus.harta.piutang_ragu = n), 'Belum dihitung sampai benar-benar diterima.')}
  {:else if tanya.id === 'D1'}
    {@render uang('sakit', 'Biaya pengobatan yang belum dibayar', kasus.harta.biaya_sakit, (n) => (kasus.harta.biaya_sakit = n), 'Kosongkan bila tidak ada.')}
    {@render uang('jenazah', 'Biaya pemakaman', kasus.harta.biaya_jenazah, (n) => (kasus.harta.biaya_jenazah = n), 'Kosongkan bila tidak ada.')}
  {:else if tanya.id === 'D2'}
    {#if kasus.harta.hutang.length === 0}<p class="fr-samar">Belum ada hutang yang dicatat. Bila memang tidak ada, langsung lanjut.</p>{/if}
    {#each kasus.harta.hutang as h, i (i)}
      <div class="fr-panel fr-tumpuk">
        <div class="fr-isian">
          <label for={`fr-kepada-${i}`}>Hutang kepada</label>
          <input id={`fr-kepada-${i}`} autocomplete="off" value={h.kepada} oninput={(e) => tulis(() => (h.kepada = e.currentTarget.value))} />
        </div>
        {@render uang(`hutang-${i}`, 'Jumlah hutang', h.jumlah, (n) => (h.jumlah = n))}
        <button type="button" class="fr-panel" onclick={() => tulis(() => { rusak = {}; kasus.harta.hutang = kasus.harta.hutang.filter((_, x) => x !== i); })}>Hapus hutang ini</button>
      </div>
    {/each}
    <button type="button" class="fr-panel" onclick={() => tulis(() => (kasus.harta.hutang = [...kasus.harta.hutang, { kepada: '', jumlah: 0 }]))}>+ Tambah hutang</button>
  {:else if tanya.id === 'D3'}
    <p>Wasiat dijalankan paling banyak sepertiga dari harta setelah kewajiban{#if ringkasan}, yaitu <strong class="fr-nominal">{rupiah(ringkasan.batas_wasiat)}</strong>{/if}.</p>
    {#each kasus.harta.wasiat as w, i (i)}
      <div class="fr-panel fr-tumpuk">
        <div class="fr-isian">
          <label for={`fr-wasiat-${i}`}>Wasiat kepada</label>
          <input id={`fr-wasiat-${i}`} autocomplete="off" value={w.penerima} oninput={(e) => tulis(() => (w.penerima = e.currentTarget.value))} />
        </div>
        {@render uang(`wasiat-${i}`, 'Jumlah wasiat', w.jumlah, (n) => (w.jumlah = n))}
        <div class="fr-pilihan">{@render centang('Penerimanya termasuk ahli waris', w.ke_ahli_waris, (v) => tulis(() => (w.ke_ahli_waris = v)))}</div>
        <button type="button" class="fr-panel" onclick={() => tulis(() => { rusak = {}; kasus.harta.wasiat = kasus.harta.wasiat.filter((_, x) => x !== i); })}>Hapus wasiat ini</button>
      </div>
    {/each}
    <button type="button" class="fr-panel" onclick={() => tulis(() => (kasus.harta.wasiat = [...kasus.harta.wasiat, { penerima: '', jumlah: 0, ke_ahli_waris: false }]))}>+ Tambah wasiat</button>
    {#if perluSetuju}
      <Alert variant="info" title="Wasiat ini memerlukan persetujuan ahli waris">Ini wajar terjadi. Tanpa persetujuan, wasiat tetap dijalankan sampai batas yang diperbolehkan.</Alert>
      <PilihanTunggal samping judul="Apakah semua ahli waris setuju?" pilihan={[{ nilai: true, label: 'Ya, semua setuju' }, { nilai: false, label: 'Belum' }]} nilai={kasus.harta.semua_setuju} onpilih={(n) => tulis(() => (kasus.harta.semua_setuju = n))} />
    {/if}
  {/if}
  <span class="fr-tersembunyi" data-uji="sebutan">{s}</span>
</div>
