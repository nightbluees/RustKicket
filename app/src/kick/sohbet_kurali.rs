//! Sohbet kısıtlamaları (takipçi modu, abone modu, yasak, yavaş mod) — resmî olmayan.
//!
//! İnceleme (REA, 4 Aralık 2026, kick.com web istemcisinin JS paketleri):
//! - Sohbet ayarları herkese açık `GET kick.com/api/v2/channels/{slug}/chatroom`:
//!   `{slow_mode:{enabled,message_interval}, subscribers_mode:{enabled}, followers_mode:{enabled,min_duration(dk)},
//!   emotes_mode:{enabled}, account_age:{enabled,min_duration}}`. Canlı değişiklik Centrifugo'da
//!   `App\Events\ChatroomUpdatedEvent` ile aynı biçimde gelir. (`/api/v2/channels/{slug}` içindeki
//!   `chatroom.followers_mode` gibi düz alanlar güncel değil; kullanılmaz.)
//! - Kullanıcının kanalla ilişkisi `GET kick.com/api/v2/channels/{slug}/me` (oturum anahtarıyla, Bearer):
//!   `following_since`, `subscription{expires_at}`, `banned{banned_at,expires_at,permanent}`, yetki alanları.
//! - Sitenin kilit sırası: moderatör/yayıncı muaf → yasak/susturma → abone modu → takipçi modu (takip yok /
//!   süre dolmadı) → yavaş mod. Burada aynı sıra uygulanır.
//! - Yavaş mod sitede (29 Aralık 2026): kalan = aralık − son mesajdan geçen süre; aralık geri sayım sürerken değişirse
//!   yeni aralığa göre yeniden hesaplanır, moderatör/yayıncı/yönetici muaftır. Reddedilen mesajın sebebi yanıtın
//!   `status.message` alanındadır (`SLOW_MODE_ERROR`, `RATE_LIMIT_ERROR`, `ORIGINAL_MESSAGE_NOT_FOUND_ERROR` …).
//! - Takip etme ucu (`/api/v2/channels/*/follow`) Kasada bot korumasının listesinde: uygulama takip/abone
//!   işlemini KENDİSİ YAPMAZ; kullanıcı Kick'in kendi sayfasında yapar (yardımcı pencere, `yardimci.rs`).

use crate::kick::resmi::Hata;
use crate::kick::resmi_olmayan::json_iste;
use crate::kick::uclar::uclar;
use serde_json::Value;
use std::time::{Duration, Instant};

/// Kanalın sohbet ayarları
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SohbetAyarlari {
    pub abone_modu: bool,
    pub takipci_modu: bool,
    /// Takipçi modunda yazabilmek için gereken en az takip süresi (dakika)
    pub takip_dk: u64,
    pub emote_modu: bool,
    /// Yavaş mod: iki mesaj arası en az süre (saniye); 0 = kapalı
    pub yavas_sn: u64,
}

