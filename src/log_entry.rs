// ═══════════════════════════════════════════════════════════════
// KONSEP 4: LIFETIMES
// ═══════════════════════════════════════════════════════════════
// Lifetime ('a) memberitahu Rust: "ip dan action dalam LogEntry
// hidup SELAGI string asal (line) hidup."
//
// Tanpa lifetime, Rust tak tahu berapa lama &str tu selamat
// digunakan — ia akan tolak kod kita semasa compile.
//
// Kebaikan: tiada salinan string dibuat (zero copy).
// ip dan action hanya "tunjuk" ke bahagian dalam string asal.

pub struct LogEntry<'a> {
    // &'a str bermaksud: "slice ini pinjam dari string yang hidup
    // selama lifetime 'a" — bukan String baru, tiada peruntukan heap
    pub ip: &'a str,
    pub action: &'a str,
}

impl<'a> LogEntry<'a> {
    // Fungsi parse menerima &'a str dan pulangkan LogEntry<'a>
    // — bermakna LogEntry TIDAK BOLEH hidup lebih lama dari `line`
    pub fn parse(line: &'a str) -> Option<LogEntry<'a>> {
        // Format log yang dijangka: "FAILED ssh 192.168.1.1"
        //                       atau "OK    ssh 10.0.0.1"

        // split_whitespace() pisahkan string ikut ruang putih
        // dan pulangkan iterator — tiada Vector dibuat
        let mut parts = line.split_whitespace();

        // .next()? ambil token seterusnya dari iterator
        // Tanda ? bermaksud: jika None (baris kosong/format salah),
        // terus pulangkan None dari fungsi ini
        let action = parts.next()?; // token 1: "FAILED" atau "OK"
        let _service = parts.next()?; // token 2: "ssh" — kita skip, guna _ supaya Rust tak bagi amaran
        let ip = parts.next()?; // token 3: "192.168.1.1"

        // Bungkus dalam Some(...) — parse berjaya
        Some(LogEntry { ip, action })
    }
}
