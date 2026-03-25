# Fail2Ban Clone — Panduan Belajar Rust dari Asas

> Projek ini adalah klon mudah fail2ban — program Linux yang memantau log login
> dan memblok IP yang terlalu banyak gagal. Kita bina ia untuk belajar **4 konsep
> teras Rust** dalam konteks yang praktikal.

---

## Daftar Isi

1. [Apa itu fail2ban?](#1-apa-itu-fail2ban)
2. [Struktur Projek](#2-struktur-projek)
3. [Konsep 1 — Ownership](#3-konsep-1--ownership)
4. [Konsep 2 — Borrowing](#4-konsep-2--borrowing)
5. [Konsep 3 — Arc dan Mutex](#5-konsep-3--arc-dan-mutex)
6. [Konsep 4 — Lifetimes](#6-konsep-4--lifetimes)
7. [Aliran Program Keseluruhan](#7-aliran-program-keseluruhan)
8. [Cara Baca Setiap Fail](#8-cara-baca-setiap-fail)

---

## 1. Apa itu fail2ban?

Bayangkan anda ada server. Orang jahat cuba teka password anda berkali-kali:

```
FAILED ssh 192.168.1.1   ← cuba 1
FAILED ssh 192.168.1.1   ← cuba 2
FAILED ssh 192.168.1.1   ← cuba 3  → dah 3 kali! BLOK IP ini!
```

fail2ban membaca log seperti ini dan **memblok IP** yang gagal terlalu banyak kali.
Selepas tempoh tertentu (contoh: 10 saat dalam projek ini), blok tamat secara automatik.

---

## 2. Struktur Projek

```
fail2ban_clone/
├── Cargo.toml          ← Fail konfigurasi projek Rust (nama, versi, dependency)
└── src/
    ├── main.rs         ← Titik mula program, logik utama + threading
    ├── ban_list.rs     ← Senarai IP yang diblok  (ajar Ownership & Borrowing)
    ├── fail_counter.rs ← Kira cubaan gagal       (ajar Arc<Mutex<T>>)
    └── log_entry.rs    ← Parse satu baris log    (ajar Lifetimes)
```

### Bagaimana modul berfungsi?

Dalam Rust, setiap fail `.rs` boleh jadi **modul** — macam folder kecil untuk kod
yang berkaitan. Dalam `main.rs` kita isytihar:

```rust
mod ban_list;      // "Rust, cari fail ban_list.rs"
mod fail_counter;
mod log_entry;
```

Kemudian kita **import** struct yang kita nak guna:

```rust
use ban_list::BanList;
use fail_counter::FailCounter;
use log_entry::LogEntry;
```

---

## 3. Konsep 1 — Ownership

### Analogi: Buku Pinjaman Perpustakaan

Dalam kebanyakan bahasa pengaturcaraan (Python, Java), memori diuruskan secara
automatik oleh "tukang sapu" (garbage collector) — ia berjalan di belakang tabir
dan buang data yang tak dipakai.

Rust **tidak ada garbage collector**. Sebagai gantinya, Rust ada peraturan
**Ownership**:

> **Setiap nilai mempunyai SATU pemilik sahaja. Bila pemilik dibuang, nilai turut dibuang.**

### Tiga Peraturan Ownership

| Peraturan | Maksud |
|-----------|--------|
| 1 | Setiap nilai ada satu pemilik |
| 2 | Hanya boleh ada satu pemilik pada satu masa |
| 3 | Bila pemilik keluar dari skop, nilai dibuang |

### Contoh dalam kod kita (`ban_list.rs`)

```rust
pub struct BanList {
    banned: HashMap<String, Instant>,  // BanList MEMILIKI HashMap ini
    ban_duration: Duration,
}
```

`BanList` adalah pemilik `banned`. Bila `BanList` dibuang (contoh: bila program
tamat), `HashMap` itu turut dibuang — tiada kebocoran memori!

### Contoh ownership pindah tangan

```rust
let a = String::from("hello");  // `a` adalah pemilik "hello"
let b = a;                       // ownership PINDAH ke `b`
// println!("{}", a);            // ERROR! `a` dah tak ada nilai
println!("{}", b);               // OK — `b` adalah pemilik sekarang
```

Ini berbeza dengan bahasa lain! Rust paksa anda sedar tentang siapa "pegang" data.

---

## 4. Konsep 2 — Borrowing

### Analogi: Pinjam Buku Tanpa Ambil

Ownership boleh jadi terlalu ketat — kadang kita nak guna data tanpa ambil
ownership. Penyelesaiannya: **Borrowing** (pinjam).

Ada dua jenis pinjaman:

| Jenis | Sintaks | Boleh Ubah? | Berapa Serentak? |
|-------|---------|-------------|------------------|
| Shared borrow (baca sahaja) | `&T` | Tidak | Tidak terhad |
| Mutable borrow (baca + tulis) | `&mut T` | Ya | 1 sahaja |

### Peraturan Emas Borrowing

> **Boleh ada BANYAK pembaca ATAU SATU penulis — tidak boleh kedua-dua serentak.**

Ini seperti "reader-writer lock" tapi dikuatkuasakan masa **compile** — bukan
masa runtime!

### Contoh dalam kod kita

```rust
// &self = shared borrow — hanya baca, boleh ada banyak serentak
pub fn is_banned(&self, ip: &str) -> bool {
    // ...
}

// &mut self = mutable borrow — boleh tulis, hanya satu pada satu masa
pub fn ban(&mut self, ip: &str) {
    self.banned.insert(ip.to_string(), Instant::now());
}
```

### Kenapa &str dan bukan String?

```rust
pub fn ban(&mut self, ip: &str) {   // pinjam string, bukan ambil ownership
```

Kalau kita tulis `ip: String`, pemanggil kena **serahkan** string itu — dia tak
boleh guna lagi. Dengan `ip: &str`, kita hanya **pinjam** untuk baca — pemanggil
masih pegang string itu selepas fungsi tamat.

### Elak Deadlock dengan Skop Blok `{}`

Dalam `main.rs`, kita ada teknik penting:

```rust
// Blok {} ini pastikan lock DILEPASKAN sebelum kita lock yang lain
let already_banned = {
    let bl = ban_list.lock().unwrap();  // ambil lock
    bl.is_banned(entry.ip)             // baca
    // bl dibuang di sini — lock dilepaskan!
};
// Sekarang baru kita boleh lock yang lain dengan selamat
```

Tanpa blok `{}`, kita mungkin pegang dua lock serentak — ini boleh sebabkan
**deadlock** (dua thread tunggu antara satu sama lain selama-lamanya).

---

## 5. Konsep 3 — Arc dan Mutex

### Masalah: Macam Mana Nak Kongsi Data Antara Thread?

Program kita ada **dua thread**:
- **Thread utama** — proses log dan ban IP
- **Thread monitor** — setiap 3 saat, buang ban yang dah tamat

Kedua-dua perlu akses ke `BanList` yang **sama**. Macam mana?

### Penyelesaian: `Arc<Mutex<T>>`

Ini adalah "pembungkus" dua lapisan:

```
Arc<Mutex<BanList>>
 │    │
 │    └── Mutex: "Hanya satu thread boleh masuk pada satu masa"
 └─────── Arc:   "Banyak thread boleh pegang pointer ke data yang sama"
```

#### Arc — Atomic Reference Counting

`Arc` macam "smart pointer" yang dikira. Bila kita `clone` Arc, **data tidak
disalin** — hanya kiraan bertambah:

```rust
let ban_list = Arc::new(Mutex::new(BanList::new(...)));
//                        ^ data sebenar ada di sini, dalam heap

let ban_list_monitor = Arc::clone(&ban_list);
// ^ ini BUKAN salinan BanList — hanya "pointer kedua" ke BanList yang sama
// Kiraan: 2 pemilik sekarang
```

Bila semua `Arc` clone dibuang, barulah data sebenar dimusnahkan.

#### Mutex — Mutual Exclusion

`Mutex` pastikan hanya **satu thread** boleh akses data pada satu masa:

```rust
let mut bl = ban_list.lock().unwrap();
// .lock() — "minta kebenaran masuk"
//   - Kalau tiada thread lain dalam, terus masuk
//   - Kalau ada thread lain, TUNGGU sampai mereka keluar
// MutexGuard bl berkelakuan seperti &mut BanList
bl.ban("192.168.1.1");
// Bila bl dibuang (end of scope), kunci dilepaskan secara AUTOMATIK
```

### Gambaran Visual

```
Thread Utama          Thread Monitor
     │                      │
     │   Arc::clone()       │
     ├──────────────────────┤
     │                      │
     ▼                      ▼
  Arc ──────────────────► Arc
     \                    /
      \                  /
       ▼                ▼
      Mutex<BanList>  ← data yang dikongsi
           │
     hanya 1 thread
     boleh masuk
     pada satu masa
```

---

## 6. Konsep 4 — Lifetimes

### Masalah: Macam Mana Rust Tahu &str Masih Valid?

`&str` adalah **slice** — ia hanya "menunjuk" ke bahagian dalam string lain.
Kalau string asal dibuang, `&str` akan "menunjuk ke angin" — ini **dangling
pointer**, sesuatu yang sangat bahaya!

Rust selesaikan ini dengan **lifetimes** — label yang memberitahu berapa lama
suatu rujukan adalah sah.

### Syntax Lifetime

```rust
pub struct LogEntry<'a> {   // 'a adalah nama lifetime (boleh nama apa-apa)
    pub ip: &'a str,        // ip hidup selama 'a
    pub action: &'a str,    // action hidup selama 'a
}
```

Ini bermakna: **LogEntry tidak boleh hidup lebih lama daripada string yang
dihunjuknya.**

### Contoh Parse Log

```rust
impl<'a> LogEntry<'a> {
    pub fn parse(line: &'a str) -> Option<LogEntry<'a>> {
        // LogEntry<'a> dipulangkan — ia terikat dengan jangka hayat `line`
        let mut parts = line.split_whitespace();
        let action = parts.next()?;  // slice ke dalam `line`
        let _service = parts.next()?;
        let ip = parts.next()?;      // slice ke dalam `line`
        Some(LogEntry { ip, action })
    }
}
```

`ip` dan `action` **bukan salinan** — mereka hanya "jendela" ke dalam string
asal `line`. Tiada peruntukan memori baru! Ini dipanggil **zero-copy parsing**.

### Gambaran Visual

```
line = "FAILED ssh 192.168.1.1"
        ──────     ───────────
          │              │
          │              └── ip (&str) menunjuk ke sini
          └── action (&str) menunjuk ke sini

LogEntry { action: "FAILED", ip: "192.168.1.1" }
          ┌─────────────────────────────────────┐
          │  tiada salinan! hanya rujukan (ptr) │
          └─────────────────────────────────────┘
```

Kalau `line` dibuang dahulu daripada `LogEntry`, Rust akan **tolak kod anda
semasa compile** — bukan masa runtime! Ini yang buat Rust sangat selamat.

---

## 7. Aliran Program Keseluruhan

```
main() bermula
│
├─► Cipta ban_list = Arc<Mutex<BanList>>
├─► Cipta fail_counter = Arc<Mutex<FailCounter>>
│
├─► Clone ban_list_monitor = Arc::clone(&ban_list)
│
├─► Spawn thread monitor ──────────────────────────────────────┐
│                                                               │
│   [Thread Utama]                          [Thread Monitor]   │
│                                                               │
│   Loop setiap baris log:                  Setiap 3 saat:     │
│   ┌─────────────────────┐                 ┌───────────────┐  │
│   │ Parse baris → entry │                 │ lock ban_list │  │
│   │                     │                 │ unban_expired │  │
│   │ Semak: dah banned?  │                 │ lepas lock    │  │
│   │   Ya → skip         │                 └───────────────┘  │
│   │   Tidak → teruskan  │                 (5 kali ulang)     │
│   │                     │                                     │
│   │ Kalau FAILED:       │                                     │
│   │   record_fail(ip)   │                                     │
│   │   Kalau >= 3 kali:  │                                     │
│   │     ban(ip)         │                                     │
│   │     reset(ip)       │                                     │
│   └─────────────────────┘                                     │
│                                                               │
├─► monitor.join() — tunggu thread monitor selesai ────────────┘
│
└─► println!("Siap.")
```

### Output Jangkaan

```
[FAIL] 192.168.1.1 — cubaan ke-1
[FAIL] 192.168.1.1 — cubaan ke-2
[FAIL] 192.168.1.1 — cubaan ke-3
[BAN]  192.168.1.1 diblok
[FAIL] 10.0.0.5 — cubaan ke-1
[FAIL] 10.0.0.5 — cubaan ke-2
[FAIL] 10.0.0.5 — cubaan ke-3
[BAN]  10.0.0.5 diblok
... (selepas 10 saat) ...
[UNBAN] 192.168.1.1 dibebaskan
[UNBAN] 10.0.0.5 dibebaskan

Siap.
```

---

## 8. Cara Baca Setiap Fail

### `log_entry.rs` — Mula di sini

Paling mudah. Ajar anda tentang `struct`, `impl`, `Option`, dan lifetime.
- Baca tentang `struct LogEntry<'a>` — nota `'a` adalah lifetime
- Baca fungsi `parse()` — nota tanda `?` untuk handle `None`

### `ban_list.rs` — Kedua

Ajar ownership dan borrowing dengan jelas.
- Perhatikan `&self` vs `&mut self` pada setiap method
- Baca method `unban_expired()` — contoh bagus `.retain()` dengan closure

### `fail_counter.rs` — Ketiga

Paling mudah dari segi ownership, tapi penting untuk faham `.entry().or_insert()`.
- Ini cara idiomatik Rust untuk "kalau tiada, buat baru"

### `main.rs` — Terakhir

Paling kompleks — gabungkan semua konsep.
- Perhatikan corak `{ let x = mutex.lock()...; ... }` — blok untuk lepaskan lock
- Perhatikan `Arc::clone` dan `thread::spawn(move || ...)`
- `move` dalam closure bermakna closure **ambil ownership** variable yang di-capture

---

## Ringkasan Konsep

| Konsep | Manfaat | Di Mana dalam Projek |
|--------|---------|----------------------|
| **Ownership** | Tiada kebocoran memori, tiada garbage collector | `ban_list.rs` — `BanList` owns `HashMap` |
| **Borrowing** | Guna data tanpa salin, selamat dari data races | Semua method guna `&self` / `&mut self` |
| **Arc\<Mutex\<T\>\>** | Kongsi data antara thread dengan selamat | `main.rs` — `ban_list` dan `fail_counter` |
| **Lifetimes** | `&str` selamat, zero-copy parsing | `log_entry.rs` — `LogEntry<'a>` |

---

> **Tip Belajar:** Cuba tukar `&self` kepada `&mut self` pada `is_banned()` dan
> lihat apa ralat yang Rust beri. Cuba buang `'a` dari `LogEntry` dan baca
> mesej ralat. Rust compiler adalah guru terbaik anda!