/// Oturum açmış kullanıcının bu kanalla ilişkisi
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KanalIliskisi {
    /// Takip başlangıcı (Unix sn); None = takip etmiyor
    pub takip_baslangic: Option<i64>,
    /// Abonelik var mı; varsa bitişi (Unix sn, bilinmiyorsa None)
    pub abone: bool,
    pub abonelik_bitis: Option<i64>,
    /// Yayıncı ya da moderatör: kısıtlamalardan muaf
    pub yetkili: bool,
    pub yasak: Option<Yasak>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Yasak {
    pub kalici: bool,
    /// Susturma bitişi (Unix sn)
    pub bitis: Option<i64>,
}

/// Kullanıcının şu an yazıp yazamayacağı
#[derive(Debug, Clone, PartialEq)]
pub enum Kilit {
    Acik,
    KaliciYasak,
    /// Geçici susturma; kalan saniye
    Susturuldu {
        kalan_sn: i64,
    },
    SadeceAbone,
    TakipGerekli,
    /// Takip ediyor ama takipçi modunun süresi dolmadı
    TakipSuresi {
        kalan_dk: u64,
    },
}

/// Mesajın gönderilememe sebebi
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GonderimHatasi {
    /// Yavaş modun süresi dolmamış
    YavasMod,
    /// Kısa sürede çok fazla mesaj (yavaş moddan bağımsız genel sınır)
    HizSiniri,
    /// Yanıtlanan mesaj artık yok
    AsilYok,
    /// Diğerleri: HTTP kodu ya da Kick'in hata kodu (0 = ağ hatası)
    Kod(u16),
}

/// Kick'in red yanıtındaki sebep. Site ucu `status.message`, yeni uç `data.type` alanında bildirir.
pub fn red_sebebi(v: &Value) -> Option<GonderimHatasi> {
    let ad = ["/status/message", "/data/type"].iter().find_map(|y| v.pointer(y).and_then(|x| x.as_str()))?;
    match ad {
        "SLOW_MODE_ERROR" | "SLOW_MODE" => Some(GonderimHatasi::YavasMod),
        "RATE_LIMIT_ERROR" | "RATE_LIMITED" => Some(GonderimHatasi::HizSiniri),
        "ORIGINAL_MESSAGE_NOT_FOUND_ERROR" | "INVALID_REPLY" => Some(GonderimHatasi::AsilYok),
        _ => None,
    }
}

/// Genel hız sınırına takılınca (ya da yavaş modun aralığı bilinmiyorken) yeniden denemeden önce beklenen süre
const HIZ_SINIRI_BEKLEME: Duration = Duration::from_secs(5);

/// Yavaş mod geri sayımı. Kalan süre saklanmaz, son mesajın anından ve o anki ayardan hesaplanır: mod geri sayım
/// sürerken açılır, kapanır ya da aralığı değişirse sonuç kendiliğinden doğru olur.
#[derive(Debug, Default)]
pub struct YavasMod {
    /// Son mesajın gittiği kanal ve anı (başka kanalda geri sayım olmaz; aynı kanala dönünce sürer)
    son: Option<(String, Instant)>,
    /// Genel hız sınırı: bu ana kadar beklenir (moderatör de muaf değil)
    engel: Option<Instant>,
}

impl YavasMod {
    /// Kick mesajı kabul etti
    pub fn gonderildi(&mut self, slug: &str, simdi: Instant) {
        self.son = Some((slug.to_string(), simdi));
    }

    /// Kendi mesajımız sohbette göründü: başka yerden (tarayıcı, telefon) yazıldıysa geri sayım ondan başlar.
    /// Buradan gönderilenin yansıması birkaç saniye geç gelebilir; süreyi uzatmaz.
    pub fn sohbette_goruldu(&mut self, slug: &str, simdi: Instant) {
        const YANSIMA: Duration = Duration::from_secs(3);
        if self.son.as_ref().is_none_or(|(s, an)| s != slug || simdi.saturating_duration_since(*an) > YANSIMA) {
            self.gonderildi(slug, simdi);
        }
    }

    /// Kick mesajı reddetti. Yalnızca hızla ilgili redler bekletir; diğer hatalarda hemen yeniden denenebilir.
    pub fn reddedildi(&mut self, hata: GonderimHatasi, slug: &str, yavas_sn: u64, simdi: Instant) {
        match hata {
            // Son mesajın Kick'teki anı bilinmiyor: siteyle aynı biçimde tam aralık beklenir
            GonderimHatasi::YavasMod if yavas_sn > 0 => self.gonderildi(slug, simdi),
            GonderimHatasi::YavasMod | GonderimHatasi::HizSiniri => self.engel = Some(simdi + HIZ_SINIRI_BEKLEME),
            GonderimHatasi::AsilYok | GonderimHatasi::Kod(_) => {}
        }
    }

    /// Sonraki mesaja kadar kalan süre. `yavas_sn`: kanalın o anki aralığı (0 = kapalı), `muaf`: yayıncı/moderatör
    pub fn kalan(&self, slug: &str, yavas_sn: u64, muaf: bool, simdi: Instant) -> Duration {
        let yavas = match &self.son {
            Some((s, an)) if s == slug && !muaf => Duration::from_secs(yavas_sn).saturating_sub(simdi.saturating_duration_since(*an)),
            _ => Duration::ZERO,
        };
        yavas.max(self.engel.map_or(Duration::ZERO, |e| e.saturating_duration_since(simdi)))
    }
}

fn acik_mi(v: &Value, yol: &str) -> bool {
    match v.pointer(yol) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Object(o)) => o.get("enabled").and_then(|x| x.as_bool()).unwrap_or(false),
        _ => false,
    }
}

