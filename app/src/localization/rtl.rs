//! Arapça metin görüntüleme. egui harfleri birbirine bağlamaz (şekillendirme yok) ve sağdan sola yazımı
//! bilmez. Bu yüzden Arapça metin çizilmeden önce:
//! 1. `ar-reshaper` ile harflerin bağlı biçimleri (Arapça Sunum Biçimleri) seçilir,
//! 2. Unicode çift yönlü algoritmasıyla (`unicode-bidi`) satır görsel sıraya (soldan sağa çizilecek
//!    sıraya) çevrilir. Arapça içindeki Latin sözcükler ve sayılar kendi yönlerinde kalır.
//!
//! Sözcüklerin sırası çevrilir ama Arapça harf öbeklerinin İÇİ mantıksal sırada bırakılır: egui (harfrust) aynı yazı
//! tipinden gelen her öbeği ayrı şekillendirir ve Arapça öbeği kendisi sağdan sola dizer. Burada da çevrilirse harfler iki
//! kez döner. Öbek sınırları tutar, çünkü Arapça harfler yedek yazı tipinden, boşluk ve noktalama Inter'den gelir.
//!
//! Satırlara bölme: egui metni soldan böler; görsel sıraya çevrilmiş bir paragrafı ona bırakmak cümlenin sonunu üst satıra
//! koyar. Bu yüzden birden çok satıra inebilecek metinler `sar` ile mantıksal sırada bölünür, her satır ayrı çevrilir. Arayüzde
//! `ui::tema` içindeki `uzun`, `uzun_ham`, `yerlestir`, `ipucu_metni` kullanılır. Dışarıdan gelen metin (sohbet, yayın başlığı,
//! biyografi) mantıksal sırada saklanır, çizilirken çevrilir.

use super::M;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, OnceLock};
use unicode_bidi::{BidiInfo, Level, ParagraphInfo};

/// Metinde Arapça harf var mı (şekillendirme yalnızca o zaman yapılır)
pub fn arapca_var(s: &str) -> bool {
    s.chars().any(arapca_mi)
}

fn arapca_mi(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF)
}

/// Mantıksal sıradaki metni çizilecek görsel sıraya çevir (her satır ayrı)
pub fn gorsel(s: &str) -> String {
    if !arapca_var(s) {
        return s.to_string();
    }
    sekillendir(s).split('\n').map(gorsel_satir).collect::<Vec<_>>().join("\n")
}

/// Harflerin bağlı biçimleri. ar-reshaper "الله" sözcüğünü tek karaktere (U+FDF2) çevirir; bu karakter uygulamanın Arapça
/// yazı tipinde yok ve sözcük boş görünüyordu. Bu yüzden dört harfin bağlı biçimleri yazılır.
fn sekillendir(s: &str) -> String {
    ar_reshaper::reshape_line(s).replace('\u{FDF2}', "\u{FE8D}\u{FEDF}\u{FEE0}\u{FEEA}")
}

/// Tek satırı görsel sıraya çevir
fn gorsel_satir(satir: &str) -> String {
    let bilgi = BidiInfo::new(satir, None);
    let Some(p) = bilgi.paragraphs.first() else { return satir.to_string() };
    gorsel_aralik(&bilgi, p, p.range.clone())
}

/// Paragrafın bir satırını görsel sıraya çevir: sağdan sola parçalarda öbekler ters sıralanır (Arapça öbeğin içi olduğu gibi
/// kalır, bkz. modül açıklaması) ve ayna karakterler (parantez vb.) çevrilir; soldan sağa parçalar (Latin, sayılar) olduğu
/// gibi kalır. Yön bütün paragraftan gelir: Latin sözcükle başlayan bir ara satır da sağdan sola dizilir.
fn gorsel_aralik(bilgi: &BidiInfo, p: &ParagraphInfo, satir: Range<usize>) -> String {
    let mut cikti = String::with_capacity(satir.len());
    let (seviyeler, parcalar) = bilgi.visual_runs(p, satir);
    for parca in parcalar {
        let metin = &bilgi.text[parca.clone()];
        if seviyeler.get(parca.start).is_some_and(|l| l.is_rtl()) {
            let mut son = metin.len();
            while let Some(c) = metin[..son].chars().next_back() {
                let bas = if arapca_mi(c) { metin[..son].trim_end_matches(arapca_mi).len() } else { son - c.len_utf8() };
                cikti.extend(metin[bas..son].chars().map(ayna));
                son = bas;
            }
        } else {
            cikti.push_str(metin);
        }
    }
    cikti
}

