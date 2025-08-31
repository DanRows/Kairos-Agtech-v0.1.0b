use kairos_common::Language;
use chrono::{DateTime, Utc, NaiveDate, NaiveDateTime};

/// Formats a date string in ISO format to a short readable format
pub fn format_date_short(iso_date: &str, _lang: Language) -> String {
    if let Some(t_pos) = iso_date.find('T') {
        iso_date[..t_pos].to_string()
    } else {
        iso_date.to_string()
    }
}

/// Formats a DateTime to a localized short date format
pub fn format_datetime_short(datetime: &DateTime<Utc>, lang: Language) -> String {
    match lang {
        Language::Spanish | Language::Portuguese => {
            datetime.format("%d/%m/%Y").to_string()
        }
        Language::English => {
            datetime.format("%m/%d/%Y").to_string()
        }
        Language::French | Language::Italian => {
            datetime.format("%d/%m/%Y").to_string()
        }
        Language::German => {
            datetime.format("%d.%m.%Y").to_string()
        }
        _ => {
            datetime.format("%Y-%m-%d").to_string()
        }
    }
}

/// Formats a NaiveDate to a localized short date format
pub fn format_date_localized(date: &NaiveDate, lang: Language) -> String {
    match lang {
        Language::Spanish | Language::Portuguese => {
            date.format("%d/%m/%Y").to_string()
        }
        Language::English => {
            date.format("%m/%d/%Y").to_string()
        }
        Language::French | Language::Italian => {
            date.format("%d/%m/%Y").to_string()
        }
        Language::German => {
            date.format("%d.%m.%Y").to_string()
        }
        _ => {
            date.format("%Y-%m-%d").to_string()
        }
    }
}

/// Formats a DateTime to include time in localized format
pub fn format_datetime_with_time(datetime: &DateTime<Utc>, lang: Language) -> String {
    match lang {
        Language::Spanish | Language::Portuguese => {
            datetime.format("%d/%m/%Y %H:%M").to_string()
        }
        Language::English => {
            datetime.format("%m/%d/%Y %I:%M %p").to_string()
        }
        Language::French | Language::Italian => {
            datetime.format("%d/%m/%Y %H:%M").to_string()
        }
        Language::German => {
            datetime.format("%d.%m.%Y %H:%M").to_string()
        }
        _ => {
            datetime.format("%Y-%m-%d %H:%M").to_string()
        }
    }
}

/// Formats a number with thousands separators according to locale
pub fn format_number(number: f64, lang: Language) -> String {
    let formatted = format!("{:.0}", number);
    let chars: Vec<char> = formatted.chars().collect();
    let mut result = String::new();
    
    for (i, char) in chars.iter().enumerate() {
        if i > 0 && (chars.len() - i) % 3 == 0 {
            match lang {
                Language::English => result.push(','),
                Language::Spanish | Language::Portuguese | Language::French | Language::Italian => result.push('.'),
                Language::German => result.push('.'),
                _ => result.push(','),
            }
        }
        result.push(*char);
    }
    
    result
}

/// Formats a decimal number with proper decimal separators
pub fn format_decimal(number: f64, decimals: usize, lang: Language) -> String {
    let formatted = format!("{:.prec$}", number, prec = decimals);
    
    match lang {
        Language::Spanish | Language::Portuguese | Language::French | Language::Italian => {
            formatted.replace('.', ",")
        }
        Language::German => {
            formatted.replace('.', ",")
        }
        _ => formatted, // English and others use dot
    }
}

/// Formats currency according to locale
pub fn format_currency(amount: f64, lang: Language) -> String {
    let formatted_amount = format_decimal(amount, 2, lang);
    
    match lang {
        Language::Spanish => format!("${}", formatted_amount),
        Language::Portuguese => format!("R$ {}", formatted_amount),
        Language::English => format!("${}", formatted_amount),
        Language::French => format!("{} €", formatted_amount),
        Language::German => format!("{} €", formatted_amount),
        Language::Italian => format!("€ {}", formatted_amount),
        _ => format!("${}", formatted_amount),
    }
}

/// Formats quantity with unit
pub fn format_quantity(quantity: f64, unit: &str, lang: Language) -> String {
    let formatted_qty = format_decimal(quantity, 1, lang);
    format!("{} {}", formatted_qty, unit)
}