fn sayi(v: &Value, yollar: &[&str]) -> u64 {
    yollar.iter().find_map(|y| v.pointer(y).and_then(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f.max(0.0) as u64)))).unwrap_or(0)
}

/// `/chatroom` yanıtı ya da `ChatroomUpdatedEvent` verisi → ayarlar
pub fn ayarlar_ayristir(v: &Value) -> Option<SohbetAyarlari> {
    let v = v.get("data").filter(|d| d.is_object()).unwrap_or(v);
    let o = v.as_object()?;
    if !["slow_mode", "subscribers_mode", "followers_mode", "emotes_mode"].iter().any(|k| o.contains_key(*k)) {
        return None;
    }
    let yavas = acik_mi(v, "/slow_mode");
    Some(SohbetAyarlari {
        abone_modu: acik_mi(v, "/subscribers_mode"),
        takipci_modu: acik_mi(v, "/followers_mode"),
        takip_dk: sayi(v, &["/followers_mode/min_duration", "/following_min_duration"]),
        emote_modu: acik_mi(v, "/emotes_mode"),
        yavas_sn: if yavas { sayi(v, &["/slow_mode/message_interval", "/message_interval"]).max(1) } else { 0 },
    })
}

fn zaman(v: Option<&Value>) -> Option<i64> {
    v.and_then(|x| x.as_str()).and_then(crate::zaman::iso_unix)
}

/// `/me` yanıtı → ilişki (biçim farklarına dayanıklı)
pub fn iliski_ayristir(v: &Value) -> KanalIliskisi {
    let v = v.get("data").filter(|d| d.is_object()).unwrap_or(v);
    let takip_baslangic = zaman(v.get("following_since")).or_else(|| (v.get("is_following").and_then(|x| x.as_bool()) == Some(true)).then_some(0));
    let abonelik = v.get("subscription").filter(|s| s.is_object());
    let abonelik_bitis = abonelik.and_then(|s| zaman(s.get("expires_at")));
    let yetkili = ["is_broadcaster", "is_moderator", "is_super_admin", "is_staff"].iter().any(|k| v.get(*k).and_then(|x| x.as_bool()) == Some(true));
    let yasak = v
        .get("banned")
        .filter(|b| b.is_object())
        .map(|b| Yasak { kalici: b.get("permanent").and_then(|x| x.as_bool()).unwrap_or(false), bitis: zaman(b.get("expires_at")) });
    KanalIliskisi { takip_baslangic, abone: abonelik.is_some(), abonelik_bitis, yetkili, yasak }
}

/// Kick'in kilit sırası. İlişki bilinmiyorsa (geliştirici uygulamasıyla giriş, istek başarısız) kilitlenmez:
/// bilinmeyen durumda yazmaya izin verilir, Kick reddederse sebep o zaman gösterilir.
pub fn kilit(a: &SohbetAyarlari, i: Option<&KanalIliskisi>, simdi: i64) -> Kilit {
    let Some(i) = i else { return Kilit::Acik };
    if i.yetkili {
        return Kilit::Acik;
    }
    if let Some(y) = &i.yasak {
        if y.kalici {
            return Kilit::KaliciYasak;
        }
        if let Some(b) = y.bitis {
            if b > simdi {
                return Kilit::Susturuldu { kalan_sn: b - simdi };
            }
        }
    }
    let abone = i.abone && i.abonelik_bitis.is_none_or(|b| b > simdi);
    if a.abone_modu && !abone {
        return Kilit::SadeceAbone;
    }
    if a.takipci_modu {
        let Some(t) = i.takip_baslangic else { return Kilit::TakipGerekli };
        // Kick: `şimdi - süre > takip başlangıcı`; takip zamanı bilinmiyorsa (0) yeterli sayılır
        let gereken = a.takip_dk as i64 * 60;
        if t > 0 && simdi - t < gereken {
            let kalan = gereken - (simdi - t);
            return Kilit::TakipSuresi { kalan_dk: ((kalan + 59) / 60) as u64 };
        }
    }
    Kilit::Acik
}

