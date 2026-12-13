//! Konverter satuan sederhana berbahasa Indonesia.
//!
//! Mendukung panjang, berat, volume, waktu, dan suhu.
//! Contoh: `konverter-satuan 100 cm m` -> `100 cm = 1 m`

use std::env;
use std::process::ExitCode;

/// Satuan linear: (nama kanonis, kategori, faktor ke satuan dasar kategori).
/// Satuan dasar: meter, gram, mililiter, detik.
const SATUAN: &[(&str, &str, f64)] = &[
    // panjang (dasar: meter)
    ("mm", "panjang", 0.001),
    ("cm", "panjang", 0.01),
    ("m", "panjang", 1.0),
    ("km", "panjang", 1000.0),
    ("inci", "panjang", 0.0254),
    ("kaki", "panjang", 0.3048),
    ("yard", "panjang", 0.9144),
    ("mil", "panjang", 1609.344),
    // berat (dasar: gram)
    ("mg", "berat", 0.001),
    ("g", "berat", 1.0),
    ("ons", "berat", 100.0),
    ("kg", "berat", 1000.0),
    ("kuintal", "berat", 100_000.0),
    ("ton", "berat", 1_000_000.0),
    ("pon", "berat", 453.59237),
    // volume (dasar: mililiter)
    ("ml", "volume", 1.0),
    ("l", "volume", 1000.0),
    ("galon", "volume", 3785.411784),
    // waktu (dasar: detik)
    ("detik", "waktu", 1.0),
    ("menit", "waktu", 60.0),
    ("jam", "waktu", 3600.0),
    ("hari", "waktu", 86_400.0),
    ("minggu", "waktu", 604_800.0),
];

/// Nama lain yang diterima, dipetakan ke nama kanonis.
fn kanonis(satuan: &str) -> String {
    let s = satuan.trim().to_lowercase();
    let hasil = match s.as_str() {
        "meter" => "m",
        "sentimeter" | "centimeter" => "cm",
        "milimeter" => "mm",
        "kilometer" => "km",
        "inch" | "in" => "inci",
        "feet" | "ft" => "kaki",
        "gram" => "g",
        "kilogram" => "kg",
        "liter" => "l",
        "mililiter" => "ml",
        "celsius" | "celcius" | "c" => "celsius",
        "fahrenheit" | "f" => "fahrenheit",
        "kelvin" | "k" => "kelvin",
        lain => lain,
    };
    hasil.to_string()
}

fn cari(satuan: &str) -> Option<(&'static str, &'static str, f64)> {
    SATUAN.iter().copied().find(|(nama, _, _)| *nama == satuan)
}

fn ke_celsius(nilai: f64, dari: &str) -> f64 {
    match dari {
        "fahrenheit" => (nilai - 32.0) * 5.0 / 9.0,
        "kelvin" => nilai - 273.15,
        _ => nilai,
    }
}

fn dari_celsius(nilai: f64, ke: &str) -> f64 {
    match ke {
        "fahrenheit" => nilai * 9.0 / 5.0 + 32.0,
        "kelvin" => nilai + 273.15,
        _ => nilai,
    }
}

fn adalah_suhu(satuan: &str) -> bool {
    matches!(satuan, "celsius" | "fahrenheit" | "kelvin")
}

/// Konversi `nilai` dari satuan `dari` ke satuan `ke`.
fn konversi(nilai: f64, dari: &str, ke: &str) -> Result<f64, String> {
    let dari = kanonis(dari);
    let ke = kanonis(ke);

    if adalah_suhu(&dari) || adalah_suhu(&ke) {
        if !(adalah_suhu(&dari) && adalah_suhu(&ke)) {
            return Err("suhu hanya bisa dikonversi ke satuan suhu lain".into());
        }
        return Ok(dari_celsius(ke_celsius(nilai, &dari), &ke));
    }

    let (_, kategori_dari, faktor_dari) =
        cari(&dari).ok_or_else(|| format!("satuan '{dari}' tidak dikenal, coba 'daftar'"))?;
    let (_, kategori_ke, faktor_ke) =
        cari(&ke).ok_or_else(|| format!("satuan '{ke}' tidak dikenal, coba 'daftar'"))?;
    if kategori_dari != kategori_ke {
        return Err(format!(
            "tidak bisa konversi {kategori_dari} ({dari}) ke {kategori_ke} ({ke})"
        ));
    }
    Ok(nilai * faktor_dari / faktor_ke)
}

