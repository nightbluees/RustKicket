//! Yayın dilleri: Gözat'taki dil filtresinin seçenekleri ve yayın dilinin arayüz dilindeki adı.
//!
//! Liste, kick.com/browse sayfasındaki dil filtresiyle aynıdır (31 Aralık 2026: 55 dil, aynı kodlar). Adlar Unicode CLDR
//! adlarıdır; Kick'in sayfası da bunları kullanır.

use super::{rtl, Dil};

type Satir = (&'static str, [&'static str; 6]);

/// Kod ve adlar: Türkçe, İngilizce, İspanyolca, Portekizce, Rusça, Arapça (mantıksal sırada). Kick kodda büyük/küçük harfi
/// ayırır: `en-in` ile hiçbir yayın gelmez.
#[rustfmt::skip]
const KICK_DILLERI: &[Satir] = &[
    ("af", ["Afrikaanca", "Afrikaans", "Afrikáans", "Africâner", "Африкаанс", "الأفريقانية"]),
    ("de", ["Almanca", "German", "Alemán", "Alemão", "Немецкий", "الألمانية"]),
    ("ar", ["Arapça", "Arabic", "Árabe", "Árabe", "Арабский", "العربية"]),
    ("ast", ["Asturyasça", "Asturian", "Asturiano", "Asturiano", "Астурийский", "الأسترية"]),
    ("az", ["Azerbaycan dili", "Azerbaijani", "Azerbaiyano", "Azerbaijano", "Азербайджанский", "الأذربيجانية"]),
    ("eu", ["Baskça", "Basque", "Euskera", "Basco", "Баскский", "الباسكية"]),
    ("be", ["Belarusça", "Belarusian", "Bielorruso", "Bielorrusso", "Белорусский", "البيلاروسية"]),
    ("bn", ["Bengalce", "Bangla", "Bengalí", "Bengali", "Бенгальский", "البنغالية"]),
    ("bg", ["Bulgarca", "Bulgarian", "Búlgaro", "Búlgaro", "Болгарский", "البلغارية"]),
    ("cs", ["Çekçe", "Czech", "Checo", "Tcheco", "Чешский", "التشيكية"]),
    ("zh", ["Çince", "Chinese", "Chino", "Chinês", "Китайский", "الصينية"]),
    ("da", ["Danca", "Danish", "Danés", "Dinamarquês", "Датский", "الدانمركية"]),
    ("id", ["Endonezce", "Indonesian", "Indonesio", "Indonésio", "Индонезийский", "الإندونيسية"]),
    ("hy", ["Ermenice", "Armenian", "Armenio", "Armênio", "Армянский", "الأرمنية"]),
    ("fa", ["Farsça", "Persian", "Persa", "Persa", "Персидский", "الفارسية"]),
    ("nl", ["Felemenkçe", "Dutch", "Neerlandés", "Holandês", "Нидерландский", "الهولندية"]),
    ("fil", ["Filipince", "Filipino", "Filipino", "Filipino", "Филиппинский", "الفلبينية"]),
    ("fi", ["Fince", "Finnish", "Finés", "Finlandês", "Финский", "الفنلندية"]),
    ("fr", ["Fransızca", "French", "Francés", "Francês", "Французский", "الفرنسية"]),
    ("hr", ["Hırvatça", "Croatian", "Croata", "Croata", "Хорватский", "الكرواتية"]),
    ("hi", ["Hintçe", "Hindi", "Hindi", "Hindi", "Хинди", "الهندية"]),
    ("he", ["İbranice", "Hebrew", "Hebreo", "Hebraico", "Иврит", "العبرية"]),
    ("en", ["İngilizce", "English", "Inglés", "Inglês", "Английский", "الإنجليزية"]),
    ("en-IN", ["İngilizce (Hindistan)", "English (India)", "Inglés (India)", "Inglês (Índia)", "Английский (Индия)", "الإنجليزية (الهند)"]),
    ("es", ["İspanyolca", "Spanish", "Español", "Espanhol", "Испанский", "الإسبانية"]),
    ("sv", ["İsveççe", "Swedish", "Sueco", "Sueco", "Шведский", "السويدية"]),
    ("it", ["İtalyanca", "Italian", "Italiano", "Italiano", "Итальянский", "الإيطالية"]),
    ("ja", ["Japonca", "Japanese", "Japonés", "Japonês", "Японский", "اليابانية"]),
    ("kn", ["Kannada dili", "Kannada", "Canarés", "Canarim", "Каннада", "الكانادا"]),
    ("ca", ["Katalanca", "Catalan", "Catalán", "Catalão", "Каталанский", "الكتالانية"]),
    ("qu", ["Keçuva dili", "Quechua", "Quechua", "Quíchua", "Кечуа", "كيشوا"]),
    ("ko", ["Korece", "Korean", "Coreano", "Coreano", "Корейский", "الكورية"]),
    ("la", ["Latince", "Latin", "Latín", "Latim", "Латинский", "اللاتينية"]),
    ("pl", ["Lehçe", "Polish", "Polaco", "Polonês", "Польский", "البولندية"]),
    ("lt", ["Litvanca", "Lithuanian", "Lituano", "Lituano", "Литовский", "الليتوانية"]),
    ("hu", ["Macarca", "Hungarian", "Húngaro", "Húngaro", "Венгерский", "الهنغارية"]),
    ("ml", ["Malayalam dili", "Malayalam", "Malayálam", "Malaiala", "Малаялам", "المالايالامية"]),
    ("ms", ["Malayca", "Malay", "Malayo", "Malaio", "Малайский", "الماليزية"]),
    ("mn", ["Moğolca", "Mongolian", "Mongol", "Mongol", "Монгольский", "المنغولية"]),
    ("ne", ["Nepalce", "Nepali", "Nepalí", "Nepalês", "Непальский", "النيبالية"]),
    ("no", ["Norveççe", "Norwegian", "Noruego", "Norueguês", "Норвежский", "النرويجية"]),
    ("pt", ["Portekizce", "Portuguese", "Portugués", "Português", "Португальский", "البرتغالية"]),
    ("ro", ["Rumence", "Romanian", "Rumano", "Romeno", "Румынский", "الرومانية"]),
    ("ru", ["Rusça", "Russian", "Ruso", "Russo", "Русский", "الروسية"]),
    ("sr", ["Sırpça", "Serbian", "Serbio", "Sérvio", "Сербский", "الصربية"]),
    ("si", ["Sinhali dili", "Sinhala", "Cingalés", "Cingalês", "Сингальский", "السنهالية"]),
    ("sk", ["Slovakça", "Slovak", "Eslovaco", "Eslovaco", "Словацкий", "السلوفاكية"]),
    ("ta", ["Tamilce", "Tamil", "Tamil", "Tâmil", "Тамильский", "التاميلية"]),
    ("th", ["Tayca", "Thai", "Tailandés", "Tailandês", "Тайский", "التايلاندية"]),
    ("te", ["Telugu dili", "Telugu", "Telugu", "Télugo", "Телугу", "التيلوغوية"]),
    ("tr", ["Türkçe", "Turkish", "Turco", "Turco", "Турецкий", "التركية"]),
    ("uk", ["Ukraynaca", "Ukrainian", "Ucraniano", "Ucraniano", "Украинский", "الأوكرانية"]),
    ("ur", ["Urduca", "Urdu", "Urdu", "Urdu", "Урду", "الأوردية"]),
    ("vi", ["Vietnamca", "Vietnamese", "Vietnamita", "Vietnamita", "Вьетнамский", "الفيتنامية"]),
    ("el", ["Yunanca", "Greek", "Griego", "Grego", "Греческий", "اليونانية"]),
];

