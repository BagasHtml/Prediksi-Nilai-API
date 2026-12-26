# 0005 - Slice 3: Data Multi-Jalur (SNBP & SNBT)

## Konteks

Project awalnya hanya untuk SNBP. Scope diperluas agar data rujukan mencakup SNBP dan SNBT dengan metrik yang berbeda per jalur. Jalur Mandiri tidak dimasukkan.

## Perubahan

- Skema `rujukan` diubah menjadi per `(prodi_id, jalur, tahun)` dengan kolom `sumber` dan `catatan`, ditambah tabel `rujukan_metrik (rujukan_id, metrik, nilai)`.
- Kolom `jalur` dibatasi `snbp` atau `snbt`.
- Validasi metrik per jalur & tahun di `services/metrik.rs`:
  - `snbp`: `rata_rata_rapor` (0-100)
  - `snbt` tahun <= 2026: `skor_total`, `pu`, `ppu`, `pbm`, `pk`, `literasi_bahasa_indonesia`, `literasi_bahasa_inggris`, `penalaran_matematika`
  - `snbt` tahun >= 2027: `literasi_ilmu_pengetahuan` menggantikan `literasi_bahasa_indonesia` (Permendiktisaintek No. 3 Tahun 2026)
  - Rentang SNBT 0-1200 hanya batas sanity check; SNPMB tidak menerbitkan rentang skor resmi.
- `GET /ptn/{id}/prodi` kini mengembalikan `rujukan` per jalur (tahun terbaru per prodi-jalur) beserta `metrik`, `sumber`, `catatan`; bisa difilter dengan `?jalur=snbp|snbt`.
- DB dengan skema lama (`rujukan.nilai_rujukan`) akan dibuat ulang agar sesuai skema baru; isi DB berasal dari `data/seed.json` yang dimuat ulang saat startup.
- Seed JSON berubah bentuk: setiap rujukan punya `jalur`, `sumber`, `catatan` (opsional), dan `metrik` (objek nama -> nilai).
- Perbaikan route: path PTN di router diubah agar sesuai prefix `/ptn` (`GET /ptn`, `GET /ptn/{id}/prodi`; sebelumnya menjadi `/ptn/ptn/...`).

## Dampak

- Breaking untuk klien endpoint `GET /ptn/{id}/prodi` (field `nilai_rujukan`/`tahun_rujukan`/`sumber_rujukan` diganti `rujukan`).
- Seed lama dengan `nilai_rujukan` perlu diubah ke bentuk baru.
- Jalur Mandiri tidak didukung.

## Cara verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Lalu cek:
- `GET /ptn/1/prodi`
- `GET /ptn/1/prodi?jalur=snbt`
- `/docs`

## Catatan keamanan/data

- Metrik atau jalur yang tidak dikenal ditolak saat validasi seed.
- Semua data tetap wajib `sumber` dan tetap berstatus rujukan historis, bukan ambang resmi/passing grade.
- Skor Literasi Ilmu Pengetahuan kategori saintek/soshum untuk SNBT 2027 sementara dicatat di `catatan`.
