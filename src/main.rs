use std::io::{self, BufRead, Write};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Province {
    code: &'static str,
    name: &'static str,
    cities: &'static [(&'static str, &'static str)],
}

const REGIONS: &[Province] = &[
    Province {
        code: "11",
        name: "ACEH",
        cities: &[("01", "KAB. ACEH SELATAN"), ("71", "KOTA BANDA ACEH")],
    },
    Province {
        code: "12",
        name: "SUMATERA UTARA",
        cities: &[("71", "KOTA MEDAN"), ("75", "KOTA BINJAI")],
    },
    Province {
        code: "13",
        name: "SUMATERA BARAT",
        cities: &[("71", "KOTA PADANG"), ("75", "KOTA BUKITTINGGI")],
    },
    Province {
        code: "31",
        name: "DKI JAKARTA",
        cities: &[
            ("71", "JAKARTA SELATAN"),
            ("72", "JAKARTA TIMUR"),
            ("73", "JAKARTA PUSAT"),
            ("74", "JAKARTA BARAT"),
            ("75", "JAKARTA UTARA"),
        ],
    },
    Province {
        code: "32",
        name: "JAWA BARAT",
        cities: &[
            ("73", "KOTA BANDUNG"),
            ("75", "KOTA BEKASI"),
            ("76", "KOTA DEPOK"),
        ],
    },
    Province {
        code: "33",
        name: "JAWA TENGAH",
        cities: &[("74", "KOTA SEMARANG"), ("72", "KOTA SURAKARTA")],
    },
    Province {
        code: "34",
        name: "DI YOGYAKARTA",
        cities: &[("71", "KOTA YOGYAKARTA"), ("04", "SLEMAN")],
    },
    Province {
        code: "35",
        name: "JAWA TIMUR",
        cities: &[("78", "KOTA SURABAYA"), ("73", "KOTA MALANG")],
    },
    Province {
        code: "51",
        name: "BALI",
        cities: &[("71", "KOTA DENPASAR")],
    },
    Province {
        code: "73",
        name: "SULAWESI SELATAN",
        cities: &[("71", "KOTA MAKASSAR")],
    },
];

struct Rng {
    state: u64,
}

impl Rng {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let pid = std::process::id() as u64;
        let mut seed = nanos ^ (pid.wrapping_mul(0xBF58_476D_1CE4_E5B9));
        if seed == 0 {
            seed = 0x9E37_79B9_7F4A_7C15;
        }
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        // SplitMix64
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn gen_range(&mut self, min: u64, max_inclusive: u64) -> u64 {
        let span = max_inclusive - min + 1;
        min + (self.next_u64() % span)
    }
}

