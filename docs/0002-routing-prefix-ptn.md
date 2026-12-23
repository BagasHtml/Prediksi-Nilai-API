# 0002 - Perubahan Prefix Routing ke `/ptn`

## Konteks

Permintaan penyesuaian routing: tidak menggunakan versioning path seperti `/api/v1`, cukup gunakan prefix `/ptn`.

## Perubahan

- Prefix endpoint diubah dari `/api/v1` menjadi `/ptn`.
- Contoh: `GET /ptn/health`.
- Anotasi OpenAPI dan README diperbarui agar sesuai.

## Dampak

- Path endpoint berubah (breaking untuk klien yang sudah memanggil `/api/v1/...`).
- Swagger docs tetap di `/docs`.

## Cara verifikasi

```bash
cargo test
cargo run
```

Lalu akses `http://localhost:8080/ptn/health`.
