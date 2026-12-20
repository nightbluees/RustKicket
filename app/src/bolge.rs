//! Kullanıcının bölgesi ve dili → sol paneldeki "Önerilen Kanallar" hangi dil(ler)deki yayınlardan gelsin.
//!
//! GİZLİLİK: konum Windows'un "Ülke veya bölge" ayarından bu bilgisayarda okunur. IP'den konum bulan bir hizmete
//! sorulmaz, ülke hiçbir yere gönderilmez; Kick'e yalnızca istenen yayın dili (`language=tr`) gider.

use crate::localization::Dil;

/// Öneri dilleri, öncelik sırasıyla (tekrarsız). İlk dil listeyi doldurmaya yetmezse sıradakine geçilir.
pub fn oneri_dilleri(arayuz: Dil) -> Vec<String> {
    let yerel = sistem_yereli();
    let bolge = std::env::var("RUSTKICKET_TEST_BOLGE").ok().or_else(sistem_bolgesi);
    sirala(arayuz, bolge.as_deref(), yerel.as_deref())
}

/// Sıra: kullanıcının seçtiği arayüz dili → bölgenin dilleri → Windows biçim dili → İngilizce.
/// İngilizce arayüz ilk açılışın varsayılanı olduğu için tercih sayılmaz: Türkiye'de uygulamayı İngilizce
/// bırakan kullanıcı da Türkçe yayınları görür.
fn sirala(arayuz: Dil, bolge: Option<&str>, yerel: Option<&str>) -> Vec<String> {
    let mut diller: Vec<String> = Vec::new();
    let mut ekle = |d: &str| {
        if !d.is_empty() && !diller.iter().any(|x| x == d) {
            diller.push(d.to_string());
        }
    };
    ekle(match arayuz {
        Dil::English => "",
        Dil::Turkce => "tr",
        Dil::Espanol => "es",
        Dil::Portugues => "pt",
        Dil::Rusca => "ru",
        Dil::Arapca => "ar",
    });
    let parcalar: Vec<&str> = yerel.unwrap_or_default().split(['-', '_']).collect();
    // "tr-TR" → TR, "zh-Hant-TW" → TW: bölge ayarı okunamazsa biçim dilindeki ülke kullanılır
    let yerel_bolge = parcalar.iter().skip(1).copied().find(|p| ulke_kodu_mu(p));
    if let Some(b) = bolge.filter(|b| ulke_kodu_mu(b)).or(yerel_bolge) {
        bolge_dilleri(&b.to_ascii_uppercase()).iter().for_each(|d| ekle(d));
    }
    ekle(&match parcalar[0].to_ascii_lowercase().as_str() {
        "nb" | "nn" => "no".to_string(),
        d if (2..=3).contains(&d.len()) && d.bytes().all(|c| c.is_ascii_lowercase()) => d.to_string(),
        _ => String::new(),
    });
    ekle("en");
    diller
}

/// Windows ülke yerine sayısal bölge de verebilir ("001" = Dünya): o, konum sayılmaz
fn ulke_kodu_mu(k: &str) -> bool {
    k.len() == 2 && k.bytes().all(|c| c.is_ascii_alphabetic())
}

/// Ülke kodu (ISO 3166-1) → o ülkede izlenen yayın dilleri, Kick'in dil kodlarıyla (çoğu iki harfli; Hindistan'ın
/// İngilizcesi ayrı: `en-IN`). Listede olmayan ülkede Windows biçim dili kullanılır.
fn bolge_dilleri(ulke: &str) -> &'static [&'static str] {
    match ulke {
        "TR" => &["tr"],
        "AZ" => &["az", "tr", "ru"],
        "CY" => &["el", "tr"],
        "US" | "GB" | "IE" | "AU" | "NZ" => &["en"],
        "CA" => &["en", "fr"],
        "IN" => &["en-IN", "hi"],
        "NP" => &["ne", "hi"],
        "ES" | "MX" | "AR" | "CO" | "CL" | "PE" | "VE" | "EC" | "BO" | "PY" | "UY" | "GT" | "HN" | "SV" | "NI" | "CR" | "PA" | "DO" | "CU" | "PR" => &["es"],
        "BR" | "PT" | "AO" | "MZ" => &["pt"],
        "SA" | "AE" | "QA" | "KW" | "BH" | "OM" | "YE" | "IQ" | "JO" | "SY" | "LB" | "PS" | "EG" | "LY" | "SD" => &["ar"],
        "MA" | "DZ" | "TN" => &["ar", "fr"],
        "RU" | "BY" => &["ru"],
        "KZ" => &["kk", "ru"],
        "UA" => &["uk"],
        "DE" | "AT" | "LI" => &["de"],
        "CH" => &["de", "fr", "it"],
        "FR" | "MC" => &["fr"],
        "BE" => &["nl", "fr"],
        "LU" => &["fr", "de"],
        "NL" => &["nl"],
        "IT" | "SM" => &["it"],
        "PL" => &["pl"],
        "CZ" => &["cs", "sk"],
        "SK" => &["sk", "cs"],
        "HU" => &["hu"],
        "RO" | "MD" => &["ro"],
        "BG" => &["bg"],
        "GR" => &["el"],
        "AL" => &["sq"],
        "RS" | "ME" => &["sr", "hr", "bs"],
        "HR" => &["hr", "sr", "bs"],
        "BA" => &["bs", "hr", "sr"],
        "SE" => &["sv"],
        "NO" => &["no"],
        "DK" => &["da"],
        "FI" => &["fi", "sv"],
        "LT" => &["lt"],
        "LV" => &["lv"],
        "IL" => &["he"],
        "IR" => &["fa"],
        "JP" => &["ja"],
        "KR" => &["ko"],
        "CN" | "TW" | "HK" | "MO" => &["zh"],
        "TH" => &["th"],
        "VN" => &["vi"],
        "ID" => &["id"],
        "PH" => &["fil", "en"],
        "MN" => &["mn"],
        "SO" => &["so"],
        _ => &[],
    }
}

