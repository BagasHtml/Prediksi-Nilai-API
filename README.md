# PTN REST API

REST API open source untuk membantu **estimasi peluang masuk Perguruan Tinggi Negeri (PTN)** berdasarkan perbandingan nilai pengguna dengan **data rujukan historis**.

> **Penting (disclaimer):** Hasil dari API ini adalah **estimasi berbasis data rujukan historis**, bukan hasil resmi seleksi dan **bukan jaminan kelulusan**. Selalu rujuk ke informasi resmi penyelenggara/pihak kampus.

## Tujuan

- Menyediakan API yang transparan untuk menghitung skor peluang berdasarkan data rujukan.
- Memudahkan kontribusi data rujukan PTN/prodi secara terbuka (format JSON).
- Menjaga kualitas proyek dengan workflow issue-driven, CI, dan praktik keamanan dasar.

## Prinsip perhitungan

- **Bukan ML**: perhitungan bersifat deterministik dan dapat diaudit.
- **Jalur**: SNBP dan SNBT (Mandiri tidak termasuk).
- **Metrik per jalur**:
  - SNBP: `rata_rata_rapor` (0-100)
  - SNBT: `skor_total` dan subtes (`pu`, `ppu`, `pbm`, `pk`, `literasi_bahasa_inggris`, `penalaran_matematika`, serta `literasi_bahasa_indonesia` s.d. 2026 atau `literasi_ilmu_pengetahuan` mulai 2027)
- **Nilai rujukan**: skor acuan historis per prodi-jalur (bukan batas resmi/passing grade). Jika ada beberapa tahun, sistem memakai **tahun terbaru** per jalur.
- Respons menyertakan `tahun`, `sumber`, dan `catatan` rujukan.

## Status

Project sedang dikembangkan bertahap.

Tersedia saat ini:
- `GET /ptn/health`
- `GET /ptn` (daftar PTN)
- `GET /ptn/{id}/prodi` (daftar prodi + rujukan terbaru per jalur, opsional `?jalur=snbp|snbt`)

Belum tersedia:
- Endpoint prediksi (`/ptn/predict`) — slice berikutnya.

## Teknologi

- Rust (monolith)
- Axum + Tokio
- SQLx (SQLite) untuk data rujukan
- utoipa + Swagger UI (dokumentasi OpenAPI)
- Rate limiting (per IP)

## Menjalankan secara lokal

### Prasyarat

- Rust toolchain (stable)

### Langkah

1. Salin env contoh:

   ```bash
   cp .env.example .env
   ```

2. Jalankan server:

   ```bash
   cargo run
   ```

3. Cek health:

   - `GET http://localhost:8080/ptn/health`
   - Swagger UI: `http://localhost:8080/docs`

## Konfigurasi (.env)

Lihat `.env.example`:

- `HOST` (default `0.0.0.0`)
- `PORT` (default `8080`)
- `DATABASE_URL` (default `sqlite:./data/ptn.db?mode=rwc`)
- `RATE_LIMIT_PER_SECOND` (default `2`)
- `RATE_LIMIT_BURST` (default `30`)

## Struktur proyek

```text
src/
  main.rs        # bootstrap server
  app.rs         # router + middleware + swagger
  config.rs      # konfigurasi env
  error.rs       # format error JSON
  routes/        # handler HTTP
  services/      # logika kalkulasi (pure)
  models/        # DTO/entity
  db/            # koneksi DB, load seed
data/
  seed.json      # data rujukan (kontribusi manual)
docs/            # dokumentasi perubahan (per slice/issue)
```

## Kontribusi

Kontribusi sangat terbuka (kode maupun data rujukan). Baca [CONTRIBUTING.md](CONTRIBUTING.md).

Ringkas:
- Gunakan workflow **issue-driven**: buat/ambil issue dulu sebelum perubahan.
- Setiap perubahan menyertakan dokumen di folder `docs/`.
- Pastikan lolos `cargo fmt`, `cargo clippy`, dan `cargo test`.

## Keamanan & kualitas

- Validasi input dan respons error konsisten.
- Rate limiting untuk mengurangi penyalahgunaan.
- Constraint data untuk mencegah duplikasi data rujukan.
- CI menjalankan pengecekan format, lint (SAST dasar via clippy), test, dan audit dependency.

Laporkan isu keamanan melalui issue dengan label `security` (tanpa mengekspos detail eksploit sensitif secara publik bila berisiko).

## Lisensi

[MIT](LICENSE)
