//! İzleme geçmişi ("Son İzlenenler"): kaydın ve okumanın TEK kapısı.
//!
//! Alanlar özeldir: başka hiçbir modül listeyi doğrudan okuyamaz ya da değiştiremez. Kullanıcı Ayarlar → Genel →
//! "İzleme Geçmişi"ni kapatınca buradaki her okuma boş döner, her yazma yok sayılır; eski kayıtlar silinmez, yalnızca
//! görünmez olur ve yeniden açılınca geri gelir.
//!
//! `ayarlar.json` içinde, ayarların arasında saklanır (`serde(flatten)`, `config.rs`). `son_izlenenler` ve
//! `son_izlenen_avatarlari` adları eski sürümlerle aynıdır: değiştirilirse kullanıcıların kayıtlı geçmişi kaybolur.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Hatırlanan kanal sayısı
const EN_COK: usize = 5;
/// "Temizle"den sonra "Geri al"ın göründüğü süre
const GERI_AL_SURESI: Duration = Duration::from_secs(8);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IzlemeGecmisi {
    /// Kullanıcının tercihi. Varsayılan açık: ilk kurulumda ve bu alanı tanımayan eski ayar dosyalarında da açık gelir;
    /// dosyada yazılı bir tercih varsa hep o geçerlidir.
    #[serde(rename = "izleme_gecmisi")]
    acik: bool,
    /// Son izlenen kanalların adları (en yenisi başta)
    son_izlenenler: Vec<String>,
    /// Bu kanalların profil resmi adresleri (kanal adı → adres). Çevrimdışı kanalın resmi listelerde görünmediği için
    /// hatırlanır.
    son_izlenen_avatarlari: HashMap<String, String>,
    /// Az önce temizlenen liste ve zamanı (geri almak için; diske yazılmaz)
    #[serde(skip)]
    temizlenen: Option<(Vec<String>, HashMap<String, String>, Instant)>,
}

impl Default for IzlemeGecmisi {
    fn default() -> Self {
        IzlemeGecmisi { acik: true, son_izlenenler: Vec::new(), son_izlenen_avatarlari: HashMap::new(), temizlenen: None }
    }
}

impl IzlemeGecmisi {
    pub fn acik(&self) -> bool {
        self.acik
    }

    /// Geçmişi aç/kapat. Kayıtlara dokunmaz. Dönüş: tercih değişti mi (ayarlar kaydedilmeli mi).
    pub fn ayarla(&mut self, acik: bool) -> bool {
        if self.acik == acik {
            return false;
        }
        self.acik = acik;
        // Kapatmadan hemen önce temizlenmiş liste sonradan "Geri al" ile belirmesin
        self.temizlenen = None;
        true
    }

    /// Gösterilecek kanallar (kapalıyken boş)
    pub fn kanallar(&self) -> &[String] {
        if self.acik {
            &self.son_izlenenler
        } else {
            &[]
        }
    }

    pub fn avatar(&self, slug: &str) -> Option<&String> {
        self.son_izlenen_avatarlari.get(slug).filter(|_| self.acik)
    }

    /// Yayın açıldı: başa eklenir. Dönüş: kayıt değişti mi; kapalıyken her zaman `false`, diske de yazılmaz.
    pub fn ekle(&mut self, slug: &str, avatar: Option<&str>) -> bool {
        if !self.acik {
            return false;
        }
        let sira_degisti = self.son_izlenenler.first().is_none_or(|s| s != slug);
        if sira_degisti {
            self.son_izlenenler.retain(|s| s != slug);
            self.son_izlenenler.insert(0, slug.to_string());
            self.sinirla();
        }
        let avatar_degisti = avatar.is_some_and(|a| self.avatar_yaz(slug, a));
        sira_degisti || avatar_degisti
    }