/// Mantıksal sıradaki metni satırlara böl ve her satırı ayrı ayrı görsel sıraya çevir. `sigar(satır, ilk_mi)`: görsel sıradaki
/// satır genişliğe sığıyor mu. `girintili`: ilk satır önceki öğenin yanında başlar; tek sözcük bile sığmazsa boş bırakılıp alta
/// geçilir. `sagdan`: metin arayüzün kendi Arapçası, yani birden çok satıra bölünürse Latin sözcükle başlasa da yönü sağdan
/// soladır (dışarıdan gelen metinde yönü ilk harf belirler). Tek satırda kalan metin `gorsel` ile aynıdır.
pub fn sar(metin: &str, sagdan: bool, girintili: bool, mut sigar: impl FnMut(&str, bool) -> bool) -> String {
    if !metin.contains('\n') {
        let tek = gorsel(metin);
        if sigar(&tek, true) {
            return tek;
        }
    }
    let sekilli = sekillendir(metin);
    let mut satirlar: Vec<String> = Vec::new();
    for satir in sekilli.split('\n') {
        if satir.trim().is_empty() {
            satirlar.push(String::new());
            continue;
        }
        let taban = (sagdan && arapca_var(satir)).then(Level::rtl);
        let bilgi = BidiInfo::new(satir, taban);
        for p in &bilgi.paragraphs {
            // Bölünebilecek yerler: (satırın sonu, sonraki satırın başı); aradaki boşluk çizilmez
            let par = &satir[p.range.clone()];
            let mut yerler: Vec<(usize, usize)> = Vec::new();
            let mut i = 0;
            while let Some(k) = par[i..].find(bolunur_bosluk) {
                let son = i + k;
                i = par[son..].find(|c| !bolunur_bosluk(c)).map_or(par.len(), |n| son + n);
                yerler.push((p.range.start + son, p.range.start + i));
            }
            if yerler.last().is_none_or(|y| y.1 < p.range.end) {
                yerler.push((p.range.end, p.range.end));
            }
            let mut bas = p.range.start;
            if yerler[0].0 == bas {
                bas = yerler.remove(0).1; // baştaki boşluk
            }
            while !yerler.is_empty() {
                let ilk = satirlar.is_empty();
                let n = yerler.partition_point(|y| sigar(&gorsel_aralik(&bilgi, p, bas..y.0), ilk));
                if n == 0 && ilk && girintili {
                    satirlar.push(String::new());
                    continue;
                }
                // Tek başına sığmayan sözcük kendi satırında kalır (egui onu harften böler)
                let n = n.max(1);
                satirlar.push(gorsel_aralik(&bilgi, p, bas..yerler[n - 1].0));
                bas = yerler[n - 1].1;
                yerler.drain(..n);
            }
        }
    }
    satirlar.join("\n")
}

/// egui'nin satır bölebildiği boşluklar (bölünmez boşluklar hariç)
fn bolunur_bosluk(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{A0}' | '\u{2007}' | '\u{202F}')
}

/// Sağdan sola akışta yönü ters çizilmesi gereken karakterler
fn ayna(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        c => c,
    }
}

/// Görsel sıraya çevrilmiş arayüz metinleri ve mantıksal sıradaki asılları
#[derive(Default)]
struct Arayuz {
    gorsel: HashMap<M, &'static str>,
    asil: HashMap<&'static str, &'static str>,
}

