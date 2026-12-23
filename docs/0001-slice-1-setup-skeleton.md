# 0001 - Slice 1: Setup & Skeleton API

## Konteks

Inisialisasi proyek open source `ptn_rest_api` (monolith, Rust) untuk API estimasi peluang masuk PTN berbasis data rujukan historis.

Keputusan awal (hasil diskusi):
- Tanpa ML; kalkulasi transparan berdasarkan data rujukan.
- Tanpa penyimpanan riwayat prediksi (stateless untuk prediksi).
- Input utama: `nilai_rapor`; `nilai_tka` opsional sebagai indikator konsistensi/validator.
- Data rujukan manual (JSON), istilah netral `nilai_rujukan` (bukan jaminan/batas resmi).
- Default rujukan: tahun terbaru.
- Lisensi: MIT, README Bahasa Indonesia.

## Perubahan

- Rename package menjadi `ptn_rest_api`.
- Setup dependensi utama: Axum, Tokio, Serde, utoipa (Swagger), tracing, tower-http, tower_governor.
- Struktur modul monolith:
  - `src/routes/` (HTTP handler)
  - `src/services/` (logika bisnis)
  - `src/models/` (DTO/entity)
  - `src/db/` (akses data/seed)
- Endpoint awal:
  - `GET /ptn/health`
  - Swagger UI: `/docs`
- Konsep rate limiting per IP (konfigurasi via env).
- CORS permissive (agar API bisa diakses dari frontend/browser).
- Error handling JSON konsisten (`code`, `message`).
- `.env.example`, `.gitignore` diperbarui.
- Dokumen proyek: `README.md`, `CONTRIBUTING.md`, `LICENSE`.
- Workflow issue-driven: template issue GitHub (bug, feature, data).
- CI GitHub Actions: format check, clippy (SAST/lint), test, dependency audit (SCA/cargo-audit).
- Folder `docs/` untuk dokumentasi setiap perubahan.

## Dampak

- API baru tersedia (health check + docs).
- Belum ada endpoint prediksi/data rujukan (akan dikerjakan di slice berikutnya).

## Cara verifikasi

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Lalu buka:
- `http://localhost:8080/ptn/health`
- `http://localhost:8080/docs`

## Catatan keamanan / kualitas

- Rate limiting aktif (default 2 req/detik, burst 30 per IP) untuk mitigasi abuse dasar.
- Detail error internal tidak dibocorkan ke klien.
- CI menyertakan clippy (`-D warnings`) sebagai SAST/lint dasar dan `cargo audit` untuk audit dependency.
- DAST (dynamic scanning) belum diterapkan pada slice ini; dapat ditambahkan saat endpoint sudah lebih lengkap.

## Catatan data

- Belum ada skema DB/seed final. Slice berikutnya akan menambahkan constraint anti-duplikasi (unique) untuk data PTN/prodi/rujukan.
