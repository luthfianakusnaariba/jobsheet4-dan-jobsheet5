# README_LOGIN - Vector Valley Sprint 04 (Laboratorium Matriks)

Dokumen ini menjelaskan alur login, cara menjalankan program, dan akun uji untuk proyek **starter4** (Jobsheet Sprint 04).

## 1. Alur login

Login dan registrasi memakai satu endpoint yang sama, yaitu `POST /api/login`.

1. Pemain mengisi **nama pengguna** dan **kata sandi** di halaman http://localhost:43106/, lalu menekan tombol Login. Browser mengirim keduanya sebagai JSON ke `/api/login`.
2. Server memeriksa isian. Nama pengguna (setelah spasi di ujung dibuang) dan kata sandi tidak boleh kosong. Jika kosong, server menjawab 400 dengan pesan "Nama pengguna dan kata sandi wajib diisi."
3. Server mencari nama itu di tabel `users` pada `server/game.db`.
   - **Nama belum ada:** akun baru dibuat otomatis. Kata sandi di-hash dengan **Argon2id** (salt acak per akun) dan hanya hash-nya yang disimpan di kolom `password_hash`. Kata sandi asli tidak disimpan.
   - **Nama sudah ada:** kata sandi yang diketik diverifikasi terhadap hash tersimpan. Jika salah, server menjawab 401 dengan pesan "Kata sandi untuk akun ini salah."
4. Server memastikan akun punya baris di `player_saves` (progres awal), lalu membaca progres: cuaca, daftar slime tangkapan, dan status empat ruangan basement (B1 sampai B4).
5. Server membuat **token sesi acak** (32 byte), menyimpannya di memori server, dan mengirimkannya sebagai cookie `vector_valley_session_sprint04_student` dengan atribut `HttpOnly`, `SameSite=Strict`, dan masa berlaku **8 jam**.
6. Permintaan berikutnya (`/api/lab`, `/api/progress`, `/api/battle-logs`, dan `GET /api/login` untuk membaca progres) memakai cookie itu. Jika cookie hilang atau kedaluwarsa, server menjawab "Sesi berakhir. Silakan login kembali."
7. Server hanya mengizinkan **2 proses login bersamaan**. Jika lebih, server menjawab 503 "Server sedang sibuk. Coba login lagi." Cukup ulangi login.

**Catatan penting:** sesi disimpan di memori. Saat server dihentikan (Ctrl+C), semua sesi hilang dan pemain harus login lagi. Progres tidak hilang karena tersimpan di SQLite (`server/game.db`). Karena itu, setelah restart, login dengan nama dan kata sandi yang sama akan memulihkan progres B1 sampai B4.

## 2. Cara menjalankan program

Prasyarat: Rust dan Cargo, perangkat build C/C++, `wasm-pack`, dan target `wasm32-unknown-unknown`.

```sh
rustup target add wasm32-unknown-unknown
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo run --locked
```

Lalu buka **http://localhost:43106/** dan biarkan terminal server tetap berjalan selama bermain.

- Port bawaan **43106**. Untuk mengganti port, atur variabel lingkungan `VECTOR_VALLEY_PORT` sebelum `cargo run --locked`.
- `server/game.db` dibuat otomatis saat server pertama kali dijalankan, dan migrasi (`01_init.sql`, `03_weather_and_battle.sql`, `04_basement_matrix_lab.sql`) dijalankan otomatis.
- Setelah mengubah kode Rust di `game_wasm`, ulangi `wasm-pack build`, hentikan server dengan Ctrl+C, lalu jalankan `cargo run --locked` lagi dan muat ulang halaman.
- Tangga di samping menara (tertulis "Turun ke laboratorium (E)") membuka basement B1 sampai B4.
- Di basement ada tangga lain di sisi kanan ("Naik ke menara (E)"). Tangga ini **baru bisa dipakai setelah keempat panel terverifikasi**. Saat dipakai, game memeriksa server Sprint 05 di http://localhost:43108. Jika server itu belum berjalan, muncul pesan bahwa Sprint 05 belum dapat dijangkau. Sprint 05 adalah paket terpisah dengan database dan sesi sendiri, jadi harus dijalankan dulu dan login-nya dilakukan lagi di sana.

## 3. Akun dan konfigurasi uji coba

| Item | Nilai |
| --- | --- |
| Alamat | http://localhost:43106/ |
| Database | `server/game.db` (SQLite, dibuat otomatis) |
| Cookie sesi | `vector_valley_session_sprint04_student` (8 jam) |
| Port | 43106 (`VECTOR_VALLEY_PORT` untuk mengganti) |

**Akun uji kelompok** (kata sandi sama dengan NIM):

| No | Username | Kata sandi |
| --- | --- | --- |
| 1 | `251524103` | `251524103` |
| 2 | `251524108` | `251524108` |
| 3 | `251524110` | `251524110` |

- Tidak ada langkah registrasi terpisah. Setiap akun **dibuat otomatis saat login pertama** dengan username dan kata sandi di atas. Login sekali dengan masing-masing akun agar ketiganya terdaftar di `server/game.db`.
- Tiap akun punya progres sendiri (cuaca, slime tangkapan, dan status B1 sampai B4).
- Kata sandi yang salah untuk username yang sudah terdaftar akan ditolak.
- Akun ini hanya untuk uji lokal praktikum. Jangan menampilkan isi kolom kata sandi di tangkapan layar.
- Untuk menguji dari awal, hentikan server dan hapus `server/game.db`. Server membuatnya lagi saat dijalankan.

## 4. Alur uji progres untuk jobsheet

1. Login dengan akun uji, lalu selesaikan B1 sampai B4 (lakukan satu percobaan keliru sebelum jawaban benar).
2. Ambil tangkapan layar status `4/4 panel` sebelum server dimatikan.
3. Hentikan server (Ctrl+C), jalankan lagi `cargo run --locked` dari folder `server`, dan muat ulang halaman.
4. Login dengan nama dan kata sandi yang **sama**, lalu ambil tangkapan layar status yang sama.