    /// Listedeki bir kanalın profil resmini hatırla. Dönüş: kayıt değişti mi.
    pub fn avatar_yaz(&mut self, slug: &str, url: &str) -> bool {
        if !url.starts_with("http") || !self.kanallar().iter().any(|s| s == slug) || self.avatar(slug).is_some_and(|a| a == url) {
            return false;
        }
        self.son_izlenen_avatarlari.insert(slug.to_string(), url.to_string());
        true
    }

    /// Kullanıcı "Temizle"ye bastı (kısa süre geri alınabilir). Dönüş: kayıt değişti mi.
    pub fn temizle(&mut self) -> bool {
        if self.kanallar().is_empty() {
            return false;
        }
        self.temizlenen = Some((std::mem::take(&mut self.son_izlenenler), std::mem::take(&mut self.son_izlenen_avatarlari), Instant::now()));
        true
    }

    /// "Geri al" için kalan süre; süre dolduysa ya da temizlenen yoksa `None`
    pub fn geri_al_kalan(&self) -> Option<Duration> {
        let (_, _, zaman) = self.temizlenen.as_ref()?;
        GERI_AL_SURESI.checked_sub(zaman.elapsed()).filter(|k| !k.is_zero())
    }

    /// Temizlenen listeyi geri getir; bu arada yeni izlenen olduysa o başta kalır. Dönüş: kayıt değişti mi.
    pub fn geri_al(&mut self) -> bool {
        let Some((kanallar, avatarlar, _)) = self.temizlenen.take() else { return false };
        for s in kanallar {
            if !self.son_izlenenler.contains(&s) {
                self.son_izlenenler.push(s);
            }
        }
        for (s, a) in avatarlar {
            self.son_izlenen_avatarlari.entry(s).or_insert(a);
        }
        self.sinirla();
        true
    }

