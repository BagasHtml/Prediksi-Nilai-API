# 0004 - Slice 2: Data DB + Seed + Endpoint PTN

## Konteks

Fokus slice ini: menyiapkan data rujukan (tanpa data dummy) agar API siap dipakai frontend.

## Perubahan

- Menambahkan koneksi SQLite (`sqlx`) dan migrasi tabel:
  - `ptn` (unik: `nama`)
  - `prodi` (unik: kombinasi `ptn_id`, `nama`, `jenjang`; FK ke `ptn`)
  - `rujukan` (unik: kombinasi `prodi_id`, `tahun`; FK ke `prodi`)
- Menambahkan loader `data/seed.json` saat startup:
  - validasi format dan duplikasi in-file
  - validasi relasi (`ptn_id`/`prodi_id` harus ada)
  - validasi nilai (`nilai_rujukan` 0-100, tahun valid, sumber wajib)
  - upsert ke DB (tanpa menyimpan data duplikat)
- Menambahkan endpoint baca data:
  - `GET /ptn`
  - `GET /ptn/{id}/prodi` (menampilkan rujukan terbaru per prodi)
- `data/seed.json` disiapkan sebagai struktur kosong (tanpa data dummy).
- Menambah test untuk validasi duplikat seed dan constraint unik DB.

## Dampak

- API sudah bisa menyajikan data PTN/prodi jika `data/seed.json` diisi data nyata.
- Data duplikat ditolak (baik oleh validasi seed maupun constraint DB).

## Cara verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Lalu cek:
- `GET /ptn`
- `GET /ptn/{id}/prodi`
- `/docs`

## Catatan data

- Tidak ada data dummy. Isi `data/seed.json` dengan data rujukan hasil scrape manual.
- Jika ada beberapa tahun rujukan untuk prodi yang sama, endpoint memakai tahun terbaru.