/// Tampilkan angka tanpa nol berlebih di belakang koma.
fn rapikan(nilai: f64) -> String {
    if nilai == nilai.trunc() && nilai.abs() < 1e15 {
        return format!("{}", nilai as i64);
    }
    let teks = format!("{nilai:.6}");
    teks.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn daftar_satuan() {
    println!("Satuan yang didukung:");
    for kategori in ["panjang", "berat", "volume", "waktu"] {
        let nama: Vec<&str> = SATUAN
            .iter()
            .filter(|(_, k, _)| *k == kategori)
            .map(|(n, _, _)| *n)
            .collect();
        println!("- {kategori}: {}", nama.join(", "));
    }
    println!("- suhu: celsius, fahrenheit, kelvin");
}

fn bantuan() {
    println!(
        "Konverter Satuan\n\n\
         Cara pakai:\n  \
         konverter-satuan <nilai> <dari> <ke>\n  \
         konverter-satuan daftar\n\n\
         Contoh:\n  \
         konverter-satuan 100 cm m\n  \
         konverter-satuan 2,5 kg gram\n  \
         konverter-satuan 36 celsius fahrenheit"
    );
}

fn jalankan(args: &[String]) -> Result<(), String> {
    match args.first().map(|s| s.as_str()) {
        None | Some("bantuan") | Some("--help") | Some("-h") => {
            bantuan();
            Ok(())
        }
        Some("daftar") => {
            daftar_satuan();
            Ok(())
        }
        Some(_) => {
            if args.len() != 3 {
                return Err("format: konverter-satuan <nilai> <dari> <ke>".into());
            }
            // Terima koma sebagai pemisah desimal ala Indonesia.
            let nilai: f64 = args[0]
                .replace(',', ".")
                .parse()
                .map_err(|_| format!("'{}' bukan angka yang valid", args[0]))?;
            let hasil = konversi(nilai, &args[1], &args[2])?;
            println!(
                "{} {} = {} {}",
                rapikan(nilai),
                kanonis(&args[1]),
                rapikan(hasil),
                kanonis(&args[2])
            );
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match jalankan(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(pesan) => {
            eprintln!("Error: {pesan}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dekat(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn panjang_dan_berat() {
        assert!(dekat(konversi(100.0, "cm", "m").unwrap(), 1.0));
        assert!(dekat(konversi(1.0, "km", "m").unwrap(), 1000.0));
        assert!(dekat(konversi(2.5, "kg", "gram").unwrap(), 2500.0));
        assert!(dekat(konversi(1.0, "ons", "g").unwrap(), 100.0));
        assert!(dekat(konversi(12.0, "inci", "kaki").unwrap(), 1.0));
    }

    #[test]
    fn volume_dan_waktu() {
        assert!(dekat(konversi(1.0, "l", "ml").unwrap(), 1000.0));
        assert!(dekat(konversi(2.0, "jam", "menit").unwrap(), 120.0));
        assert!(dekat(konversi(1.0, "hari", "jam").unwrap(), 24.0));
    }

    #[test]
    fn suhu() {
        assert!(dekat(konversi(100.0, "celsius", "fahrenheit").unwrap(), 212.0));
        assert!(dekat(konversi(32.0, "fahrenheit", "celsius").unwrap(), 0.0));
        assert!(dekat(konversi(0.0, "celsius", "kelvin").unwrap(), 273.15));
        assert!(dekat(konversi(36.0, "c", "f").unwrap(), 96.8));
    }

    #[test]
    fn kategori_beda_dan_satuan_asing_ditolak() {
        assert!(konversi(1.0, "kg", "m").is_err());
        assert!(konversi(1.0, "celsius", "kg").is_err());
        assert!(konversi(1.0, "parsek", "m").is_err());
    }

    #[test]
    fn format_angka() {
        assert_eq!(rapikan(1.0), "1");
        assert_eq!(rapikan(2.500), "2.5");
        assert_eq!(rapikan(0.0254), "0.0254");
    }
}
