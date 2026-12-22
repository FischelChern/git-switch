# git-switch

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [Français](README.fr.md) · [Español](README.es.md) · [हिन्दी](README.hi.md) · [العربية](README.ar.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md)

Ganti akun Git per repositori, tetapkan akun global, dan klon berdasarkan nomor. Kedua perintah memakai profil yang sama. `git switch` tetap digunakan untuk berganti cabang.

## Instalasi dan pembaruan

CLI ini ditulis dalam Rust. Pasang Git dan OpenSSH bila memakai SSH. Dengan Node.js 18+ dan npm, perintah berikut memasang `git-switch` dan `gits` dari rilis stabil terbaru di GitHub Releases untuk macOS, Linux, atau Windows (x64 dan arm64). Direktori global npm ditambahkan ke PATH pengguna bila perlu. Buka terminal baru setelah PATH berubah. Jalankan `gits -s update` untuk memperbarui biner atau ulangi pemasangan untuk memperbarui peluncur npm juga.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
git-switch --version
```

Sebelum rilis pertama atau untuk membangun dari sumber, pasang Rust stabil lalu jalankan perintah berikut di direktori repositori. Pilih satu metode saja.

```sh
cargo install --path . --locked
```

## Mulai menggunakan

Bahasa awal adalah Mandarin sederhana. Pilihan bahasa disimpan dan berlaku untuk seluruh bantuan. Tambahkan akun dari direktori mana pun, lalu pilih nomornya di repositori Git. Contoh ini menggunakan akun 1.

`↑↓ atau angka  Enter Pilih  ⌫ / Del Edit  Esc Kembali`

Di `gits -l`, pilih akun dengan ↑↓ atau ketik nomornya. Tekan `Enter` untuk melihat detail, `U` untuk mengubah, atau `Esc` untuk kembali. Akun tetap dipilih setelah diubah. Saat menambah atau mengubah akun, `Esc` kembali satu langkah dan `Ctrl+C` keluar dari panduan. Masukkan ulang kata sandi atau token jika Anda kembali ke kolom tersebut.

`U` dan `D` hanya berfungsi di daftar akun. Tekan `D` untuk melihat data yang akan dihapus. Ketik `y` lalu tekan Enter untuk menghapus. Tekan Enter tanpa mengetik, `N`, atau `Esc` untuk mempertahankan akun.

Setelah penghapusan, akun diberi nomor ulang mulai dari 1. Semua perintah memakai nomor terbaru di `gits -l`. Kaitan repositori yang sudah ada tetap sama. Nomor tetap dalam skrip bisa merujuk ke akun lain.

Pilih platform dan opsi hosting bila tersedia. Hanya server sendiri yang memerlukan alamat. Setelah otorisasi di browser, konfirmasikan nama dan email commit atau isi email jika belum ada. Tekan Esc untuk membatalkan. Batas waktunya lima menit.

```sh
gits -s language id
gits -h
gits -a
gits -l
gits 1
gits current
```

## Perintah

| Perintah | Pintasan / cakupan | Fungsi |
| --- | --- | --- |
| `gits add` | `gits -a` | Tambah kredensial |
| `gits list` | `gits -l` | Daftar akun |
| `gits list 1` | `gits -l 1` | Detail akun Git |
| `gits get` | `gits -g` | Akun dan konfigurasi Git di komputer ini |
| `gits update 2` | `gits -u 2` | Edit akun atau kredensial |
| `gits del 2` | `gits -d 2` | Hapus akun dan kredensial terkelola |
| `gits 1` | `git-switch 1` | Ganti akun repositori ini |
| `gits --global 1` | `gits -g 1` | Default global |
| `gits 1 repo list` | `gits 1 -r / gits 1 -r -l` | Daftar repositori pribadi dan bersama |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Klon dari nomor daftar terakhir |
| `gits 1 clone URL` | `gits 1 -c URL` | Klon dan tautkan akun |
| `gits 1 -r --ask-token` | — | Minta token API untuk daftar ini saja tanpa menyimpannya |
| `gits current` | `gits -g current` | Akun tertaut |
| `gits reset` | `gits -g reset` | Pulihkan konfigurasi awal |
| `gits setting` | `gits -s` | Pengaturan |
| `gits --version` | `gits -v` | Tampilkan versi |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

`gits get` atau `gits -g` memindai proyek di direktori pengguna dan direktori tambahan. Identitas diimpor ke `gits list` tanpa duplikat dan catatan tetap tersimpan. Direktori tersembunyi, cache, dan dependensi dilewati. Kata sandi, token, dan kunci tidak diimpor. Lengkapi akun yang belum dikonfirmasi dengan `gits -u ID`. `gits -g 3` menetapkan akun global.

Pilih akun di `gits -l` atau gunakan `gits -l 1` untuk detail. Daftar menampilkan nama, lokasi, dan sumber akun lokal atau global. Pencarian hanya membaca `~/WorkSpace`, repositori saat ini, dan proyek yang pernah dipilih. Tambahkan direktori dengan `GIT_SWITCH_SCAN_ROOTS`.

Nomor merujuk pada daftar terakhir yang berhasil dimuat untuk akun tersebut. Nomor bisa berubah saat daftar diperbarui. Repositori pribadi, kolaborasi dan organisasi ditampilkan, termasuk repositori privat yang bisa diakses. Profil SSH memerlukan token API terpisah untuk daftar. Token sementara tidak disimpan.

```sh
gits 1 -r
gits 1 -r -c 2
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

## Autentikasi dan cakupan

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

`1` Kata sandi akun / token · `2` Masuk lewat peramban · `3` Kunci privat SSH · `4` Kredensial Git yang ada

Masuk melalui peramban menggunakan [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) untuk GitHub, GitLab, Bitbucket, dan Azure DevOps. Server sendiri mungkin memerlukan OAuth. Kata sandi dan token memerlukan GCM serta penyimpanan kredensial sistem, yaitu Secret Service di Linux. SSH menggunakan jalur kunci yang sudah ada. Mode kredensial yang ada memakai asisten Git yang dikonfigurasi.

Untuk server sendiri, masukkan URL terlebih dahulu, misalnya `https://git.example.org:8443/git`. Untuk port SSH khusus gunakan `ssh://git.example.org:2222`. Layanan lain memerlukan server yang mendukung [OAuth generik GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) untuk login melalui browser.

Pengaturan lokal mengalahkan pengaturan global. Semua worktree berbagi konfigurasi repositori. Periksa URL sebelum menyetujui. HTTP mengirim kredensial tanpa enkripsi. Gunakan HTTPS. Setelah mengedit akun, pilih ulang pada repositori yang perlu diperbarui.

## Pengaturan dan penghapusan

`gits -s` · ↑↓ atau angka  Enter Pilih  ⌫ / Del Edit  Esc Kembali

```sh
gits -s
gits -s update
gits -s uninstall
```

Menu memeriksa rilis stabil di [GitHub Releases](https://github.com/FischelChern/git-switch/releases) dan memverifikasi SHA-256, nama serta versi paket. Jika belum ada rilis, perbarui dari kode sumber. Saat menghapus aplikasi, Anda dapat menyimpan akun atau menghapus profil lokal beserta kredensial terkelola. Kunci SSH, kredensial eksternal dan konfigurasi Git tetap ada. Jalankan `gits reset` di setiap repositori terkait. Jika ada default global, jalankan juga `gits -g reset` sekali. Untuk menghapus instalasi npm saja, jalankan

```sh
npm uninstall -g @fischelchern/git-switch
```

## Pengembangan

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
npm test
npm pack --ignore-scripts
```

[Apache-2.0](LICENSE)