/// Kick'in filtresinde olmayan ama adı bilinen diller (yalnızca etikette görünür)
#[rustfmt::skip]
const DIGER_DILLER: &[Satir] = &[
    ("ka", ["Gürcüce", "Georgian", "Georgiano", "Georgiano", "Грузинский", "الجورجية"]),
    ("ku", ["Kürtçe", "Kurdish", "Kurdo", "Curdo", "Курдский", "الكردية"]),
];

/// Kodun ("tr", "pt-BR") ya da İngilizce adın ("Turkish"; bazı Kick uçları kod yerine ad verir) satırı
fn satir(kod: &str) -> Option<&'static Satir> {
    let bul = |f: &dyn Fn(&Satir) -> bool| KICK_DILLERI.iter().chain(DIGER_DILLER).find(|s| f(s));
    let kod = kod.trim();
    let kok = match kod.split(['-', '_']).next().unwrap_or("") {
        "nb" | "nn" => "no",
        k => k,
    };
    bul(&|s| s.0.eq_ignore_ascii_case(kod)).or_else(|| bul(&|s| s.1[1].eq_ignore_ascii_case(kod))).or_else(|| bul(&|s| s.0.eq_ignore_ascii_case(kok)))
}

/// Mantıksal sıradaki ad. Bilinmeyen kod olduğu gibi döner.
fn ad(arayuz: Dil, kod: &str) -> &str {
    let i = match arayuz {
        Dil::Turkce => 0,
        Dil::English => 1,
        Dil::Espanol => 2,
        Dil::Portugues => 3,
        Dil::Rusca => 4,
        Dil::Arapca => 5,
    };
    satir(kod).map_or(kod, |s| s.1[i])
}