/// Kanalın güncel sohbet ayarları (hesap gerekmez). `slug` önceden doğrulanmış olmalı.
pub async fn ayarlar(http: &reqwest::Client, slug: &str) -> Result<SohbetAyarlari, Hata> {
    let u = uclar();
    let v = json_iste("sohbet ayarları", u.basliklar(http.get(u.site_adresi(&u.sohbet_ayarlari, slug, 0)))).await?;
    ayarlar_ayristir(&v).ok_or(Hata::Sunucu(200))
}

/// Oturum açmış kullanıcının kanalla ilişkisi. Anahtar yalnızca başlıkta gider, günlüğe yazılmaz.
pub async fn iliski(http: &reqwest::Client, anahtar: &str, slug: &str) -> Result<KanalIliskisi, Hata> {
    let u = uclar();
    let v = json_iste("kanal ilişkisi", u.basliklar(http.get(u.site_adresi(&u.kanal_iliskisi, slug, 0)).bearer_auth(anahtar))).await?;
    Ok(iliski_ayristir(&v))
}

/// Dakika → "1 gün 2 sa", "3 sa 5 dk", "12 dk" (arayüz dilinin kısa birimleriyle)
pub fn dakika_metni(dk: u64) -> String {
    use crate::localization::{m, M};
    let (g, s, d) = (dk / 1440, (dk % 1440) / 60, dk % 60);
    let mut p = Vec::new();
    if g > 0 {
        p.push(format!("{g} {}", m(M::BirimGun)));
    }
    if s > 0 {
        p.push(format!("{s} {}", m(M::BirimSaat)));
    }
    if d > 0 && g == 0 {
        p.push(format!("{d} {}", m(M::BirimDakika)));
    }
    if p.is_empty() {
        p.push(format!("1 {}", m(M::BirimDakika)));
    }
    p.join(" ")
}

/// Saniye → "45 sn" / "3 dk" ...
pub fn saniye_metni(sn: i64) -> String {
    use crate::localization::{m, M};
    if sn < 60 {
        format!("{} {}", sn.max(1), m(M::BirimSaniye))
    } else {
        dakika_metni(((sn + 59) / 60) as u64)
    }
}

