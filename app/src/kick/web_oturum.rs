//! Kick HESABIYLA GİRİŞ (geliştirici uygulaması gerekmez) — resmî olmayan.
//!
//! İnceleme (REA, 4 Aralık 2026, kick.com web istemcisinin JS paketleri):
//! - Site, kullanıcının `session_token` çerezini `Authorization: Bearer <token>` olarak gönderiyor
//!   (istek sarmalayıcısı: Accept: application/json, Content-Type: application/json).
//! - Kullanıcı bilgisi: `GET kick.com/api/v1/user`.
//! - Sohbete mesaj: `POST kick.com/api/v2/messages/send/{chatroomId}`, gövde
//!   `{"content": "...", "type": "message", "message_ref": "<zaman damgası>"}`.
//!   Yanıtta `status.error` true ise gönderilmemiştir; sebep `status.message` alanındadır.
//! - Yanıt (reply; 29 Aralık 2026, sitenin sohbet paketi ve canlı sohbet): aynı uç, gövde
//!   `{"content", "type": "reply", "metadata": {"original_message": {"id","content"}, "original_sender": {"id","username"}},
//!   "message_ref", "thread_parent_id": "<zincirin ilk mesajı>"}`.
//! - Şifreyle giriş (`/mobile/login`, `web.kick.com/api/v1/user/identity/login`) Kasada bot korumasının
//!   listesinde (`KPSDK.configure`): bu uçlar tarayıcıda çalışan korumanın ürettiği belirteci istiyor.
//!   RustKicket bu korumayı AŞMAZ ve kullanıcının şifresini HİÇ almaz. Bu yüzden giriş, Kick'in gerçek giriş
//!   sayfasını açan ayrı pencerede (giriş yardımcısı, `yardimci.rs`) yapılır.
//!   Mesaj gönderme ucu Kasada listesinde DEĞİL.
//!
//! Anahtar yalnızca istek başlığında gider; günlüğe, ayar dosyasına ya da komut kanalına yazılmaz.

use crate::kick::resmi::Hata;
use crate::kick::resmi_olmayan::{json_iste, sunucu_adi, yanit_hatasi};
use crate::kick::sohbet_kurali::{red_sebebi, GonderimHatasi};
use crate::kick::uclar::uclar;
use serde_json::{json, Value};

/// Oturum anahtarının sahibi
#[derive(Debug, Clone, PartialEq)]
pub struct WebKullanici {
    pub id: u64,
    pub ad: String,
}

/// Yanıttan kullanıcı kimliği ve adı (biçim farklarına dayanıklı)
pub fn kullanici_ayristir(v: &Value) -> Option<WebKullanici> {
    let kok = v.get("data").filter(|d| d.is_object()).unwrap_or(v);
    let id = ["/id", "/user_id", "/user/id"].iter().find_map(|p| kok.pointer(p).and_then(|x| x.as_u64()))?;
    let ad = ["/username", "/user/username", "/name", "/streamer_channel/slug"]
        .iter()
        .find_map(|p| kok.pointer(p).and_then(|x| x.as_str()))
        .unwrap_or_default()
        .to_string();
    (id > 0).then_some(WebKullanici { id, ad })
}

/// Anahtarı doğrula ve sahibini öğren
pub async fn kullanici(http: &reqwest::Client, anahtar: &str) -> Result<WebKullanici, Hata> {
    let u = uclar();
    let v = json_iste("kullanıcı bilgisi", u.basliklar(http.get(u.site_adresi(&u.kullanici, "", 0)).bearer_auth(anahtar))).await?;
    // Giriş yapılmamışsa bazı sürümler 200 + boş gövde döndürür
    kullanici_ayristir(&v).ok_or(Hata::Yetki(401))
}

/// Yanıtlanan mesaj (gönderilecek yanıtın hedefi)
#[derive(Debug, Clone, PartialEq)]
pub struct YanitHedefi {
    pub mesaj_id: String,
    pub kullanici: String,
    pub kullanici_id: u64,
    /// Asıl mesajın ham içeriği (emoteler `[emote:kimlik:ad]` biçiminde)
    pub icerik: String,
    /// Yanıt zincirinin ilk mesajı (asıl mesaj bir zincirdeyse)
    pub konu: Option<String>,
}

/// Sitenin gönderdiği gövde: düz mesaj ya da yanıt
pub fn mesaj_govdesi(metin: &str, yanit: Option<&YanitHedefi>, ref_no: &str) -> Value {
    match yanit {
        None => json!({ "content": metin, "type": "message", "message_ref": ref_no }),
        Some(y) => json!({
            "content": metin,
            "type": "reply",
            "metadata": {
                "original_message": { "id": y.mesaj_id, "content": y.icerik },
                "original_sender": { "id": y.kullanici_id, "username": y.kullanici },
            },
            "message_ref": ref_no,
            "thread_parent_id": y.konu.as_ref().unwrap_or(&y.mesaj_id),
        }),
    }
}

