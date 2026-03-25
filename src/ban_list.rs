// ═══════════════════════════════════════════════════════════════
// KONSEP 1: OWNERSHIP
// ═══════════════════════════════════════════════════════════════
// BanList MEMILIKI HashMap `banned`.
// Bila BanList dibuang (drop), HashMap itu turut dibuang sekali.
// Tiada siapa lain boleh "pegang" HashMap yang sama — satu pemilik sahaja.
//
// KONSEP 2: BORROWING
// ═══════════════════════════════════════════════════════════════
// Method yang perlu TULIS guna &mut self (pinjam boleh ubah).
// Method yang hanya BACA guna &self (pinjam baca sahaja).
// Parameter ip guna &str (pinjam string, bukan ambil ownership).

use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct BanList {
    // HashMap<String, Instant>:
    //   key   = IP address (String — BanList owns ini)
    //   value = masa IP tu kena ban (Instant = titik masa)
    banned: HashMap<String, Instant>,

    // Berapa lama ban berkuat kuasa sebelum tamat tempoh
    ban_duration: Duration,
}

impl BanList {
    // Fungsi konstruktor — buat BanList baru dengan senarai kosong
    // `ban_duration` diambil sebagai nilai (ownership pindah masuk)
    pub fn new(ban_duration: Duration) -> Self {
        BanList {
            banned: HashMap::new(), // senarai ban mula kosong
            ban_duration,           // shorthand untuk ban_duration: ban_duration
        }
    }

    // &mut self — kita perlu TULIS ke HashMap, jadi perlukan mutable borrow
    // &str — kita hanya BACA ip, tidak perlu ambil ownership
    pub fn ban(&mut self, ip: &str) {
        println!("[BAN]  {} diblok", ip);
        // ip.to_string() — buat salinan String baru sebagai key HashMap
        // (HashMap perlu own key-nya, tidak boleh simpan &str sahaja)
        // Instant::now() — rekod masa tepat ketika ban berlaku
        self.banned.insert(ip.to_string(), Instant::now());
    }

    // &self — hanya BACA, tiada pengubahan, jadi shared borrow mencukupi
    // Ini membenarkan beberapa thread baca serentak (kalau tanpa Mutex)
    pub fn is_banned(&self, ip: &str) -> bool {
        match self.banned.get(ip) {
            // IP ada dalam senarai — semak sama ada tempoh ban masih belum tamat
            // .elapsed() = masa yang dah berlalu sejak Instant tu dicipta
            Some(banned_at) => banned_at.elapsed() < self.ban_duration,

            // IP tiada dalam senarai — tidak diblok
            None => false,
        }
    }

    // &mut self — kita akan BUANG entri dari HashMap, perlu mutable borrow
    pub fn unban_expired(&mut self) {
        // Salin duration ke variable tempatan supaya closure boleh capture
        // tanpa perlu borrow `self` (Rust tidak benarkan borrow sebahagian self
        // dalam closure yang juga hold borrow ke self.banned)
        let duration = self.ban_duration;

        // .retain() — kekalkan HANYA entri yang closure pulangkan `true`
        // Entri yang pulangkan `false` akan dibuang secara automatik
        self.banned.retain(|ip, banned_at| {
            let still_banned = banned_at.elapsed() < duration;

            // Kalau ban dah tamat, cetak mesej sebelum entri dibuang
            if !still_banned {
                println!("[UNBAN] {} dibebaskan", ip);
            }

            // Nilai bool ini yang tentukan sama ada entri dikekalkan atau dibuang
            still_banned
        });
    }
}