/// Yavaş modun aralığı ve geri sayımı: birkaç dakikaya kadar saniyeyle ("90 sn"), tam dakika ve uzunu dakikayla
pub fn aralik_metni(sn: u64) -> String {
    use crate::localization::{m, M};
    if sn >= 60 && (sn.is_multiple_of(60) || sn > 300) {
        dakika_metni(sn.div_ceil(60))
    } else {
        format!("{sn} {}", m(M::BirimSaniye))
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;

    const SIMDI: i64 = 1_796_400_000;

    #[test]
    fn gercek_chatroom_yaniti() {
        // kick.com/api/v2/channels/drb7h/chatroom (4 Aralık 2026)
        let v = json!({"id":4338066,"slow_mode":{"enabled":true,"message_interval":1},"subscribers_mode":{"enabled":true},
            "followers_mode":{"enabled":true,"min_duration":60},"emotes_mode":{"enabled":false},"account_age":{"enabled":false,"min_duration":0},"pinned_message":null});
        let a = ayarlar_ayristir(&v).unwrap();
        assert_eq!(a, SohbetAyarlari { abone_modu: true, takipci_modu: true, takip_dk: 60, emote_modu: false, yavas_sn: 1 });
        let v = json!({"id":1,"slow_mode":{"enabled":false,"message_interval":7},"subscribers_mode":{"enabled":false},"followers_mode":{"enabled":false,"min_duration":0},"emotes_mode":{"enabled":true}});
        let a = ayarlar_ayristir(&v).unwrap();
        assert!(!a.abone_modu && !a.takipci_modu && a.emote_modu && a.yavas_sn == 0);
        assert!(ayarlar_ayristir(&json!({"message":"x"})).is_none());
    }

    #[test]
    fn kilit_sirasi() {
        let herkes = SohbetAyarlari::default();
        let takip = SohbetAyarlari { takipci_modu: true, takip_dk: 10, ..Default::default() };
        let abone = SohbetAyarlari { abone_modu: true, takipci_modu: true, ..Default::default() };
        let yabanci = KanalIliskisi::default();
        // İlişki bilinmiyorsa kilit yok
        assert_eq!(kilit(&abone, None, SIMDI), Kilit::Acik);
        assert_eq!(kilit(&herkes, Some(&yabanci), SIMDI), Kilit::Acik);
        assert_eq!(kilit(&takip, Some(&yabanci), SIMDI), Kilit::TakipGerekli);
        assert_eq!(kilit(&abone, Some(&yabanci), SIMDI), Kilit::SadeceAbone);
        // Takip süresi: 4 dk önce takip etmiş, 10 dk gerekli → 6 dk kaldı
        let yeni = KanalIliskisi { takip_baslangic: Some(SIMDI - 240), ..Default::default() };
        assert_eq!(kilit(&takip, Some(&yeni), SIMDI), Kilit::TakipSuresi { kalan_dk: 6 });
        let eski = KanalIliskisi { takip_baslangic: Some(SIMDI - 3600), ..Default::default() };
        assert_eq!(kilit(&takip, Some(&eski), SIMDI), Kilit::Acik);
        // Abone: süresi dolmamış abonelik geçer, dolmuş geçmez
        let ab = KanalIliskisi { takip_baslangic: Some(SIMDI - 3600), abone: true, abonelik_bitis: Some(SIMDI + 100), ..Default::default() };
        assert_eq!(kilit(&abone, Some(&ab), SIMDI), Kilit::Acik);
        let bitmis = KanalIliskisi { abonelik_bitis: Some(SIMDI - 1), ..ab.clone() };
        assert_eq!(kilit(&abone, Some(&bitmis), SIMDI), Kilit::SadeceAbone);
        // Yasak her şeyden önce; yetkili her şeyden muaf
        let sus = KanalIliskisi { yasak: Some(Yasak { kalici: false, bitis: Some(SIMDI + 90) }), ..ab };
        assert_eq!(kilit(&herkes, Some(&sus), SIMDI), Kilit::Susturuldu { kalan_sn: 90 });
        let bitti = KanalIliskisi { yasak: Some(Yasak { kalici: false, bitis: Some(SIMDI - 5) }), ..Default::default() };
        assert_eq!(kilit(&herkes, Some(&bitti), SIMDI), Kilit::Acik);
        let kalici = KanalIliskisi { yasak: Some(Yasak { kalici: true, bitis: None }), ..Default::default() };
        assert_eq!(kilit(&herkes, Some(&kalici), SIMDI), Kilit::KaliciYasak);
        let mod_ = KanalIliskisi { yetkili: true, ..Default::default() };
        assert_eq!(kilit(&abone, Some(&mod_), SIMDI), Kilit::Acik);
    }

    #[test]
    fn yavas_mod_geri_sayimi() {
        let t0 = Instant::now();
        let sn = Duration::from_secs;
        let mut y = YavasMod::default();
        // Hiç mesaj gönderilmedi: beklenmez
        assert_eq!(y.kalan("a", 10, false, t0), sn(0));
        y.gonderildi("a", t0);
        assert_eq!(y.kalan("a", 10, false, t0), sn(10));
        assert_eq!(y.kalan("a", 10, false, t0 + Duration::from_millis(9500)), Duration::from_millis(500));
        assert_eq!(y.kalan("a", 10, false, t0 + sn(10)), sn(0));
        // Yetkili muaf; başka kanalda geri sayım yok, aynı kanala dönünce sürer
        assert_eq!(y.kalan("a", 10, true, t0), sn(0));
        assert_eq!(y.kalan("b", 10, false, t0), sn(0));
        // Geri sayım sürerken mod kapandı, uzadı, kısaldı, yeniden açıldı
        let t4 = t0 + sn(4);
        assert_eq!(y.kalan("a", 0, false, t4), sn(0));
        assert_eq!(y.kalan("a", 30, false, t4), sn(26));
        assert_eq!(y.kalan("a", 5, false, t4), sn(1));
        assert_eq!(y.kalan("a", 3, false, t4), sn(0));
        assert_eq!(y.kalan("a", 10, false, t4), sn(6));
    }

    #[test]
    fn yavas_mod_redler() {
        let t0 = Instant::now();
        let sn = Duration::from_secs;
        // Başarısız gönderim geri sayım başlatmaz
        let mut y = YavasMod::default();
        for h in [GonderimHatasi::Kod(0), GonderimHatasi::Kod(500), GonderimHatasi::Kod(403), GonderimHatasi::AsilYok] {
            y.reddedildi(h, "a", 10, t0);
            assert_eq!(y.kalan("a", 10, false, t0), sn(0), "{h:?}");
        }
        // Yavaş mod reddi: tam aralık; aralık bilinmiyorsa kısa bekleme
        y.reddedildi(GonderimHatasi::YavasMod, "a", 10, t0);
        assert_eq!(y.kalan("a", 10, false, t0), sn(10));
        let mut y = YavasMod::default();
        y.reddedildi(GonderimHatasi::YavasMod, "a", 0, t0);
        assert_eq!(y.kalan("a", 0, false, t0), HIZ_SINIRI_BEKLEME);
        // Genel hız sınırı yavaş mod kapalıyken ve yetkilide de bekletir, sonra kalkar
        let mut y = YavasMod::default();
        y.reddedildi(GonderimHatasi::HizSiniri, "a", 0, t0);
        assert_eq!(y.kalan("a", 0, true, t0), HIZ_SINIRI_BEKLEME);
        assert_eq!(y.kalan("a", 0, true, t0 + HIZ_SINIRI_BEKLEME), sn(0));
    }

    #[test]
    fn baska_yerden_yazilan_mesaj_geri_sayimi_baslatir() {
        let t0 = Instant::now();
        let sn = Duration::from_secs;
        let mut y = YavasMod::default();
        y.gonderildi("a", t0);
        // Buradan gönderilenin yansıması süreyi uzatmaz
        y.sohbette_goruldu("a", t0 + sn(2));
        assert_eq!(y.kalan("a", 10, false, t0 + sn(2)), sn(8));
        y.sohbette_goruldu("a", t0 + sn(6));
        assert_eq!(y.kalan("a", 10, false, t0 + sn(6)), sn(10));
    }

    #[test]
    fn red_sebepleri() {
        let site = |m: &str| red_sebebi(&json!({"status":{"error":true,"code":400,"message":m}}));
        assert_eq!(site("SLOW_MODE_ERROR"), Some(GonderimHatasi::YavasMod));
        assert_eq!(site("RATE_LIMIT_ERROR"), Some(GonderimHatasi::HizSiniri));
        assert_eq!(site("ORIGINAL_MESSAGE_NOT_FOUND_ERROR"), Some(GonderimHatasi::AsilYok));
        assert_eq!(site("BANNED_ERROR"), None);
        assert_eq!(red_sebebi(&json!({"data":{"type":"SLOW_MODE"}})), Some(GonderimHatasi::YavasMod));
        assert_eq!(red_sebebi(&json!("x")), None);
    }

    #[test]
    fn me_yaniti() {
        let i = iliski_ayristir(&json!({"subscription":{"expires_at":"2027-01-01T00:00:00.000000Z"},"is_super_admin":false,"is_following":true,
            "following_since":"2025-03-01T10:00:00.000000Z","is_broadcaster":false,"is_moderator":false,"banned":null,"has_notifications":true}));
        assert!(i.abone && i.abonelik_bitis.is_some() && i.takip_baslangic.is_some() && !i.yetkili && i.yasak.is_none());
        let i = iliski_ayristir(
            &json!({"subscription":null,"following_since":null,"is_moderator":true,"banned":{"permanent":false,"expires_at":"2026-12-04T20:00:00Z"}}),
        );
        assert!(!i.abone && i.takip_baslangic.is_none() && i.yetkili && i.yasak.as_ref().is_some_and(|y| !y.kalici && y.bitis.is_some()));
    }
}
