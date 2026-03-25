// Fail2Ban Clone — Skeleton
// Konsep 1: Ownership    → BanList owns data-nya
// Konsep 2: Borrowing    → method guna &self / &mut self
// Konsep 3: Arc<Mutex<T>> → share state antara threads dengan selamat
// Konsep 4: Lifetimes    → LogEntry pinjam slice dari string asal

// Isytihar modul — Rust akan cari fail ban_list.rs, fail_counter.rs, log_entry.rs
mod ban_list;
mod fail_counter;
mod log_entry;

// Bawa masuk struct dari setiap modul ke skop ini
use ban_list::BanList;
use fail_counter::FailCounter;
use log_entry::LogEntry;

// Arc + Mutex untuk kongsi state antara threads
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // ── Konsep 3: Arc<Mutex<T>> ─────────────────────────────────────────────
    //
    // Arc::new(Mutex::new(...)) — bungkus data dalam dua lapisan:
    //   Lapisan dalam: Mutex<BanList> — lindungi akses dengan lock
    //   Lapisan luar:  Arc<...>       — benarkan banyak pemilik (reference count)
    //
    // Bila Arc di-clone, reference count naik — tiada data disalin.
    // Data sebenar dibuang hanya bila SEMUA Arc clone dibuang.
    let ban_list = Arc::new(Mutex::new(BanList::new(Duration::from_secs(10))));
    let fail_counter = Arc::new(Mutex::new(FailCounter::new(3)));

    // Arc::clone(&ban_list) — buat "pointer" kedua ke BanList yang SAMA
    // (bukan salinan BanList — hanya reference count dinaikkan)
    // Pointer kedua ini akan dihantar masuk ke monitor thread
    let ban_list_monitor = Arc::clone(&ban_list);

    // ── Thread monitor ───────────────────────────────────────────────────────
    // thread::spawn — jalankan closure dalam thread berasingan
    // `move` — closure AMBIL ownership ban_list_monitor (Arc)
    //          kerana thread mungkin hidup lebih lama dari skop luar
    let monitor = thread::spawn(move || {
        for _ in 0..5 {
            // Tidur 3 saat sebelum setiap semakan
            thread::sleep(Duration::from_secs(3));

            // .lock() — minta lock pada Mutex, akan tunggu kalau thread lain sedang guna
            // .unwrap() — panik kalau Mutex dalam keadaan "poisoned" (thread lain panik semasa pegang lock)
            // `mut bl` — MutexGuard yang berlaku seperti &mut BanList
            // Lock dilepaskan secara automatik bila `bl` keluar dari skop (RAII)
            let mut bl = ban_list_monitor.lock().unwrap();
            bl.unban_expired();
        }
        // bl dibuang di sini — lock dilepaskan
    });

    // ── Simulasi log lines ───────────────────────────────────────────────────
    // Dalam sistem sebenar, baris ini datang dari fail log (e.g. /var/log/auth.log)
    let fake_logs = vec![
        "FAILED ssh 192.168.1.1",
        "FAILED ssh 192.168.1.1",
        "FAILED ssh 192.168.1.1", // cubaan ke-3 — cecah threshold, kena ban
        "FAILED ssh 10.0.0.5",
        "OK    ssh 172.16.0.1",   // login berjaya — tiada tindakan
        "FAILED ssh 10.0.0.5",
        "FAILED ssh 10.0.0.5",    // cubaan ke-3 — cecah threshold, kena ban
    ];

    for line in &fake_logs {
        // &fake_logs — pinjam Vec, tidak ambil ownership
        // `line` ialah &&str di sini, auto-deref jadi &str

        // ── Konsep 4: Lifetime ───────────────────────────────────────────────
        // LogEntry::parse(line) — entry hanya pinjam slice dari `line`
        // `entry` tidak boleh hidup lebih lama dari `line`
        // if let Some(...) — skip baris yang gagal di-parse (format salah)
        if let Some(entry) = LogEntry::parse(line) {

            // ── Konsep 2: Borrowing dengan skop blok {} ──────────────────────
            // Kita guna blok {} untuk pastikan lock dilepaskan SEBELUM
            // kita cuba lock mutex lain — elak deadlock
            let already_banned = {
                let bl = ban_list.lock().unwrap(); // lock diambil
                bl.is_banned(entry.ip)             // baca sahaja (&self)
                // bl dibuang di sini — lock dilepaskan sebelum blok seterusnya
            };

            // Kalau IP dah diblok, langkau terus ke log line seterusnya
            if already_banned {
                println!("[SKIP] {} dah diblok, abaikan", entry.ip);
                continue;
            }

            if entry.action == "FAILED" {
                // Rekod cubaan gagal — dalam blok tersendiri supaya lock fc
                // dilepaskan sebelum kita cuba lock ban_list di bawah
                let should_ban = {
                    let mut fc = fail_counter.lock().unwrap();
                    fc.record_fail(entry.ip) // pulangkan bool
                    // lock fc dilepaskan di sini
                };

                if should_ban {
                    // Dua lock berasingan — tidak pegang kedua-duanya serentak
                    // (pegang dua Mutex serentak boleh sebabkan deadlock)
                    {
                        let mut bl = ban_list.lock().unwrap();
                        bl.ban(entry.ip);
                    } // lock ban_list dilepaskan

                    {
                        let mut fc = fail_counter.lock().unwrap();
                        fc.reset(entry.ip); // buang rekod supaya kiraan mula semula
                    } // lock fail_counter dilepaskan
                }
            }
        }
    }

    // Tunggu monitor thread selesai semua 5 kitaran sebelum program tamat
    // Tanpa .join(), program mungkin tamat dan thread dibunuh paksa
    monitor.join().unwrap();
    println!("\nSiap.");
}