/// Yayın dilinin arayüz dilindeki adı (çizilmeye hazır)
pub fn dil_adi(arayuz: Dil, kod: &str) -> String {
    rtl::gorsel(ad(arayuz, kod))
}

/// Kodu Kick'in yazdığı biçime getirir ("en-in" → "en-IN")
pub fn kick_kodu(kod: &str) -> String {
    KICK_DILLERI.iter().find(|s| s.0.eq_ignore_ascii_case(kod)).map_or_else(|| kod.to_lowercase(), |s| s.0.to_string())
}

/// Filtre menüsündeki diller: seçililer, kullanıcının kendi dilleri (`yakin`), sonra hepsi ada göre sıralı.
/// `gorulen`: listedeki yayınların dilleri; Kick yeni bir dil eklerse o da seçilebilsin.
pub fn filtre_dilleri<'a>(arayuz: Dil, secili: &[String], yakin: &[String], gorulen: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut hepsi: Vec<String> = KICK_DILLERI.iter().map(|s| s.0.to_string()).collect();
    for k in gorulen.filter(|k| !k.is_empty()) {
        if !hepsi.iter().any(|h| h.eq_ignore_ascii_case(k)) {
            hepsi.push(kick_kodu(k));
        }
    }
    hepsi.sort_by_cached_key(|k| siralama_anahtari(arayuz, ad(arayuz, k)));
    let mut kodlar: Vec<String> = secili.to_vec();
    let yakin = yakin.iter().filter(|y| KICK_DILLERI.iter().any(|s| s.0 == y.as_str())).cloned();
    for k in yakin.chain(hepsi) {
        if !kodlar.contains(&k) {
            kodlar.push(k);
        }
    }
    kodlar
}

/// Dil, menüdeki aramaya uyuyor mu: adın içinde (büyük/küçük harf ve aksan ayırmadan) ya da kodun kendisi
pub fn aramaya_uyar(arayuz: Dil, kod: &str, arama: &str) -> bool {
    let arama = sade(arama.trim());
    arama.is_empty() || sade(ad(arayuz, kod)).contains(&arama) || kod.eq_ignore_ascii_case(&arama)
}

/// Küçük harfli ve aksansız: "İngilizce" → "ingilizce", "Español" → "espanol"
fn sade(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| *c != '\u{307}') // "İ" küçülünce ayrı bir nokta bırakır
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'ç' => 'c',
            'é' | 'ê' => 'e',
            'ğ' => 'g',
            'ı' | 'í' | 'î' => 'i',
            'ñ' => 'n',
            'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ş' => 's',
            'ú' | 'û' | 'ü' => 'u',
            'ё' => 'е',
            'أ' | 'إ' | 'آ' => 'ا',
            c => c,
        })
        .collect()
}

