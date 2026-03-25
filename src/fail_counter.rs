// ═══════════════════════════════════════════════════════════════
// KONSEP 3: Arc<Mutex<T>>
// ═══════════════════════════════════════════════════════════════
// FailCounter akan dibungkus dalam Arc<Mutex<FailCounter>> di main.rs
// supaya ia boleh dikongsi selamat antara beberapa thread.
//
// Arc  = Atomic Reference Count — benarkan banyak thread "pegang"
//         pointer ke data yang sama tanpa copy
// Mutex = Mutual Exclusion — pastikan hanya SATU thread boleh akses
//         data pada satu masa (lock/unlock)

use std::collections::HashMap;

pub struct FailCounter {
    // HashMap<String, u32>:
    //   key   = IP address
    //   value = bilangan kali cubaan gagal
    counts: HashMap<String, u32>,

    // Berapa kali gagal sebelum IP kena ban
    threshold: u32,
}

impl FailCounter {
    // Buat FailCounter baru — threshold ialah had maksimum cubaan gagal
    pub fn new(threshold: u32) -> Self {
        FailCounter {
            counts: HashMap::new(), // semua IP bermula dengan 0 cubaan
            threshold,
        }
    }

    // Rekod satu cubaan gagal untuk IP ini
    // Pulangkan true kalau IP dah cecah threshold (perlu diblok)
    pub fn record_fail(&mut self, ip: &str) -> bool {
        // .entry() — cari key ip dalam HashMap
        // .or_insert(0) — kalau tiada, masukkan nilai 0 dulu
        // Pulangkan &mut u32 (mutable reference ke nilai dalam HashMap)
        let count = self.counts.entry(ip.to_string()).or_insert(0);

        // Deref dengan * untuk tambah nilai sebenar (bukan pointer)
        *count += 1;

        println!("[FAIL] {} — cubaan ke-{}", ip, count);

        // Bandingkan kiraan semasa dengan threshold
        // Kalau sama atau lebih — pulangkan true (masa untuk ban)
        *count >= self.threshold
    }

    // Buang rekod IP ini dari counter (dipanggil selepas IP kena ban)
    // Supaya kiraan tidak terus berkumpul selepas IP diblok
    pub fn reset(&mut self, ip: &str) {
        self.counts.remove(ip);
    }
}
