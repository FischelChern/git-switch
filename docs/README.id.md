<div align="center">

# 🔀 git-switch

Ganti akun Git per repositori, tetapkan akun global, dan klon berdasarkan nomor. Kedua perintah memakai profil yang sama. `git switch` tetap digunakan untuk berganti cabang.

[![GitHub Release](https://img.shields.io/github/v/release/FischelChern/git-switch?logo=github&color=2563eb)](https://github.com/FischelChern/git-switch/releases/latest) [![npm](https://img.shields.io/npm/v/@fischelchern/git-switch?logo=npm&color=cb3837)](https://www.npmjs.com/package/@fischelchern/git-switch) [![Rust](https://img.shields.io/badge/Rust-stable-73452d?logo=rust)](https://www.rust-lang.org/) [![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-16704a)](https://github.com/FischelChern/git-switch/blob/main/LICENSE)

[**🚀 Releases**](https://github.com/FischelChern/git-switch/releases) · [**npm**](https://www.npmjs.com/package/@fischelchern/git-switch) · [**SHA256SUMS**](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS)

[English](https://github.com/FischelChern/git-switch/blob/main/README.md) · [简体中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-CN.md) · [繁體中文](https://github.com/FischelChern/git-switch/blob/main/docs/README.zh-TW.md) · [Français](https://github.com/FischelChern/git-switch/blob/main/docs/README.fr.md) · [Español](https://github.com/FischelChern/git-switch/blob/main/docs/README.es.md) · [हिन्दी](https://github.com/FischelChern/git-switch/blob/main/docs/README.hi.md) · [العربية](https://github.com/FischelChern/git-switch/blob/main/docs/README.ar.md) · [বাংলা](https://github.com/FischelChern/git-switch/blob/main/docs/README.bn.md) · [Português](https://github.com/FischelChern/git-switch/blob/main/docs/README.pt.md) · [Bahasa Indonesia](https://github.com/FischelChern/git-switch/blob/main/docs/README.id.md)

</div>

[📥 Instalasi](#install) · [🚀 Mulai](#quickstart) · [⌨️ Perintah](#commands) · [👤 Akun](#accounts) · [📚 Repositori](#repositories) · [🔐 Autentikasi](#authentication) · [⚙️ Pengaturan](#settings) · [🛠️ Pengembangan](#development)

> [!NOTE]
> Di [v1.2.0](https://github.com/FischelChern/git-switch/releases/tag/v1.2.0), masuk ke Gitee.com lewat peramban atau gunakan kembali kredensial Git untuk GitHub, Gitee, dan Gitea. Gunakan `--ask-token` untuk satu kueri tanpa menyimpan token.

<a name="install"></a>

## 📥 Instalasi dan pembaruan

**macOS, Windows dan Linux · x64 dan ARM64**

Pasang Git, lalu pilih satu metode. Peluncur npm memerlukan Node.js 18 atau lebih baru. Peluncur mengunduh biner stabil terbaru dari GitHub Releases, memeriksa SHA-256 dan versinya, lalu menambahkan direktori perintah global npm ke PATH pengguna jika perlu. Buka terminal baru jika PATH berubah.

### 📦 [npm](https://www.npmjs.com/package/@fischelchern/git-switch)

```sh
npm install -g @fischelchern/git-switch
git-switch --version
gits -v
```

| Perbarui | Hapus instalasi |
| --- | --- |
| `npm update -g @fischelchern/git-switch` · `npm install -g @fischelchern/git-switch@latest` | `npm uninstall -g @fischelchern/git-switch` |

Gunakan nama lengkap dengan awalan `@fischelchern/`. Kedua perintah `git-switch` dan `gits` tersedia. Untuk memperbarui biner saja, jalankan `gits -s update`. Jika npm memblokir skrip, izinkan `postinstall` paket ini lalu jalankan `npm rebuild -g @fischelchern/git-switch`.

Sesi Bash login dan interaktif memuat direktori perintah npm. Instalasi lama yang muncul lebih awal di PATH tetap diprioritaskan. Periksa jalurnya dengan `type -a gits git-switch` di Bash atau Zsh, atau `Get-Command gits, git-switch -All` di PowerShell.

> [!TIP]
> Pada [Node.js 22.x mulai 22.21 atau versi 24 ke atas](https://nodejs.org/en/learn/http/enterprise-network-configuration), penginstal otomatis memakai `HTTPS_PROXY` dan mengikuti `NO_PROXY`. Atur `NODE_USE_ENV_PROXY=0` untuk menonaktifkan proksi otomatis. Versi lama memakai koneksi langsung. Di npm 11.21, tambahkan [`--allow-scripts=@fischelchern/git-switch`](https://docs.npmjs.com/cli/v11/commands/npm-install/#allow-scripts) untuk mengizinkan skrip paket ini sekali saja.
>
> Penginstal mencoba hingga tiga kali jika terjadi kesalahan jaringan sementara. Jika unduhan metadata rilis atau berkas biner gagal, periksa koneksi dan pengaturan proksi. Instalasi langsung berhenti jika checksum atau versi tidak cocok.

<details>
<summary>Instal dari arsip GitHub</summary>

Arsip ini memasang peluncur dari cabang utama. Biner tetap diambil dari rilis stabil.

```sh
npm install -g https://github.com/FischelChern/git-switch/archive/refs/heads/main.tar.gz
```

</details>

### 💾 [Unduhan langsung · Releases](https://github.com/FischelChern/git-switch/releases/latest)

| OS | x64 | ARM64 |
| --- | --- | --- |
| macOS | [macOS x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-x86_64) | [macOS ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-macos-aarch64) |
| Linux | [Linux x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-x86_64) | [Linux ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-linux-aarch64) |
| Windows | [Windows x64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-x86_64.exe) | [Windows ARM64](https://github.com/FischelChern/git-switch/releases/latest/download/git-switch-windows-aarch64.exe) |

Periksa berkas dengan [`SHA256SUMS`](https://github.com/FischelChern/git-switch/releases/latest/download/SHA256SUMS). Ubah namanya menjadi `git-switch` atau `git-switch.exe` di Windows. Beri izin eksekusi pada macOS atau Linux, lalu letakkan berkas di PATH. Salin sebagai `gits` atau `gits.exe` untuk perintah singkat. Ganti atau hapus kedua berkas secara manual.

### 🦀 Kompilasi dari sumber

Dengan Rust stabil dan Cargo, jalankan perintah ini di direktori utama repositori untuk memasang keduanya.

```sh
cargo install --path . --locked
```

<a name="quickstart"></a>

## 🚀 Mulai menggunakan

Bahasa awal adalah Mandarin sederhana. Pilihan bahasa disimpan dan berlaku untuk seluruh bantuan. Tambahkan akun dari direktori mana pun, lalu pilih nomornya di repositori Git. Contoh ini menggunakan akun 1.

```sh
gits -s language id
gits -h
gits -a
gits -l
```

### Contoh daftar akun

```text
No.  Platform Git  Nama       Akun       Catatan
1    GitHub        Alex Chen  alex-dev   Pribadi
2    GitLab        Alex Chen  alex-work  Kerja
```

`↑↓ atau angka  Enter Detail  U Ubah  D Hapus  Esc Kembali`

### Di repositori yang sudah ada

Gunakan nomor terbaru. Contoh ini menerapkan akun 1 ke repositori saat ini dan menampilkan identitas yang digunakan.

```sh
gits 1
gits current
```

Pilih remote dengan `--remote upstream`. Perintah `gits -g 1` menetapkan akun global tanpa mengubah URL. Gunakan `gits reset` untuk memulihkan konfigurasi lokal dan `gits -g reset` untuk konfigurasi global.

<a name="commands"></a>

## ⌨️ Perintah

| Perintah | Pintasan / cakupan | Fungsi |
| --- | --- | --- |
| `gits` | `git-switch` | Pilih akun di terminal |
| `gits add` | `gits -a` | Tambah kredensial |
| `gits list` | `gits -l` | Daftar akun |
| `gits list 1` | `gits -l 1` | Detail akun Git |
| `gits get` | `gits -g` | Impor identitas Git yang terdeteksi di komputer ini |
| `gits update 2` | `gits -u 2` | Edit akun atau kredensial |
| `gits del` / `gits del 2` | `gits -d` / `gits -d 2` | Hapus akun dan kredensial terkelola |
| `gits 1` | `git-switch 1` | Ganti akun repositori ini |
| `gits --global 1` | `gits -g 1` | Default global |
| `gits 1 repo list` | `gits 1 -r` / `gits 1 -r -l` | Daftar repositori pribadi dan bersama |
| `gits 1 repo clone 2` | `gits 1 -r -c 2` | Klon dari nomor daftar terakhir |
| `gits 1 clone URL` | `gits 1 -c URL` | Klon dan tautkan akun |
| `gits 1 -r --ask-token` | — | Minta token API untuk daftar ini saja tanpa menyimpannya |
| `gits 1 -r --use-git-token` | — | Konfirmasikan kredensial Git adalah token lalu gunakan sekali tanpa menyimpan salinan |
| `gits current` | `gits -g current` | Akun tertaut |
| `gits reset` | `gits -g reset` | Pulihkan konfigurasi awal |
| `gits setting` | `gits -s` | Pengaturan |
| `gits --version` | `gits -v` | Tampilkan versi |

`gits -h` · `gits --help` · `gits help` · `gits add -h`

<a name="accounts"></a>

## 👤 Akun

### `gits -l`

Di `gits -l`, pilih akun dengan ↑↓ atau ketik nomornya. Tekan `Enter` untuk melihat detail, `U` untuk mengubah, atau `Esc` untuk kembali. Akun tetap dipilih setelah diubah. Saat menambah atau mengubah akun, `Esc` kembali satu langkah dan `Ctrl+C` keluar dari panduan. Masukkan ulang kata sandi atau token jika Anda kembali ke kolom tersebut.

`U` dan `D` hanya berfungsi di daftar akun. Tekan `D` untuk melihat data yang akan dihapus. Ketik `y` lalu tekan Enter untuk menghapus. Tekan Enter tanpa mengetik, `N`, atau `Esc` untuk mempertahankan akun.

> [!IMPORTANT]
> Setelah penghapusan, akun diberi nomor ulang mulai dari 1. Semua perintah memakai nomor terbaru di `gits -l`. Kaitan repositori yang sudah ada tetap sama. Nomor tetap dalam skrip bisa merujuk ke akun lain.

Mengubah atau menghapus akun tidak menulis ulang repositori. Terapkan kembali akun setelah mengubahnya. Untuk akun yang dihapus, `gits current` menampilkan `—`.

### `gits get` · `gits -g`

`gits get` atau `gits -g` memindai proyek di direktori pengguna dan direktori tambahan. Identitas diimpor ke `gits list` tanpa duplikat dan catatan tetap tersimpan. Direktori tersembunyi, cache, dan dependensi dilewati. Kata sandi, token, dan kunci tidak diimpor. Lengkapi akun yang belum dikonfirmasi dengan `gits -u ID`. `gits -g 3` menetapkan akun global.

Pilih akun di `gits -l` atau gunakan `gits -l 1` untuk detail. Daftar menampilkan nama, lokasi, dan sumber akun lokal atau global. Pencarian hanya membaca `~/WorkSpace`, repositori saat ini, dan proyek yang pernah dipilih. Tambahkan direktori dengan `GIT_SWITCH_SCAN_ROOTS`.

<a name="repositories"></a>

## 📚 Repositori

Nomor merujuk pada daftar terakhir yang berhasil dimuat untuk akun tersebut. Nomor bisa berubah saat daftar diperbarui. Repositori pribadi, kolaborasi dan organisasi ditampilkan, termasuk repositori privat yang bisa diakses.

Untuk profil kata sandi dan SSH, `gits 1 -r` meminta token API dengan izin baca repositori tanpa menampilkan masukan. Setelah kueri berhasil, Git Credential Manager menyimpannya untuk profil ini secara terpisah dari kata sandi Git atau kunci SSH. Kueri berikutnya akan menggunakannya kembali. Jika server menolak token tersimpan, masukkan token baru atau tekan `Esc` untuk kembali. API RPC Gitblit menggunakan kata sandi akun melalui HTTP Basic.

Profil token dan peramban menggunakan kembali kredensial masuk. `gits 1 -r --ask-token` memakai token sementara untuk satu kueri tanpa mengubah kredensial tersimpan. Jika memasukkan token Gitee secara manual, gunakan [token pribadi](https://gitee.com/profile/personal_access_tokens) dari akun yang sama.

Untuk kredensial yang ada atau profil gabungan lama, pilih `y` hanya jika kredensial tersimpan adalah token pribadi. `gits 1 -r` memeriksa akun dan menyimpan salinan untuk API setelah semua halaman terbaca. Pilih `n` untuk memasukkan token lain. `gits 1 -r --use-git-token` memakai token sekali tanpa menyimpan salinan. Jangan pakai opsi ini untuk kata sandi.

Token terperinci GitHub perlu akses baca Metadata dan, untuk mengkloning repositori privat, Contents. Di Gitee beri akses baca akun dan repositori serta gunakan token HTTPS dengan autentikasi dua faktor. Gitea memerlukan `read:user` dan `read:repository`. `read:organization` membantu mengenali organisasi.

```sh
gits 1 -r
```

| No. | Kepemilikan | Visibilitas | Repositori |
| --- | --- | --- | --- |
| 1 | Pribadi | Publik | dotfiles |
| 2 | Organisasi/tim | Privat | studio/api |
| 3 | Kolaborator | Privat | mobile |
| 4 | Pribadi | Privat | notes |

Tekan Enter untuk melihat detail dan konfirmasikan sebelum mengkloning. Hubungan dan visibilitas tampil terpisah. Untuk layanan Git lainnya, gunakan URL langsung tanpa daftar repositori.

### Contoh

**`alex-dev` → `studio/api`**

```sh
gits 1 -r -c 2
```

**HTTPS**

```sh
gits 1 -c https://github.com/FischelChern/git-switch.git git-switch-dev
```

**SSH**

```sh
gits 1 -c git@github.com:FischelChern/git-switch.git git-switch-ssh
```

<a name="authentication"></a>

## 🔐 Autentikasi dan cakupan

GitHub · Gitee · Gitea · GitLab · Bitbucket · Gitblit · SourceForge · Azure DevOps · GitCode · Forgejo

1. **Kata sandi akun** · `--mode password`
2. **Kunci privat SSH** · `--mode ssh`
3. **Token** · `--mode token`
4. **Masuk lewat peramban** · `--mode browser`

GitHub, Gitee, dan Gitea mendukung `--mode existing` untuk menggunakan pembantu kredensial Git. Di GitHub.com opsi ini menggantikan kata sandi di nomor 1 dan token (3) menjadi pilihan bawaan. Di Gitee dan Gitea nomor 5.

Gunakan kata sandi hanya jika server mendukungnya. Profil lama dengan pilihan gabungan dianggap memakai kata sandi. Untuk memakai satu token untuk Git dan API, jalankan `gits -u 1 --mode token --login`.

Pilih platform dan opsi hosting bila tersedia. Hanya server sendiri yang memerlukan alamat. Setelah otorisasi di browser, konfirmasikan nama dan email commit atau isi email jika belum ada. Tekan Esc untuk membatalkan. Batas waktunya lima menit.

Masuk melalui peramban menggunakan [Git Credential Manager](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/install.md) (GCM) untuk GitHub, GitLab, Bitbucket, dan Azure DevOps. Server sendiri mungkin memerlukan OAuth. Kata sandi dan token memerlukan GCM serta penyimpanan kredensial sistem, yaitu Secret Service di Linux. OpenSSH menggunakan jalur kunci yang sudah ada.

Untuk **Gitee.com**, jalankan `gits add --provider gitee --mode browser`. Pengguna tidak perlu membuat token pribadi atau mengatur Git OAuth.

[Layanan otorisasi git-switch](https://github.com/FischelChern/git-switch/blob/main/services/gitee-oauth/README.md) menukar kode dengan token lalu meneruskannya ke CLI. Izin yang diminta adalah `user_info` dan `projects`. Gitee menggabungkan izin melihat, membuat, dan memperbarui proyek dalam `projects`. Daftar repositori hanya memerlukan pembacaan data.

Untuk server sendiri, masukkan URL terlebih dahulu, misalnya `https://git.example.org:8443/git`. Untuk port SSH khusus gunakan `ssh://git.example.org:2222`. Layanan lain memerlukan server yang mendukung [OAuth generik GCM](https://github.com/git-ecosystem/git-credential-manager/blob/main/docs/generic-oauth.md) untuk login melalui browser.

Pengaturan lokal mengalahkan pengaturan global. Semua worktree berbagi konfigurasi repositori. Periksa URL sebelum menyetujui. HTTP mengirim kredensial tanpa enkripsi. Gunakan HTTPS. Setelah mengedit akun, pilih ulang pada repositori yang perlu diperbarui.

> [!TIP]
> Gunakan `--org` untuk Azure DevOps, `--api-port` untuk port API web profil SSH, dan `gits -u 1 --login` untuk autentikasi ulang. Jangan cantumkan kata sandi atau token dalam perintah dan URL.
>
> `gits 1 -r --api-port 8443` hanya mengubah port web untuk kueri tersebut. Protokol dan jalur aplikasi tetap sama. Token disimpan terpisah untuk setiap alamat API.

<a name="settings"></a>

## ⚙️ Pengaturan dan penghapusan

`gits -s` · ↑↓ atau angka  Enter Pilih  ⌫ / Del Edit  Esc Kembali

| # | Pengaturan | Perintah |
| --- | --- | --- |
| 1 | Bahasa | `gits -s language` · `gits -s language id` |
| 2 | Periksa pembaruan | `gits -s update` |
| 3 | Hapus aplikasi | `gits -s uninstall` |

Di `gits -s`, pilih bahasa, perbarui, atau hapus instalasi. Instalasi npm dan Cargo memverifikasi biner [GitHub Releases](https://github.com/FischelChern/git-switch/releases) saat memperbarui. Anda dapat mempertahankan akun atau menghapus profil, kredensial yang dikelola, daftar lokal, dan preferensi. Kredensial eksternal, kunci SSH, dan pengaturan Git tetap ada. Pulihkan dahulu pengaturan yang ingin dilepas.

<a name="development"></a>

## 🛠️ Pengembangan

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
cargo run --release --locked --bin gits -- add -h
npm test
npm pack --ignore-scripts
```

⚖️ [Apache-2.0](https://github.com/FischelChern/git-switch/blob/main/LICENSE)