/// Türkçede ç, ğ, ı, ö, ş, ü ayrı harftir (c'den sonra ç, h'den sonra ı); diğer dillerde aksan sırayı değiştirmez
fn siralama_anahtari(arayuz: Dil, ad: &str) -> String {
    if arayuz != Dil::Turkce {
        return sade(ad);
    }
    let mut s = String::with_capacity(ad.len() + 4);
    for c in ad.chars() {
        match c {
            'Ç' | 'ç' => s.push_str("c~"),
            'Ğ' | 'ğ' => s.push_str("g~"),
            'I' | 'ı' => s.push_str("h~"),
            'İ' => s.push('i'),
            'Ö' | 'ö' => s.push_str("o~"),
            'Ş' | 'ş' => s.push_str("s~"),
            'Ü' | 'ü' => s.push_str("u~"),
            c => s.extend(c.to_lowercase()),
        }
    }
    s
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn dil_adlari() {
        assert_eq!(dil_adi(Dil::Turkce, "Turkish"), "Türkçe");
        assert_eq!(dil_adi(Dil::Turkce, "english"), "İngilizce");
        assert_eq!(dil_adi(Dil::Espanol, "Turkish"), "Turco");
        assert_eq!(dil_adi(Dil::Turkce, "Klingon"), "Klingon");
        assert_eq!(dil_adi(Dil::Turkce, "tr"), "Türkçe");
        assert_eq!(dil_adi(Dil::English, "pt-BR"), "Portuguese");
        assert_eq!(dil_adi(Dil::English, "nb"), "Norwegian");
        assert_eq!(dil_adi(Dil::Turkce, "en-IN"), "İngilizce (Hindistan)");
        assert_eq!(dil_adi(Dil::English, "xx"), "xx");
    }

    #[test]
    fn tablo_eksiksiz_ve_tekrarsiz() {
        assert_eq!(KICK_DILLERI.len(), 55);
        for d in Dil::TUMU {
            let mut adlar: Vec<&str> = KICK_DILLERI.iter().chain(DIGER_DILLER).map(|s| ad(*d, s.0)).collect();
            assert!(adlar.iter().all(|a| !a.trim().is_empty()));
            let n = adlar.len();
            adlar.sort();
            adlar.dedup();
            assert_eq!(adlar.len(), n, "{d:?}: iki dilin adı aynı");
        }
    }

    /// Menü sırası Kick'in Türkçe sayfasındakiyle aynı
    #[test]
    fn turkce_siralama_kick_gibi() {
        let l = filtre_dilleri(Dil::Turkce, &[], &[], std::iter::empty());
        let beklenen = "af de ar ast az eu be bn bg cs zh da id hy fa nl fil fi fr hr hi he en en-IN es sv it ja kn ca qu ko la pl lt hu ml ms mn ne no pt ro ru sr si sk ta th te tr uk ur vi el";
        assert_eq!(l.join(" "), beklenen);
    }

    #[test]
    fn secili_ve_yakin_diller_onde() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let l = filtre_dilleri(Dil::Turkce, &s(&["ja"]), &s(&["tr", "ja", "en", "xx"]), ["en-in", "TR", "eo", ""].into_iter());
        assert_eq!(l[..4], s(&["ja", "tr", "en", "af"]));
        assert_eq!(l.len(), 56, "listede görülen yeni dil (eo) eklenir, bilinenler yinelenmez");
        assert_eq!((kick_kodu("en-in"), kick_kodu("TR"), kick_kodu("EO")), ("en-IN".into(), "tr".into(), "eo".into()));
    }

    #[test]
    fn arama() {
        assert!(aramaya_uyar(Dil::Turkce, "en", "ing") && aramaya_uyar(Dil::Turkce, "en", "İNG") && aramaya_uyar(Dil::Turkce, "zh", "cin"));
        assert!(aramaya_uyar(Dil::Turkce, "de", "de") && aramaya_uyar(Dil::Arapca, "de", "المانية") && aramaya_uyar(Dil::Rusca, "ru", "рус"));
        assert!(!aramaya_uyar(Dil::Turkce, "tr", "ing"));
    }
}
