# Konverter Satuan

Aplikasi CLI sederhana berbahasa Indonesia untuk mengonversi satuan
sehari-hari. Dibuat dengan Rust, tanpa dependensi eksternal
(standard library saja).

## Satuan yang didukung

- **Panjang**: mm, cm, m, km, inci, kaki, yard, mil
- **Berat**: mg, g, ons, kg, kuintal, ton, pon
- **Volume**: ml, l, galon
- **Waktu**: detik, menit, jam, hari, minggu
- **Suhu**: celsius, fahrenheit, kelvin

Nama panjang juga diterima, misalnya `meter`, `kilogram`, `liter`,
dan angka desimal boleh memakai koma (`2,5`).

## Cara pakai

Butuh Rust terpasang (https://rustup.rs), lalu:

```bash
cargo build --release
./target/release/konverter-satuan 100 cm m
./target/release/konverter-satuan 2,5 kg gram
./target/release/konverter-satuan 36 celsius fahrenheit
./target/release/konverter-satuan daftar
```

Contoh keluaran:

```text
100 cm = 1 m
2.5 kg = 2500 g
36 celsius = 96.8 fahrenheit
```

Konversi antar kategori yang berbeda (misalnya kg ke m) akan ditolak
dengan pesan error yang jelas.

## Tes

```bash
cargo test
```

## Lisensi

MIT

## Versi Android

Konverter Satuan juga tersedia sebagai aplikasi Android. Unduh APK dari [GitHub Releases](https://github.com/indonlol123/konverter-satuan/releases/latest), lalu pasang berkas `konverter-satuan-v1.0.0.apk`. Kode sumber Android dan cara build ulang ada di folder [`android/`](android/).