/// Converts days since Unix epoch (1970-01-01) to (year, month, day) using
/// Howard Hinnant's civil-from-days algorithm.
fn civil_from_days(days_since_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

fn current_epoch_days() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs.div_euclid(86_400)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Gender {
    Male,
    Female,
}

struct NikData {
    nik: String,
    prov_code: &'static str,
    region: String,
    gender: &'static str,
    dob: String,
}

struct KtpGenerator {
    rng: Rng,
}

impl KtpGenerator {
    fn new() -> Self {
        Self { rng: Rng::new() }
    }

    fn pick_province(&mut self) -> &'static Province {
        let idx = self.rng.gen_range(0, (REGIONS.len() - 1) as u64) as usize;
        &REGIONS[idx]
    }

    fn generate_nik(&mut self) -> NikData {
        let prov = self.pick_province();
        let city_idx = self.rng.gen_range(0, (prov.cities.len() - 1) as u64) as usize;
        let (city_code, city_name) = prov.cities[city_idx];
        let dist_code = self.rng.gen_range(1, 20);

        // Random DOB between 17 and 60 years ago
        let age = self.rng.gen_range(17, 60) as i32;
        let today_days = current_epoch_days();
        let (cur_year, cur_month, cur_day) = civil_from_days(today_days);
        let dob_year = cur_year - age;
        let dob_month = cur_month;
        let dob_day = cur_day;

        let gender = if self.rng.gen_range(0, 1) == 1 {
            Gender::Male
        } else {
            Gender::Female
        };

        let nik_day = match gender {
            Gender::Male => dob_day,
            Gender::Female => dob_day + 40,
        };

        let serial = self.rng.gen_range(1, 9999);
        let nik = format!(
            "{}{}{:02}{:02}{:02}{:02}{:04}",
            prov.code,
            city_code,
            dist_code,
            nik_day,
            dob_month,
            dob_year.rem_euclid(100),
            serial
        );

        NikData {
            nik,
            prov_code: prov.code,
            region: format!("{} - {}", prov.name, city_name),
            gender: match gender {
                Gender::Male => "Laki-laki",
                Gender::Female => "Perempuan",
            },
            dob: format!("{:02}-{:02}-{:04}", dob_day, dob_month, dob_year),
        }
    }

    fn generate_kk(&mut self, prov_code: Option<&str>) -> String {
        let prov = match prov_code {
            Some(code) => REGIONS
                .iter()
                .find(|p| p.code == code)
                .unwrap_or_else(|| self.pick_province()),
            None => self.pick_province(),
        };
        let city_idx = self.rng.gen_range(0, (prov.cities.len() - 1) as u64) as usize;
        let (city_code, _) = prov.cities[city_idx];
        let dist_code = self.rng.gen_range(1, 20);

        // Random issuance date in the last 0..=1000 days
        let days_ago = self.rng.gen_range(0, 1000) as i64;
        let (year, month, day) = civil_from_days(current_epoch_days() - days_ago);
        let serial = self.rng.gen_range(1, 9999);

        format!(
            "{}{}{:02}{:02}{:02}{:02}{:04}",
            prov.code,
            city_code,
            dist_code,
            day,
            month,
            year.rem_euclid(100),
            serial
        )
    }

    fn run(&mut self) {
        self.clear_screen();
        self.print_header();

        let stdin = io::stdin();
        let mut lines = stdin.lock().lines();

        loop {
            println!("\n\x1b[1;33m[ MENU UTAMA ]\x1b[0m");
            println!("1. Generate 1 Pair (NIK & KK)");
            println!("2. Generate Bulk Pairs");
            println!("3. About & Disclaimer");
            println!("0. Exit");
            print!("\n\x1b[1;32mPilihan > \x1b[0m");
            let _ = io::stdout().flush();

            let choice = match lines.next() {
                Some(Ok(line)) => line.trim().to_string(),
                _ => break,
            };

            match choice.as_str() {
                "1" => self.show_single(),
                "2" => {
                    print!("Jumlah data: ");
                    let _ = io::stdout().flush();
                    let qty_str = match lines.next() {
                        Some(Ok(line)) => line.trim().to_string(),
                        _ => break,
                    };
                    match qty_str.parse::<usize>() {
                        Ok(qty) => self.show_bulk(qty),
                        Err(_) => println!("\nInvalid quantity."),
                    }
                }
                "3" => {
                    self.show_about(&mut lines);
                }
                "0" => {
                    println!("\nExiting...");
                    break;
                }
                _ => println!("\nInvalid choice."),
            }
        }
    }

    fn show_single(&mut self) {
        let data = self.generate_nik();
        let kk = self.generate_kk(Some(data.prov_code));

        println!("\n\x1b[1;36m[ RESULT ]\x1b[0m");
        println!("NIK    : {}", data.nik);
        println!("KK     : {}", kk);
        println!(
            "Detail : {} | {} | {}",
            data.region, data.gender, data.dob
        );
        println!("--------------------------------------------------");
    }

    fn show_bulk(&mut self, qty: usize) {
        println!("\n\x1b[1;36m[ BULK RESULT - {} Data ]\x1b[0m", qty);
        for _ in 0..qty {
            let data = self.generate_nik();
            let kk = self.generate_kk(Some(data.prov_code));
            println!("{} | {}", data.nik, kk);
        }
        println!("\nSuccess generated {} data.", qty);
    }

    fn show_about<B: BufRead>(&self, lines: &mut io::Lines<B>) {
        self.clear_screen();
        self.print_header();
        println!("\n\x1b[1;31m[ IMPORTANT DISCLAIMER ]\x1b[0m");
        println!("Tools ini hanya untuk tujuan EDUKASI dan TESTING (Dummy Data).");
        println!("Data yang dihasilkan adalah random matematis dan TIDAK TERDAFTAR di Dukcapil.");
        println!("Dilarang keras menyalahgunakan untuk tindakan kriminal/ilegal.\n");
        print!("Tekan Enter untuk kembali...");
        let _ = io::stdout().flush();
        let _ = lines.next();
        self.clear_screen();
        self.print_header();
    }

    fn print_header(&self) {
        println!("\x1b[1;34m");
        println!("==================================================");
        println!("      GENERATOR IDENTITAS DUMMY (KTP & KK)        ");
        println!("         Powerfull & Unlimited Generator          ");
        println!("         Recode by Z3R0-K x Mari Partner          ");
        println!("==================================================");
        println!("\x1b[0m");
    }

    fn clear_screen(&self) {
        if cfg!(target_os = "windows") {
            let _ = Command::new("cmd").args(["/C", "cls"]).status();
        } else {
            let _ = Command::new("clear").status();
        }
    }
}

fn main() {
    let mut app = KtpGenerator::new();
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_nik_and_kk_have_16_digits() {
        let mut gen = KtpGenerator::new();
        for _ in 0..50 {
            let nik_data = gen.generate_nik();
            assert_eq!(nik_data.nik.len(), 16);
            assert!(nik_data.nik.chars().all(|c| c.is_ascii_digit()));

            let kk = gen.generate_kk(Some(nik_data.prov_code));
            assert_eq!(kk.len(), 16);
            assert!(kk.chars().all(|c| c.is_ascii_digit()));
            assert_eq!(&kk[0..2], nik_data.prov_code);
        }
    }

    #[test]
    fn civil_from_days_epoch_and_leap_day() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19782), (2024, 2, 29));
    }
}