/// Sunucunun yanıtı → gönderildi mi, neden gönderilmedi
fn gonderim_sonucu(kod: u16, sunucu: &str, govde: &str) -> Result<(), GonderimHatasi> {
    let v = serde_json::from_str::<Value>(govde).unwrap_or(Value::Null);
    let hata = yanit_hatasi(kod, sunucu, govde);
    // 200 ama Kick reddettiyse (yavaş mod, takipçi modu, yasak…) `status.error` true gelir
    if hata.is_none() && v.pointer("/status/error").and_then(|x| x.as_bool()) != Some(true) {
        return Ok(());
    }
    if let Some(h) = red_sebebi(&v) {
        return Err(h);
    }
    let k = match hata {
        Some(Hata::Yetki(k) | Hata::Sunucu(k)) => k,
        Some(Hata::TooManyRequests) => 429,
        Some(Hata::Engellendi | Hata::IcerikKisitli) => 403,
        Some(_) => kod,
        None => match v.pointer("/status/code").and_then(|x| x.as_u64()).unwrap_or(400) as u16 {
            200 => 400,
            k => k,
        },
    };
    Err(if k == 429 { GonderimHatasi::HizSiniri } else { GonderimHatasi::Kod(k) })
}

/// Sohbete mesaj ya da yanıt gönder
pub async fn mesaj_gonder(http: &reqwest::Client, anahtar: &str, oda: u64, metin: &str, yanit: Option<&YanitHedefi>) -> Result<(), GonderimHatasi> {
    let u = uclar();
    let ref_no = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string();
    let govde = mesaj_govdesi(metin, yanit, &ref_no);
    let y = u
        .basliklar(http.post(u.site_adresi(&u.mesaj_gonder, "", oda)).header("Accept", "application/json").bearer_auth(anahtar).json(&govde))
        .send()
        .await
        .map_err(|_| GonderimHatasi::Kod(0))?;
    let kod = y.status().as_u16();
    let sunucu = sunucu_adi(&y);
    let sonuc = gonderim_sonucu(kod, &sunucu, &y.text().await.unwrap_or_default());
    if let Err(h) = sonuc {
        tracing::warn!("sohbet mesajı (web oturumu) gönderilemedi: {h:?} (HTTP {kod})");
    }
    sonuc
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn mesaj_govdeleri() {
        assert_eq!(mesaj_govdesi("selam", None, "17"), json!({"content":"selam","type":"message","message_ref":"17"}));
        // kick.com sohbet paketinin yanıt gövdesi (29 Ara 2026)
        let mut y =
            YanitHedefi { mesaj_id: "m-1".into(), kullanici: "Ali_Can".into(), kullanici_id: 42, icerik: "iyi [emote:5:LUL]".into(), konu: Some("m-0".into()) };
        assert_eq!(
            mesaj_govdesi("katılıyorum", Some(&y), "17"),
            json!({"content":"katılıyorum","type":"reply",
                "metadata":{"original_message":{"id":"m-1","content":"iyi [emote:5:LUL]"},"original_sender":{"id":42,"username":"Ali_Can"}},
                "message_ref":"17","thread_parent_id":"m-0"})
        );
        // Zincirde olmayan mesaja verilen yanıt zinciri o mesajla başlatır
        y.konu = None;
        assert_eq!(mesaj_govdesi("x", Some(&y), "1")["thread_parent_id"], json!("m-1"));
    }

    #[test]
    fn gonderim_sonuclari() {
        let red = |m: &str| json!({"status":{"error":true,"code":400,"message":m}}).to_string();
        assert_eq!(gonderim_sonucu(200, "", r#"{"status":{"error":false,"code":200}}"#), Ok(()));
        assert_eq!(gonderim_sonucu(200, "", ""), Ok(()));
        // Sebep hem 200'lük hem hata kodlu yanıtta okunur
        for kod in [200, 400, 403, 429] {
            assert_eq!(gonderim_sonucu(kod, "", &red("SLOW_MODE_ERROR")), Err(GonderimHatasi::YavasMod), "{kod}");
        }
        assert_eq!(gonderim_sonucu(400, "", &red("ORIGINAL_MESSAGE_NOT_FOUND_ERROR")), Err(GonderimHatasi::AsilYok));
        assert_eq!(gonderim_sonucu(200, "", &red("BANNED_ERROR")), Err(GonderimHatasi::Kod(400)));
        assert_eq!(gonderim_sonucu(200, "", r#"{"status":{"error":true,"code":429}}"#), Err(GonderimHatasi::HizSiniri));
        assert_eq!(gonderim_sonucu(429, "", ""), Err(GonderimHatasi::HizSiniri));
        assert_eq!(gonderim_sonucu(401, "", "{}"), Err(GonderimHatasi::Kod(401)));
        assert_eq!(gonderim_sonucu(500, "", "<html>"), Err(GonderimHatasi::Kod(500)));
        assert_eq!(gonderim_sonucu(403, "cloudflare", "<html>"), Err(GonderimHatasi::Kod(403)));
    }

    #[test]
    fn kullanici_bicimleri() {
        assert_eq!(kullanici_ayristir(&json!({"id": 5, "username": "Ornek"})), Some(WebKullanici { id: 5, ad: "Ornek".into() }));
        assert_eq!(kullanici_ayristir(&json!({"data": {"user": {"id": 7, "username": "a"}}})).map(|k| k.id), Some(7));
        assert_eq!(kullanici_ayristir(&json!({"message": "Unauthenticated."})), None);
        assert_eq!(kullanici_ayristir(&json!({"id": 0})), None);
    }
}
