# 0003 - Fix Rate Limit Key Extraction (ConnectInfo)

## Konteks

Endpoint (termasuk `/api-docs/openapi.json`) mengembalikan `500 Internal Server Error` dengan pesan `Unable To Extract Key!`.

## Penyebab

`tower_governor` (PeerIpKeyExtractor) membutuhkan informasi IP peer dari request. Server sebelumnya dijalankan dengan `axum::serve(listener, app)` tanpa `ConnectInfo`, sehingga key extractor gagal.

## Perubahan

- `src/main.rs`: gunakan `into_make_service_with_connect_info::<SocketAddr>()` saat `axum::serve`.

## Dampak

- Rate limiting per IP dapat bekerja dengan benar.
- Endpoint tidak lagi gagal dengan 500 akibat key extraction.

## Cara verifikasi

```bash
cargo run
curl -i http://localhost:8080/ptn/health
curl -i http://localhost:8080/api-docs/openapi.json
```

Pastikan server direstart setelah perubahan ini.
