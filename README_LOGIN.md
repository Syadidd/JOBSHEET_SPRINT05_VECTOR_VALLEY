# Panduan Login dan Menjalankan Vector Valley

## Persiapan

Pastikan Rust/Cargo dan `wasm-pack` sudah terpasang. Dari folder utama proyek, siapkan target WebAssembly dan build modul game:

```sh
rustup target add wasm32-unknown-unknown
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
```

Tes `cargo test` dapat gagal selama fungsi latihan masih berisi `todo!()`. Setelah itu, jalankan server dari folder `server`:

```sh
cd ../server
cargo run --locked
```

Buka [http://localhost:43108/](http://localhost:43108/) di browser. Biarkan terminal server tetap berjalan selama bermain. Hentikan server dengan `Ctrl+C`.

Server menggunakan port `43108` secara default. Untuk memilih port lain, set environment variable `VECTOR_VALLEY_PORT` sebelum menjalankan `cargo run`, misalnya di PowerShell:

```powershell
$env:VECTOR_VALLEY_PORT = "43109"
cargo run --locked
```

Kemudian buka `http://localhost:43109/`.

## Alur login

1. Masukkan nama pengguna dan kata sandi pada halaman Login.
2. Browser memuat modul game lalu mengirim kredensial ke server.
3. Jika nama pengguna belum terdaftar, server membuat akun secara otomatis dan menyimpan kata sandi dalam bentuk hash. Tidak ada akun uji yang perlu dibuat terlebih dahulu.
4. Jika nama pengguna sudah terdaftar, kata sandi harus cocok dengan kata sandi yang dipakai saat pertama kali membuat akun tersebut.
5. Setelah berhasil login, server memuat progres akun dan mengirimkannya ke game. Login yang berhasil juga membuat sesi browser; sesi berlaku hingga 8 jam.

Gunakan kata sandi yang sama setiap kali login kembali agar progres tersimpan pada akun yang sama. Progres dan akun tersimpan lokal dalam `server/game.db`; jangan hapus file tersebut jika ingin mempertahankan progres.

## Akun uji coba

| Kolom | Nilai |
| --- | --- |
| Nama pengguna / USN | `251524124` |
| Kata sandi saat membuat akun uji | `Vector-Uji-05!` |

Pada penggunaan pertama, masukkan USN di atas dan kata sandi uji untuk membuat akun. Jika akun dengan USN tersebut sudah pernah dibuat, gunakan kata sandi yang sebelumnya dipilih; kata sandi tidak dapat diganti hanya dengan mencoba login lagi. Akun tersimpan pada database lokal di komputer yang menjalankan server.

## Jika login gagal

- **Nama pengguna dan kata sandi wajib diisi:** isi kedua kolom.
- **Kata sandi untuk akun ini salah:** pastikan memakai kata sandi yang digunakan pada login pertama.
- **Gagal memuat modul game:** pastikan perintah `wasm-pack build` berhasil dan jalankan ulang langkah persiapan setelah perubahan kode Rust.
- **Tidak dapat membuka halaman / server sibuk:** pastikan server masih berjalan dan gunakan alamat serta port yang tercetak di terminal.
