# 🆔 IDENTITY GENERATOR (KTP & KK)

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)](LICENSE)

> [!WARNING] > **EDUCATIONAL & TESTING PURPOSES ONLY**
> Tools ini dikembangkan khusus untuk keperluan testing software (software testing) dan pendidikan. Data yang dihasilkan adalah **DUMMY DATA** yang dibuat secara algoritmik/matematis dan **BUKAN** data asli penduduk.
>
> **DILARANG KERAS** menggunakan tools ini untuk tindakan Kriminal, Penipuan, atau Aktivitas Ilegal lainnya. Penyalahgunaan tanggung jawab pengguna sepenuhnya.

## 🔥 Fitur Utama

- **Unlimited Generator**: Menghasilkan NIK & KK secara algoritmik tanpa batas (bukan database statis).
- **Valid Format**: Struktur nomor sesuai dengan standar administrasi (Provinsi, Kota, Tanggal Lahir, dll).
- **Region Support**: Mendukung berbagai kode wilayah (Aceh, Jakarta, Jawa Barat, dll).
- **Bulk Mode**: Generate ribuan data dalam sekali klik untuk kebutuhan stress test.
- **Zero Dependencies**: Binary Rust murni hanya menggunakan `std` library, cepat dan ringan.
- **PHP Legacy**: Versi PHP tersedia di branch [`php`](../../tree/php).

## 🚀 Cara Install & Penggunaan

1.  **Clone Repository**

    ```bash
    git clone https://github.com/fritech2/Ktp-kk2
    cd Ktp-kk2
    ```

2.  **Jalankan Tools**

    ```bash
    cargo run --release
    ```

    Atau build terlebih dahulu lalu jalankan binary-nya:

    ```bash
    cargo build --release
    ./target/release/ktpkk
    ```

3.  **Pilih Menu**
    - `1` : Generate 1 Pasang (Detailed Info)
    - `2` : Generate Banyak (Bulk/Massal)

## 📋 Struktur Data

Data yang dihasilkan memiliki pola:

- **NIK**: `[KodeProv][KodeKota][KodeKec][TglLahir][NoUrut]`
- **KK**: `[KodeProv][KodeKota][KodeKec][TglTerbit][NoUrut]`

## 📞 Support & Community

- **Email**: uklteam22@gmail.com
- **Facebook Group**: [LocalHeart Community](https://www.facebook.com/groups/localheart/)
- **YouTube**: [LocalHeart Channel](https://youtube.com/localheart)

---

_Created by Z3R0-K x Mari Partner for Educational Purposes_