#[cfg(windows)]
fn oku(f: unsafe extern "system" fn(windows_sys::core::PWSTR, i32) -> i32) -> Option<String> {
    let mut t = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
                            // SAFETY: tampon geçerli ve uzunluğu doğru veriliyor; işlev en çok bu kadar yazar, sondaki sıfır dahil uzunluk döner
    let n = unsafe { f(t.as_mut_ptr(), t.len() as i32) };
    let n = usize::try_from(n).ok().filter(|n| (2..=t.len()).contains(n))?;
    Some(String::from_utf16_lossy(&t[..n - 1]))
}

/// Windows Ayarlar → Saat ve dil → "Ülke veya bölge" ("TR")
#[cfg(windows)]
fn sistem_bolgesi() -> Option<String> {
    oku(windows_sys::Win32::Globalization::GetUserDefaultGeoName)
}

/// Windows bölge biçimi ("tr-TR")
#[cfg(windows)]
fn sistem_yereli() -> Option<String> {
    oku(windows_sys::Win32::Globalization::GetUserDefaultLocaleName)
}

#[cfg(not(windows))]
fn sistem_bolgesi() -> Option<String> {
    None
}

#[cfg(not(windows))]
fn sistem_yereli() -> Option<String> {
    std::env::var("LANG").ok().and_then(|l| l.split('.').next().map(str::to_string))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn turkiyede_turkce_once() {
        // Arayüz ilk açılıştaki İngilizcede kalsa da, Windows İngilizce olsa da
        assert_eq!(sirala(Dil::English, Some("TR"), Some("tr-TR")), ["tr", "en"]);
        assert_eq!(sirala(Dil::English, Some("TR"), Some("en-US")), ["tr", "en"]);
        assert_eq!(sirala(Dil::Turkce, Some("TR"), Some("tr-TR")), ["tr", "en"]);
    }

    #[test]
    fn secilen_dil_bolgeden_once() {
        assert_eq!(sirala(Dil::Turkce, Some("DE"), Some("de-DE")), ["tr", "de", "en"]);
        assert_eq!(sirala(Dil::Portugues, Some("BR"), Some("pt-BR")), ["pt", "en"]);
        assert_eq!(sirala(Dil::English, Some("US"), Some("es-US")), ["en", "es"]);
        assert_eq!(sirala(Dil::English, Some("IN"), Some("en-IN")), ["en-IN", "hi", "en"]);
    }

    #[test]
    fn bolge_bilinmiyorsa_bicim_dili() {
        assert_eq!(sirala(Dil::English, None, Some("tr-TR")), ["tr", "en"]);
        assert_eq!(sirala(Dil::English, Some("001"), Some("zh-Hant-TW")), ["zh", "en"]);
        assert_eq!(sirala(Dil::English, Some("NO"), Some("nb-NO")), ["no", "en"]);
        // Tabloda olmayan ülke
        assert_eq!(sirala(Dil::English, Some("EE"), Some("et-EE")), ["et", "en"]);
        assert_eq!(sirala(Dil::English, None, None), ["en"]);
        assert_eq!(sirala(Dil::English, Some(""), Some("C")), ["en"]);
    }

    #[cfg(windows)]
    #[test]
    fn windows_degerleri_okunur() {
        let y = sistem_yereli().expect("biçim dili okunamadı");
        assert!(!y.is_empty() && !y.contains('\0'));
        assert!(sistem_bolgesi().is_none_or(|b| !b.contains('\0')));
    }
}
