use std::io::{self, Write};

/// ====== KONSTANTA (const) ======
const BASE_ALLOWANCE: f64 = 54_000_000.0;      // PTKP dasar (contoh)
const SPOUSE_ALLOWANCE: f64 = 4_500_000.0;     // Tambahan untuk status menikah
const DEPENDENT_ALLOWANCE: f64 = 4_500_000.0;  // Tambahan per tanggungan
const MAX_DEPENDENTS: u8 = 3;                  // Maksimal tanggungan yang dihitung

/// ====== ENUM UNTUK STATUS WAJIB PAJAK ======
#[derive(Debug, Clone, Copy)]
enum TaxPayerStatus {
    Single,
    Married,
    MarriedWithDependents(u8), // jumlah tanggungan
}

/// ====== STRUCT UNTUK BRACKET PAJAK ======
#[derive(Debug, Clone, Copy)]
struct TaxBracket {
    up_to: f64, // batas atas bracket (dari awal)
    rate: f64,  // tarif pajak, misal 0.05 = 5%
}

/// Array konstanta untuk bracket pajak progresif.
/// Contoh (sederhana, bukan angka resmi):
/// - 0  –  60 jt   : 5%
/// - 60 – 250 jt   : 15%
/// - 250 – 500 jt  : 25%
/// - > 500 jt      : 30%
const TAX_BRACKETS: [TaxBracket; 4] = [
    TaxBracket { up_to: 60_000_000.0, rate: 0.05 },
    TaxBracket { up_to: 250_000_000.0, rate: 0.15 },
    TaxBracket { up_to: 500_000_000.0, rate: 0.25 },
    TaxBracket { up_to: f64::INFINITY, rate: 0.30 },
];

/// ====== STRUCT UNTUK INPUT & HASIL PERHITUNGAN ======
struct TaxCalculationInput {
    annual_income: f64,
    status: TaxPayerStatus,
}

struct TaxCalculationResult {
    taxable_income: f64,
    tax_amount: f64,
    effective_rate: f64, // pajak / penghasilan
}

fn main() {
    println!("===================================");
    println!("       KALKULATOR PAJAK RUST");
    println!("    (contoh: struct / enum / const)");
    println!("===================================\n");

    let income = read_f64("Masukkan penghasilan bruto setahun (Rp): ");

    let status = read_taxpayer_status();

    let input = TaxCalculationInput {
        annual_income: income,
        status,
    };

    let result = calculate_tax(input);

    println!("\n=== Hasil Perhitungan ===");
    println!("Status wajib pajak : {}", status_to_string(&status));
    println!("Penghasilan bruto  : Rp {:.2}", income);
    println!("PKP (kena pajak)   : Rp {:.2}", result.taxable_income);
    println!("Pajak terutang     : Rp {:.2}", result.tax_amount);
    println!("Tarif efektif      : {:.2}%", result.effective_rate * 100.0);
}

/// Hitung pajak berdasarkan input (struct) dan kembalikan struct hasil.
fn calculate_tax(input: TaxCalculationInput) -> TaxCalculationResult {
    let allowance = calc_allowance(&input.status);
    let taxable_income = (input.annual_income - allowance).max(0.0);

    let tax_amount = compute_progressive_tax(taxable_income);

    let effective_rate = if input.annual_income <= 0.0 {
        0.0
    } else {
        tax_amount / input.annual_income
    };

    TaxCalculationResult {
        taxable_income,
        tax_amount,
        effective_rate,
    }
}

/// Hitung total PTKP berdasarkan status (menggunakan enum).
fn calc_allowance(status: &TaxPayerStatus) -> f64 {
    match *status {
        TaxPayerStatus::Single => BASE_ALLOWANCE,
        TaxPayerStatus::Married => BASE_ALLOWANCE + SPOUSE_ALLOWANCE,
        TaxPayerStatus::MarriedWithDependents(n) => {
            let dep = n.min(MAX_DEPENDENTS);
            BASE_ALLOWANCE + SPOUSE_ALLOWANCE + DEPENDENT_ALLOWANCE * dep as f64
        }
    }
}

/// Hitung pajak progresif berdasarkan TAX_BRACKETS.
fn compute_progressive_tax(taxable_income: f64) -> f64 {
    let mut remaining = taxable_income;
    let mut last_limit = 0.0;
    let mut tax = 0.0;

    for bracket in TAX_BRACKETS.iter() {
        if remaining <= 0.0 {
            break;
        }

        let bracket_span = bracket.up_to - last_limit;
        if bracket_span <= 0.0 {
            continue;
        }

        let amount_in_bracket = remaining.min(bracket_span);
        tax += amount_in_bracket * bracket.rate;
        remaining -= amount_in_bracket;
        last_limit = bracket.up_to;
    }

    tax
}

/// Baca angka f64 dari stdin dengan validasi sederhana.
fn read_f64(prompt: &str) -> f64 {
    loop {
        let line = read_line(prompt);
        // izinkan pemisah underscore, misal 100_000_000
        let normalized = line.replace('_', "");
        match normalized.parse::<f64>() {
            Ok(v) if v >= 0.0 => return v,
            Ok(_) => {
                println!("Nilai harus >= 0. Coba lagi.");
            }
            Err(_) => {
                println!("Input bukan angka yang valid. Coba lagi.");
            }
        }
    }
}

/// Baca status wajib pajak dari pilihan user.
fn read_taxpayer_status() -> TaxPayerStatus {
    println!("\nPilih status wajib pajak:");
    println!(" 1. Lajang");
    println!(" 2. Menikah tanpa tanggungan");
    println!(" 3. Menikah dengan tanggungan");

    loop {
        let line = read_line("Masukkan pilihan (1/2/3): ");
        match line.as_str() {
            "1" => return TaxPayerStatus::Single,
            "2" => return TaxPayerStatus::Married,
            "3" => {
                let dep_line = read_line("Jumlah tanggungan (0-3): ");
                let dep: u8 = match dep_line.parse() {
                    Ok(v) => v,
                    Err(_) => {
                        println!("Input tidak valid, diasumsikan 0 tanggungan.");
                        0
                    }
                };
                return TaxPayerStatus::MarriedWithDependents(dep.min(MAX_DEPENDENTS));
            }
            _ => println!("Pilihan tidak dikenal, coba lagi."),
        }
    }
}

/// Helper untuk baca string satu baris dari stdin.
fn read_line(prompt: &str) -> String {
    let mut input = String::new();
    loop {
        print!("{prompt}");
        io::stdout().flush().expect("gagal flush stdout");

        input.clear();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Gagal membaca input, coba lagi.");
            continue;
        }

        let trimmed = input.trim();
        if trimmed.is_empty() {
            println!("Input tidak boleh kosong, coba lagi.");
            continue;
        }

        return trimmed.to_string();
    }
}

/// Ubah enum status menjadi teks yang enak dibaca.
fn status_to_string(status: &TaxPayerStatus) -> String {
    match status {
        TaxPayerStatus::Single => "Lajang".to_string(),
        TaxPayerStatus::Married => "Menikah tanpa tanggungan".to_string(),
        TaxPayerStatus::MarriedWithDependents(n) => {
            format!("Menikah dengan {} tanggungan", n)
        }
    }
}