fn arayuz_metinleri() -> MutexGuard<'static, Arayuz> {
    static ONBELLEK: OnceLock<Mutex<Arayuz>> = OnceLock::new();
    ONBELLEK.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// Arayüz metinleri: her anahtar bir kez şekillendirilip saklanır (en fazla anahtar sayısı kadar)
pub fn arayuz(m: M) -> &'static str {
    let mut o = arayuz_metinleri();
    if let Some(g) = o.gorsel.get(&m) {
        return g;
    }
    let asil = super::ar::ceviri(m);
    let g: &'static str = Box::leak(gorsel(asil).into_boxed_str());
    o.gorsel.insert(m, g);
    o.asil.insert(g, asil);
    g
}

/// `arayuz`'ün döndürdüğü metnin mantıksal sıradaki aslı (satırlara bölmek için)
pub fn asil(gorsel: &str) -> Option<&'static str> {
    arayuz_metinleri().asil.get(gorsel).copied()
}

/// Dil menüsünde Arapçanın kendi adı
pub fn arapca_adi() -> &'static str {
    static AD: OnceLock<String> = OnceLock::new();
    AD.get_or_init(|| gorsel("العربية"))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn sekillendirme_ve_siralama() {
        // "سلام" → bağlı biçimler
        let g = gorsel("سلام");
        assert!(!g.contains('س'), "bağlanmamış harf kaldı: {g}");
        assert_eq!(g.chars().count(), 3); // lam-elif bitişik yazılır
                                          // Latin metne dokunulmaz
        assert_eq!(gorsel("Kick 123"), "Kick 123");
        // Karışık: Latin sözcük kendi yönünde kalır
        assert!(gorsel("حساب Kick").contains("Kick"));
        // Parantezler sağdan sola akışta aynalanır: "(مثال: xqc)" görsel olarak "(xqc :...)" biçiminde
        let g = gorsel("اسم القناة (مثال: xqc)");
        assert!(g.starts_with('('), "{g}");
    }

    /// Çizilecek hiçbir karakter yazı tipinde eksik olmasın (eksik karakter ekranda boş görünür)
    #[test]
    fn arapca_karakterler_yazi_tipinde_var() {
        let ctx = eframe::egui::Context::default();
        crate::ui::tema::uygula(&ctx, crate::ui::tema::TemaTuru::Amoled);
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        let sohbet = ["الله", "إن شاء الله", "والله ريال مدريد", "بسم الله الرحمن الرحيم", "ما شاء الله 123 lol"];
        let metinler = M::TUMU.iter().map(|m| crate::localization::ar::ceviri(*m)).chain(sohbet);
        for metin in metinler {
            for yazi in [eframe::egui::FontId::proportional(14.0), eframe::egui::FontId::new(14.0, crate::ui::tema::kalin())] {
                let eksik: Vec<char> = gorsel(metin).chars().filter(|c| !c.is_control() && !ctx.fonts_mut(|f| f.has_glyph(&yazi, *c))).collect();
                assert!(eksik.is_empty(), "{metin}: {eksik:?}");
            }
        }
    }

    #[test]
    fn harfler_iki_kez_cevrilmez() {
        // Sözcükler ters sıralanır; harfler mantıksal sırada kalır (öbeği egui çevirir): "عليك" ayn ile, "سلام" sin ile başlar
        let g = gorsel("سلام عليك.");
        let kodlar: Vec<Vec<char>> = g.split(' ').map(|s| s.chars().collect()).collect();
        assert_eq!(kodlar.len(), 2, "{g:?}");
        assert_eq!((kodlar[0][0], kodlar[0][1]), ('.', '\u{FECB}'), "{g:?}");
        assert_eq!(kodlar[1][0], '\u{FEB3}', "{g:?}");
    }

    /// Görsel satırlardan sözcükleri okuma sırasına (sağdan sola) geri diz
    fn okuma_sirasi(sarili: &str) -> Vec<String> {
        sarili.split('\n').flat_map(|s| s.split(' ').rev().map(String::from).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect()
    }

    fn en_cok(n: usize) -> impl FnMut(&str, bool) -> bool {
        move |s, _| s.chars().count() <= n
    }

    #[test]
    fn cok_satir_okuma_sirasinda_bolunur() {
        let metin = "بيت كلب شمس قمر ورد نهر جبل بحر";
        let sozcukler: Vec<String> = metin.split(' ').map(gorsel).collect();
        for n in [4, 7, 11, 16, 24] {
            let s = sar(metin, true, false, en_cok(n));
            assert!(s.contains('\n') && s.split('\n').all(|x| x.chars().count() <= n), "{n}: {s:?}");
            assert_eq!(okuma_sirasi(&s), sozcukler, "{n}: {s:?}");
        }
        // Cümlenin başı üst satırda, o satırın en sağında
        assert!(sar(metin, true, false, en_cok(11)).split('\n').next().unwrap().ends_with(&sozcukler[0]));
    }

    #[test]
    fn tek_satir_ve_oteki_diller_degismez() {
        for m in M::TUMU {
            let asil = crate::localization::ar::ceviri(*m);
            if !asil.contains('\n') {
                assert_eq!(sar(asil, true, false, |_, _| true), arayuz(*m), "{m:?}");
            }
        }
        assert_eq!(sar("Latin (1) text", false, false, en_cok(40)), "Latin (1) text");
        assert_eq!(sar("one two three", false, false, en_cok(8)), "one two\nthree");
    }

    #[test]
    fn latin_sozcukle_baslayan_ara_satir_sagdan_dizilir() {
        // İkinci satır "Kick" ile başlar; paragrafın yönü sağdan sola olduğundan "Kick" o satırın en sağındadır
        let s = sar("بيت كلب Kick شمس قمر", false, false, en_cok(9));
        let satirlar: Vec<&str> = s.split('\n').collect();
        assert_eq!(satirlar.len(), 3, "{s:?}");
        assert!(satirlar[1].ends_with("Kick"), "{s:?}");
        // Bölünen Latin öbeğinin de önce ilk sözcüğü gelir
        let s = sar("بيت Microsoft WebView", false, false, en_cok(13));
        assert!(s.ends_with("\nWebView"), "{s:?}");
        // Arayüz metni Latin sözcükle başlasa da sağdan soladır; dışarıdan gelende yönü ilk harf belirler
        assert!(sar("Kick بيت كلب شمس", true, false, en_cok(8)).split('\n').next().unwrap().ends_with("Kick"));
        assert!(sar("Kick بيت كلب شمس", false, false, en_cok(8)).starts_with("Kick"));
    }

    #[test]
    fn elle_satir_sonu_bosluk_ve_girinti() {
        let s = sar("بيت كلب\n\nشمس قمر", true, false, en_cok(40));
        assert_eq!(s, gorsel("بيت كلب\n\nشمس قمر"));
        // Satır sonundaki boşluk çizilmez, uzun sözcük kaybolmaz
        let s = sar("  بيت  Microsoft  كلب ", true, false, en_cok(4));
        assert_eq!(s.split('\n').collect::<Vec<_>>(), [gorsel("بيت"), "Microsoft".into(), gorsel("كلب")], "{s:?}");
        // Girintili ilk satıra sözcük sığmazsa boş bırakılır
        let s = sar("بيت كلب", false, true, |s, ilk| s.chars().count() <= if ilk { 1 } else { 9 });
        assert_eq!(s, format!("\n{}", gorsel("بيت كلب")));
        assert_eq!(sar("", true, true, |_, _| false), "");
    }

    #[test]
    fn arayuz_metinlerinde_sozcuk_kaybolmaz() {
        for m in M::TUMU {
            let asil = crate::localization::ar::ceviri(*m);
            let g = arayuz(*m);
            assert!(super::asil(g).is_some(), "{m:?}");
            let say = |s: &str| {
                let mut v: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
                v.sort_unstable();
                v
            };
            for n in [12, 30, 60] {
                assert_eq!(say(&sar(asil, true, false, en_cok(n))), say(g), "{m:?}");
            }
        }
    }
}