/// Utility function to parse ISO date string to NaiveDateTime
pub fn parse_iso_datetime(iso_string: &str) -> Option<NaiveDateTime> {
    // Try different ISO formats
    if let Ok(dt) = NaiveDateTime::parse_from_str(iso_string, "%Y-%m-%dT%H:%M:%S%.fZ") {
        return Some(dt);
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(iso_string, "%Y-%m-%dT%H:%M:%SZ") {
        return Some(dt);
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(iso_string, "%Y-%m-%dT%H:%M:%S") {
        return Some(dt);
    }
    if let Ok(date) = NaiveDate::parse_from_str(iso_string, "%Y-%m-%d") {
        return Some(date.and_hms_opt(0, 0, 0).unwrap_or_default());
    }
    None
}

/// Get month name in the specified language
pub fn get_month_name(month: u32, lang: Language) -> &'static str {
    match lang {
        Language::Spanish => {
            match month {
                1 => "Enero", 2 => "Febrero", 3 => "Marzo", 4 => "Abril",
                5 => "Mayo", 6 => "Junio", 7 => "Julio", 8 => "Agosto",
                9 => "Septiembre", 10 => "Octubre", 11 => "Noviembre", 12 => "Diciembre",
                _ => "Mes inválido"
            }
        }
        Language::Portuguese => {
            match month {
                1 => "Janeiro", 2 => "Fevereiro", 3 => "Março", 4 => "Abril",
                5 => "Maio", 6 => "Junho", 7 => "Julho", 8 => "Agosto",
                9 => "Setembro", 10 => "Outubro", 11 => "Novembro", 12 => "Dezembro",
                _ => "Mês inválido"
            }
        }
        Language::French => {
            match month {
                1 => "Janvier", 2 => "Février", 3 => "Mars", 4 => "Avril",
                5 => "Mai", 6 => "Juin", 7 => "Juillet", 8 => "Août",
                9 => "Septembre", 10 => "Octobre", 11 => "Novembre", 12 => "Décembre",
                _ => "Mois invalide"
            }
        }
        Language::German => {
            match month {
                1 => "Januar", 2 => "Februar", 3 => "März", 4 => "April",
                5 => "Mai", 6 => "Juni", 7 => "Juli", 8 => "August",
                9 => "September", 10 => "Oktober", 11 => "November", 12 => "Dezember",
                _ => "Ungültiger Monat"
            }
        }
        Language::Italian => {
            match month {
                1 => "Gennaio", 2 => "Febbraio", 3 => "Marzo", 4 => "Aprile",
                5 => "Maggio", 6 => "Giugno", 7 => "Luglio", 8 => "Agosto",
                9 => "Settembre", 10 => "Ottobre", 11 => "Novembre", 12 => "Dicembre",
                _ => "Mese non valido"
            }
        }
        _ => { // English and others
            match month {
                1 => "January", 2 => "February", 3 => "March", 4 => "April",
                5 => "May", 6 => "June", 7 => "July", 8 => "August",
                9 => "September", 10 => "October", 11 => "November", 12 => "December",
                _ => "Invalid month"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_date_short() {
        assert_eq!(format_date_short("2025-12-31T10:30:00Z", Language::English), "2025-12-31");
        assert_eq!(format_date_short("2025-12-31", Language::English), "2025-12-31");
    }

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(1234567.0, Language::English), "1,234,567");
        assert_eq!(format_number(1234567.0, Language::Spanish), "1.234.567");
        assert_eq!(format_number(1234567.0, Language::German), "1.234.567");
    }

    #[test]
    fn test_format_decimal() {
        assert_eq!(format_decimal(123.45, 2, Language::English), "123.45");
        assert_eq!(format_decimal(123.45, 2, Language::Spanish), "123,45");
        assert_eq!(format_decimal(123.45, 2, Language::German), "123,45");
    }

    #[test]
    fn test_format_currency() {
        assert_eq!(format_currency(123.45, Language::English), "$123.45");
        assert_eq!(format_currency(123.45, Language::Spanish), "$123,45");
        assert_eq!(format_currency(123.45, Language::Portuguese), "R$ 123,45");
        assert_eq!(format_currency(123.45, Language::French), "123,45 €");
    }
}
