# Panduan Kontribusi

Terima kasih ingin berkontribusi ke PTN REST API.

## Workflow (Issue-driven)

1. **Mulai dari issue**: cari issue yang sudah ada atau buat issue baru (bug/fitur/data).
2. **Diskusikan ruang lingkup** di issue agar perubahan fokus.
3. **Buat branch** dari `main` dengan nama yang jelas, contoh:
   - `feat/predict-endpoint`
   - `fix/validation-nilai`
   - `data/add-ptn-unpad`
4. **Kerjakan perubahan kecil dan terfokus** (hindari PR besar yang campur banyak hal).
5. **Tambahkan/ubah dokumen** di folder `docs/` untuk setiap perubahan signifikan.
6. **Jalankan pemeriksaan lokal** sebelum PR.
7. **Buka Pull Request** dan tautkan issue (`Closes #...`).

## Setup lokal

```bash
cp .env.example .env
cargo run
```

## Pemeriksaan wajib sebelum PR

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Opsional (disarankan):

```bash
cargo audit
```

## Standar perubahan

- Gunakan arsitektur **monolith** yang rapi per modul (`routes`, `services`, `models`, `db`).
- Logika kalkulasi ditaruh di `services/` sebagai fungsi murni (mudah di-test).
- Jangan hardcode rahasia; gunakan `.env`.
- Respons error harus konsisten (kode + pesan).
- Tambahkan test untuk perilaku baru/perbaikan bug.

## Kontribusi data rujukan

Data rujukan disimpan di `data/seed.json`.

Aturan penting:
- Sertakan `sumber` dan `tahun` yang jelas.
- Jangan memasukkan data duplikat untuk entitas/rujukan yang sama.
- Gunakan istilah netral (`nilai_rujukan` / skor rujukan historis), **bukan** klaim batas resmi/jaminan lolos.
- Pastikan format JSON valid.

Contoh struktur (akan distabilkan di slice data):

```json
{
  "ptn": [{ "id": 1, "nama": "Contoh PTN" }],
  "prodi": [{ "id": 10, "ptn_id": 1, "nama": "Contoh Prodi", "jenjang": "S1" }],
  "rujukan": [
    { "prodi_id": 10, "tahun": 2025, "nilai_rujukan": 85.0, "sumber": "tautan/sumber" }
  ]
}
```

## Dokumentasi perubahan

Setiap perubahan signifikan harus menambah file di `docs/`, misalnya:

- `docs/0002-endpoint-predict.md`

Isi minimal: konteks/issue, perubahan, dampak API, cara uji, catatan keamanan/data.

## Commit message

Gunakan format yang jelas, contoh:

- `feat: tambah endpoint predict`
- `fix: validasi nilai_rapor`
- `docs: tambah dokumentasi slice 1`
- `data: tambah rujukan prodi X`

Jika terkait issue, sertakan nomor issue di deskripsi/PR.

## Pelaporan keamanan

Jika menemukan kerentanan:
- Buat issue dengan label `security`.
- Hindari mempublikasikan detail eksploit yang berbahaya.
- Sertakan langkah reproduksi aman dan dampak yang teramati.