    fn sinirla(&mut self) {
        self.son_izlenenler.truncate(EN_COK);
        let kalan = &self.son_izlenenler;
        self.son_izlenen_avatarlari.retain(|s, _| kalan.contains(s));
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::config::Ayarlar;
    use std::path::PathBuf;

    fn gecici_yol(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("rustkicket-gecmis-{}-{ad}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(&k).unwrap();
        k.join("ayarlar.json")
    }

    #[test]
    fn ilk_kurulumda_acik_ve_kaydeder() {
        let yol = gecici_yol("ilk");
        let mut a = Ayarlar::yukle(&yol);
        assert!(a.gecmis.acik());
        // Ayara hiç dokunulmadı: kayıt yapılır ve yeniden başlatınca durur
        assert!(a.gecmis.ekle("bir", Some("https://ornek.test/1.webp")));
        assert!(a.gecmis.ekle("iki", None));
        a.kaydet(&yol).unwrap();
        let b = Ayarlar::yukle(&yol);
        assert!(b.gecmis.acik());
        assert_eq!(b.gecmis.kanallar(), ["iki", "bir"]);
        assert_eq!(b.gecmis.avatar("bir").unwrap(), "https://ornek.test/1.webp");
    }

    /// 0.7.0 ve öncesinin dosyası: ayar alanı yok → açık; kayıtlı geçmiş ve öteki ayarlar aynen korunur
    #[test]
    fn eski_surum_dosyasi_korunur() {
        let yol = gecici_yol("eski");
        std::fs::write(
            &yol,
            r#"{"dil":"Turkce","ses":0.3,"tema":"Beyaz","son_hesap":42,"son_izlenenler":["a","b"],"son_izlenen_avatarlari":{"a":"https://ornek.test/a.webp"},"onerilen_gizli":true,"eski_alan":[1]}"#,
        )
        .unwrap();
        let a = Ayarlar::yukle(&yol);
        assert!(a.gecmis.acik());
        assert_eq!(a.gecmis.kanallar(), ["a", "b"]);
        assert_eq!(a.gecmis.avatar("a").unwrap(), "https://ornek.test/a.webp");
        assert_eq!((a.ses, a.tema, a.son_hesap, a.onerilen_gizli), (0.3, crate::ui::tema::TemaTuru::Beyaz, Some(42), true));
        // Dosya biçimi değişmedi: alanlar eskisi gibi en üst düzeyde
        a.kaydet(&yol).unwrap();
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(&yol).unwrap()).unwrap();
        assert_eq!(j["son_izlenenler"], serde_json::json!(["a", "b"]));
        assert_eq!(j["izleme_gecmisi"], serde_json::json!(true));
    }

    #[test]
    fn kapaliyken_gorunmez_kaydetmez_acilinca_geri_gelir() {
        let yol = gecici_yol("kapali");
        let mut a = Ayarlar::yukle(&yol);
        a.gecmis.ekle("eski", Some("https://ornek.test/e.webp"));
        assert!(a.gecmis.ayarla(false));
        assert!(!a.gecmis.ayarla(false)); // değişmedi: yeniden kaydetmeye gerek yok
        a.kaydet(&yol).unwrap();

        // Yeniden başlatma: tercih korunur, hiçbir okuma geçmişi göstermez
        let mut b = Ayarlar::yukle(&yol);
        assert!(!b.gecmis.acik());
        assert!(b.gecmis.kanallar().is_empty());
        assert!(b.gecmis.avatar("eski").is_none());
        // Hiçbir yazma yolu kayıt oluşturmaz ya da eskiyi silmez
        assert!(!b.gecmis.ekle("kaydedilmemeli", Some("https://ornek.test/g.webp")));
        assert!(!b.gecmis.avatar_yaz("eski", "https://ornek.test/yeni.webp"));
        assert!(!b.gecmis.temizle());
        assert!(!b.gecmis.geri_al());
        b.kaydet(&yol).unwrap();
        assert!(!std::fs::read_to_string(&yol).unwrap().contains("kaydedilmemeli"));

        // Yeniden açılınca eski kayıtlar döner, yenileri eklenir
        let mut c = Ayarlar::yukle(&yol);
        assert!(c.gecmis.ayarla(true));
        assert_eq!(c.gecmis.kanallar(), ["eski"]);
        assert_eq!(c.gecmis.avatar("eski").unwrap(), "https://ornek.test/e.webp");
        assert!(c.gecmis.ekle("yeni", None));
        assert_eq!(c.gecmis.kanallar(), ["yeni", "eski"]);
    }

    #[test]
    fn en_cok_bes_kanal_tekrar_eden_basa_gelir() {
        let mut g = IzlemeGecmisi::default();
        for s in ["1", "2", "3", "4", "5", "6"] {
            g.ekle(s, Some("https://ornek.test/x.webp"));
        }
        assert_eq!(g.kanallar(), ["6", "5", "4", "3", "2"]);
        assert!(g.avatar("1").is_none());
        assert!(g.ekle("3", None));
        assert_eq!(g.kanallar(), ["3", "6", "5", "4", "2"]);
        // Zaten en baştaki kanal yeniden açıldı: yazılacak bir şey yok
        assert!(!g.ekle("3", None));
    }

    #[test]
    fn temizle_ve_geri_al() {
        let mut g = IzlemeGecmisi::default();
        g.ekle("a", Some("https://ornek.test/a.webp"));
        g.ekle("b", None);
        assert!(g.temizle());
        assert!(g.kanallar().is_empty() && g.avatar("a").is_none());
        assert!(g.geri_al_kalan().is_some());
        g.ekle("c", None);
        assert!(g.geri_al());
        assert_eq!(g.kanallar(), ["c", "b", "a"]);
        assert!(g.avatar("a").is_some());
        // Temizledikten sonra kapatılırsa "Geri al" da kalkar
        g.temizle();
        g.ayarla(false);
        assert!(g.geri_al_kalan().is_none());
        g.ayarla(true);
        assert!(g.kanallar().is_empty());
    }
}
