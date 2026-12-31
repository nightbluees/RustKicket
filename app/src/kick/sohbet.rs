//! RESMÎ OLMAYAN: Canlı sohbet okuma (Kick'in Centrifugo gerçek zamanlı sunucusu).
//!
//! kick.com'u oturum açmadan açan bir ziyaretçinin izlediği yol:
//!   1. POST web.kick.com/api/v1/realtime/connection       -> WebSocket adresi
//!   2. POST web.kick.com/api/v1/realtime/auth/connection  -> misafir token (~45 dk)
//!   3. WebSocket: connect -> subscribe chatrooms.{id}.v2; `{}` ping -> `{}` pong; süresi dolmadan refresh
//!
//! KURALLAR: Origin başlığı gönderilmez (kick.com taklidi yok). 401/403'te "Engellendi" olur ve
//! yeniden denenmez. Mesajlar günlüğe yazılmaz.

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio_tungstenite::tungstenite::{self, Message};

#[derive(Debug, Clone, PartialEq)]
pub enum Parca {
    Metin(String),
    Emote { id: u64, ad: String },
}

/// Gönderenin sohbet rozeti (Kick'in gösterdiği sırayla)
#[derive(Debug, Clone, PartialEq)]
pub enum Rozet {
    /// Rol rozeti (`badges[].type`): "moderator", "vip", "og"… — yazılı küçük etiket olarak çizilir
    Tur(String),
    /// Abone rozeti ve abonelik süresi (ay). Kanalın kendi rozet resmi, kanal bilgisindeki `subscriber_badges`'ten
    /// bu süreye göre seçilir; kanalın rozeti yoksa yazılı "Abone" etiketi çizilir.
    Abone { ay: u32 },
    /// Resimli rozet (`badges_v2`: seviye kalkanı, kozmetik rozetler). Yalnızca kick.com sunucularındaki resimler.
    Resim { url: String, ad: String },
}

/// Bir mesajın yanıtladığı asıl mesaj (`metadata.original_message` / `original_sender`)
#[derive(Debug, Clone, PartialEq)]
pub struct Yanit {
    pub mesaj_id: String,
    pub kullanici: String,
    /// Tek satırlık, kısaltılmış metin (`ozetle`); mesaj gelince bir kez hazırlanır
    pub ozet: String,
    /// Asıl mesaj silindi: metni artık gösterilmez
    pub silindi: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mesaj {
    pub id: String,
    /// Uygulamaya geliş sırası (sohbet paneli kaydırılınca listenin başı buna göre sabit tutulur)
    pub sira: u64,
    pub kullanici: String,
    pub kullanici_id: u64,
    pub renk: Option<[u8; 3]>,
    pub rozetler: Vec<Rozet>,
    pub parcalar: Vec<Parca>,
    pub yanit: Option<Box<Yanit>>,
    /// Yanıt zincirinin ilk mesajı (`thread_parent_id`); zincirde değilse None
    pub konu: Option<String>,
    /// Oturumdaki kullanıcıdan bahsediyor ya da onun mesajını yanıtlıyor (geldiğinde hesaplanır)
    pub bahis: bool,
    /// Arayüz: son çizimdeki (genişlik, yükseklik). Sohbet paneli ekran dışındaki mesajları yerleştirmeden bu
    /// yükseklikte boşluk bırakır (her video karesinde 100 mesajın hepsi yeniden yerleştirilmesin). 0 = henüz çizilmedi.
    pub cizim_olcusu: std::cell::Cell<[f32; 2]>,
}

impl Mesaj {
    /// Kick'in gönderdiği ham içerik (emoteler `[emote:kimlik:ad]` biçiminde): yanıt gönderirken ve kopyalarken kullanılır
    pub fn ham_icerik(&self) -> String {
        let mut s = String::new();
        for p in &self.parcalar {
            match p {
                Parca::Metin(t) => s.push_str(t),
                Parca::Emote { id, ad } => s.push_str(&format!("[emote:{id}:{ad}]")),
            }
        }
        s
    }

    /// `ad` (oturumdaki kullanıcı) bu mesajda anılıyor mu ya da mesaj onun mesajına mı yanıt? Kendi mesajı sayılmaz.
    pub fn bahsi_hesapla(&self, ad: &str) -> bool {
        !ad.is_empty()
            && !self.kullanici.eq_ignore_ascii_case(ad)
            && (self.yanit.as_ref().is_some_and(|y| y.kullanici.eq_ignore_ascii_case(ad))
                || self.parcalar.iter().any(|p| matches!(p, Parca::Metin(t) if bahsediyor(t, ad))))
    }

    /// Gönderen bu kanalda yayıncı, moderatör ya da Kick görevlisi mi (rozetinden)
    pub fn yetkili_rozeti(&self) -> bool {
        self.rozetler.iter().any(|r| matches!(r, Rozet::Tur(t) if matches!(t.as_str(), "broadcaster" | "moderator" | "staff")))
    }
}

/// Metinde "@ad" geçiyor mu: büyük/küçük harf ayrımı yok, ad bütün olarak eşleşir ("@ali", "@aliveli" içinde aranmaz;
/// "posta@ali" bahis değildir). Kick kullanıcı adları ASCII harf, rakam ve alt çizgiden oluşur; adres adlarında tire de olur.
pub fn bahsediyor(metin: &str, ad: &str) -> bool {
    let b = metin.as_bytes();
    let harf = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_');
    !ad.is_empty()
        && metin.match_indices('@').any(|(i, _)| {
            let son = i + 1 + ad.len();
            b.get(i + 1..son).is_some_and(|m| m.eq_ignore_ascii_case(ad.as_bytes()))
                && !(i > 0 && harf(b.get(i - 1)))
                && !harf(b.get(son))
                && !(b.get(son) == Some(&b'-') && harf(b.get(son + 1)))
        })
}

/// Alıntı satırında gösterilen metnin en uzun hâli (daha uzunu panele zaten sığmaz)
const OZET_SINIRI: usize = 160;

/// Mesajın tek satırlık özeti: emoteler adıyla, satır sonları ve art arda boşluklar tek boşluk
pub fn ozetle(parcalar: &[Parca]) -> String {
    let mut s = String::new();
    let mut n = 0;
    let sozcukler = parcalar.iter().flat_map(|p| {
        match p {
            Parca::Metin(t) => t.as_str(),
            Parca::Emote { ad, .. } => ad.as_str(),
        }
        .split_whitespace()
    });
    for sozcuk in sozcukler {
        if n > 0 {
            s.push(' ');
            n += 1;
        }
        for c in sozcuk.chars() {
            if n >= OZET_SINIRI {
                s.push('…');
                return s;
            }
            s.push(c);
            n += 1;
        }
    }
    s
}

/// Bir mesajda en çok bu kadar rozet gösterilir (Kick'in sohbeti de 4 ile sınırlar)
const EN_COK_ROZET: usize = 4;

/// `url` https ile kick.com (ya da alt alan adı) mı? Kullanıcı bilgisi (@) ya da port içeren adresler kabul edilmez.
/// Rozet resimleri yalnızca buradan alınır (sohbet verisindeki başka bir adrese istek gitmez); `uclar.json` da bununla denetlenir.
pub fn kick_resmi_mi(url: &str) -> bool {
    let Some(kalan) = url.strip_prefix("https://") else { return false };
    let sunucu = kalan.split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    !sunucu.contains(['@', ':']) && (sunucu == "kick.com" || sunucu.ends_with(".kick.com"))
}

/// Kozmetik/seviye rozetlerinin asıl resimleri çok büyük olabiliyor (ör. 3087x3087 PNG: açınca ~38 MB). Kick'in
/// resim sunucusu (ext.cdn.kick.com) `?width=` ile küçültülmüş sürüm verir (kick.com da böyle ister): 36 px istenir.
fn kucuk_rozet_adresi(url: &str) -> String {
    if url.starts_with("https://ext.cdn.kick.com/") && !url.contains('?') {
        format!("{url}?width=36")
    } else {
        url.to_string()
    }
}

/// `sender.identity` içindeki `badges` ve `badges_v2` → sıralı rozet listesi (sort_order; en çok 4)
fn rozetleri_ayristir(kimlik: Option<&Value>) -> Vec<Rozet> {
    let Some(k) = kimlik else { return Vec::new() };
    let sira = |b: &Value| b.get("sort_order").and_then(|x| x.as_u64()).unwrap_or(100);
    let mut v: Vec<(u64, Rozet)> = Vec::new();
    for b in k.get("badges").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(tur) = b.get("type").and_then(|t| t.as_str()) else { continue };
        let r = match (tur, b.get("count").and_then(|c| c.as_u64())) {
            ("subscriber", Some(n)) if n > 0 => Rozet::Abone { ay: n.min(u32::MAX as u64) as u32 },
            _ => Rozet::Tur(tur.to_string()),
        };
        v.push((sira(b), r));
    }
    for b in k.get("badges_v2").and_then(|x| x.as_array()).into_iter().flatten() {
        if b.get("selected").and_then(|s| s.as_bool()) == Some(false) {
            continue;
        }
        let Some(url) = b.get("image_url").and_then(|u| u.as_str()).filter(|u| kick_resmi_mi(u)) else { continue };
        let ad = match (b.get("name").and_then(|x| x.as_str()), b.pointer("/metadata/level").and_then(|x| x.as_u64())) {
            (Some("level"), Some(n)) => format!("Lv. {n}"),
            (Some(a), _) => a.to_string(),
            _ => String::new(),
        };
        v.push((sira(b), Rozet::Resim { url: kucuk_rozet_adresi(url), ad }));
    }
    // Sınır aşılırsa önce kozmetik/seviye resimleri düşer: kanal (abone) ve rol rozetleri her zaman kalır
    let resimli = v.iter().filter(|(_, r)| matches!(r, Rozet::Resim { .. })).count();
    let mut fazla = v.len().saturating_sub(EN_COK_ROZET).min(resimli);
    if fazla > 0 {
        // En sonda sıralananlar (büyük sort_order) önce düşer
        v.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
        v.retain(|(_, r)| {
            let at = fazla > 0 && matches!(r, Rozet::Resim { .. });
            fazla -= at as usize;
            !at
        });
    }
    v.sort_by_key(|(s, _)| *s);
    v.into_iter().map(|(_, r)| r).take(EN_COK_ROZET).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SohbetDurumu {
    Baglaniyor,
    Bagli,
    Koptu,
    Engellendi,
}

#[derive(Debug, Clone)]
pub enum SohbetOlayi {
    Durum(SohbetDurumu),
    Mesaj(Box<Mesaj>),
    Silindi(String),
    Temizlendi,
    /// Sohbet ayarları değişti (takipçi/abone/emote/yavaş mod)
    Ayarlar(crate::kick::sohbet_kurali::SohbetAyarlari),
    /// Bir kullanıcı yasaklandı / yasağı kalktı (kendimizsek ilişki yeniden sorulur)
    YasakDegisti(String),
}

fn web() -> String {
    std::env::var("RUSTKICKET_TEST_REALTIME").unwrap_or_else(|_| "https://web.kick.com/api/v1/realtime".into())
}

fn uuid4() -> String {
    let mut b = [0u8; 16];
    let _ = getrandom::fill(&mut b);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// "[emote:123:KEKW] merhaba" -> [Emote, Metin]
pub fn parcala(icerik: &str) -> Vec<Parca> {
    let mut sonuc = Vec::new();
    let mut kalan = icerik;
    while let Some(bas) = kalan.find("[emote:") {
        let Some(son) = kalan[bas..].find(']') else { break };
        let govde = &kalan[bas + 7..bas + son];
        let mut p = govde.splitn(2, ':');
        let (Some(id), Some(ad)) = (p.next().and_then(|x| x.parse::<u64>().ok()), p.next()) else {
            // Geçersiz etiket: metin olarak bırak
            sonuc.push(Parca::Metin(kalan[..bas + son + 1].to_string()));
            kalan = &kalan[bas + son + 1..];
            continue;
        };
        if bas > 0 {
            sonuc.push(Parca::Metin(kalan[..bas].to_string()));
        }
        sonuc.push(Parca::Emote { id, ad: ad.to_string() });
        kalan = &kalan[bas + son + 1..];
    }
    if !kalan.is_empty() {
        sonuc.push(Parca::Metin(kalan.to_string()));
    }
    sonuc
}

fn renk(hex: &str) -> Option<[u8; 3]> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}

/// Mesajın yanıtladığı asıl mesaj. Biçim canlı sohbetten doğrulandı (29 Ara 2026): `type:"reply"`,
/// `metadata.original_sender{id,username}`, `metadata.original_message{id,content}`, `thread_parent_id`.
fn yanit_ayristir(ic: &Value) -> Option<Box<Yanit>> {
    if ic.get("type").and_then(|t| t.as_str()) != Some("reply") {
        return None;
    }
    let metin = |yol: &str| ic.pointer(yol).and_then(|x| x.as_str()).unwrap_or_default();
    let (mesaj_id, kullanici) = (metin("/metadata/original_message/id"), metin("/metadata/original_sender/username"));
    if mesaj_id.is_empty() || kullanici.is_empty() {
        return None;
    }
    let ozet = ozetle(&parcala(metin("/metadata/original_message/content")));
    // Silinmiş asıl mesajın metni boş gelir
    Some(Box::new(Yanit { mesaj_id: mesaj_id.to_string(), kullanici: kullanici.to_string(), silindi: ozet.is_empty(), ozet }))
}

pub fn mesaj_ayristir(ic: &Value) -> Option<Mesaj> {
    let icerik = ic.get("content")?.as_str()?;
    Some(Mesaj {
        sira: 0,
        kullanici_id: ic.pointer("/sender/id").and_then(|x| x.as_u64()).unwrap_or(0),
        yanit: yanit_ayristir(ic),
        konu: ic.get("thread_parent_id").and_then(|x| x.as_str()).filter(|k| !k.is_empty()).map(String::from),
        bahis: false,
        id: ic.get("id").map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).unwrap_or_default(),
        kullanici: ic.pointer("/sender/username").and_then(|x| x.as_str()).unwrap_or("?").to_string(),
        renk: ic.pointer("/sender/identity/color").and_then(|x| x.as_str()).and_then(renk),
        rozetler: rozetleri_ayristir(ic.pointer("/sender/identity")),
        // Mantıksal sırada: Arapça çizilirken çevrilir (`tema::uzun_ham`)
        parcalar: parcala(icerik),
        cizim_olcusu: Default::default(),
    })
}

/// Centrifugo itmesindeki (push) olayı yorumlar.
pub fn olay_yorumla(v: &Value) -> Option<SohbetOlayi> {
    let pub_ = v.pointer("/push/pub/data")?;
    let olay = pub_.get("event")?.as_str()?;
    let ic = match pub_.get("data") {
        Some(Value::String(s)) => serde_json::from_str(s).unwrap_or(Value::Null),
        Some(o) => o.clone(),
        None => Value::Null,
    };
    match olay {
        "App\\Events\\ChatMessageEvent" => mesaj_ayristir(&ic).map(|m| SohbetOlayi::Mesaj(Box::new(m))),
        "App\\Events\\MessageDeletedEvent" => ic.pointer("/message/id").and_then(|x| x.as_str()).map(|s| SohbetOlayi::Silindi(s.to_string())),
        "App\\Events\\ChatroomClearEvent" => Some(SohbetOlayi::Temizlendi),
        "App\\Events\\ChatroomUpdatedEvent" => crate::kick::sohbet_kurali::ayarlar_ayristir(&ic).map(SohbetOlayi::Ayarlar),
        "App\\Events\\UserBannedEvent" | "App\\Events\\UserUnbannedEvent" => {
            ic.pointer("/user/username").and_then(|x| x.as_str()).map(|s| SohbetOlayi::YasakDegisti(s.to_string()))
        }
        _ => None,
    }
}

enum Bitis {
    Engellendi,
    Koptu(String),
}

async fn post(http: &reqwest::Client, url: &str, govde: Value) -> Result<Value, Bitis> {
    let y = http.post(url).json(&govde).send().await.map_err(|e| Bitis::Koptu(e.without_url().to_string()))?;
    let kod = y.status().as_u16();
    let sunucu = crate::kick::resmi_olmayan::sunucu_adi(&y);
    let metin = y.text().await.unwrap_or_default();
    if crate::kick::resmi_olmayan::engel_mi(kod, &sunucu, &metin) || kod == 401 || kod == 403 {
        return Err(Bitis::Engellendi);
    }
    if !(200..300).contains(&kod) {
        return Err(Bitis::Koptu(format!("HTTP {kod}")));
    }
    serde_json::from_str(&metin).map_err(|_| Bitis::Koptu("geçersiz yanıt".into()))
}

async fn misafir_token(http: &reqwest::Client, istemci_id: &str) -> Result<String, Bitis> {
    let v = post(http, &format!("{}/auth/connection", web()), json!({ "client_id": istemci_id })).await?;
    v.pointer("/data/token").and_then(|x| x.as_str()).map(String::from).ok_or(Bitis::Koptu("token yok".into()))
}

/// Bir Centrifugo oturumu: bağlan, `kanallar`a abone ol, gelen her itmeyi (push) `itme`ye ver.
/// `abone`: ilk aboneliğin onayı geldi (bağlandı). Sohbet ve izleyici sayısı aynı yolu kullanır.
async fn bir_oturum(http: &reqwest::Client, kanallar: &[String], abone: &impl Fn(), itme: &impl Fn(&Value)) -> Bitis {
    let istemci_id = uuid4();
    let tanim = json!({
        "client": { "id": istemci_id, "type": "web" },
        "capabilities": { "accepted_providers": [ { "provider": "centrifugo" } ] }
    });
    let v = match post(http, &format!("{}/connection", web()), tanim).await {
        Ok(v) => v,
        Err(b) => return b,
    };
    let Some(ws_url) = v
        .pointer("/data/connections")
        .and_then(|c| c.as_array())
        .and_then(|a| a.iter().find(|c| c.get("provider").and_then(|p| p.as_str()) == Some("centrifugo")))
        .and_then(|c| c.pointer("/credentials/url"))
        .and_then(|u| u.as_str())
        .map(String::from)
    else {
        return Bitis::Koptu("sunucu adresi yok".into());
    };
    let token = match misafir_token(http, &istemci_id).await {
        Ok(t) => t,
        Err(b) => return b,
    };

    // Origin başlığı YOK
    let mut ws = match tokio::time::timeout(Duration::from_secs(15), tokio_tungstenite::connect_async(&ws_url)).await {
        Ok(Ok((ws, _))) => ws,
        Ok(Err(tungstenite::Error::Http(y))) if matches!(y.status().as_u16(), 401 | 403) => return Bitis::Engellendi,
        Ok(Err(e)) => return Bitis::Koptu(e.to_string()),
        Err(_) => return Bitis::Koptu("zaman aşımı".into()),
    };
    if ws.send(Message::Text(json!({"id":1,"connect":{"token":token,"name":"rustkicket"}}).to_string().into())).await.is_err() {
        return Bitis::Koptu("gönderilemedi".into());
    }
    // Abonelik istekleri 2, 3, … kimlikleriyle; diğer istekler (refresh) bunların ardından
    let mut sonraki_id = 2 + kanallar.len() as u64;
    let mut yenileme: Option<Instant> = None;

    loop {
        // Sunucu ~25 sn'de bir ping atar; 60 sn ses yoksa bağlantı ölü kabul edilir.
        let kare = match tokio::time::timeout(Duration::from_secs(60), ws.next()).await {
            Err(_) => return Bitis::Koptu("sunucu yanıt vermiyor".into()),
            Ok(None) => return Bitis::Koptu("bağlantı kapandı".into()),
            Ok(Some(Err(e))) => return Bitis::Koptu(e.to_string()),
            Ok(Some(Ok(k))) => k,
        };
        let metin = match kare {
            Message::Text(t) => t,
            Message::Ping(p) => {
                let _ = ws.send(Message::Pong(p)).await;
                continue;
            }
            Message::Close(c) => return Bitis::Koptu(format!("kapatıldı: {c:?}")),
            _ => continue,
        };
        for satir in metin.split('\n').filter(|s| !s.trim().is_empty()) {
            let Ok(v) = serde_json::from_str::<Value>(satir) else { continue };
            if v.as_object().is_some_and(|o| o.is_empty()) {
                let _ = ws.send(Message::Text("{}".into())).await;
                continue;
            }
            if let Some(e) = v.get("error") {
                let kod = e.get("code").and_then(|c| c.as_u64()).unwrap_or(0);
                // 103 = yetkisiz, 109 = token süresi doldu
                if kod == 103 {
                    return Bitis::Engellendi;
                }
                return Bitis::Koptu(format!("sunucu hatası {e}"));
            }
            match v.get("id").and_then(|x| x.as_u64()) {
                Some(1) if v.get("connect").is_some() => {
                    let ttl = v.pointer("/connect/ttl").and_then(|x| x.as_u64());
                    yenileme = ttl.map(|t| Instant::now() + Duration::from_secs(t.saturating_sub(120).max(30)));
                    for (i, kanal) in kanallar.iter().enumerate() {
                        let _ = ws.send(Message::Text(json!({"id":2 + i as u64,"subscribe":{"channel":kanal}}).to_string().into())).await;
                    }
                    continue;
                }
                Some(2) if v.get("subscribe").is_some() => {
                    abone();
                    continue;
                }
                Some(_) => continue, // diğer abonelik ve refresh yanıtları
                None => {}
            }
            if v.get("push").is_some() {
                itme(&v);
            }
        }
        // Token süresi dolmadan yenile
        if yenileme.is_some_and(|z| Instant::now() >= z) {
            match misafir_token(http, &istemci_id).await {
                Ok(t) => {
                    let _ = ws.send(Message::Text(json!({"id":sonraki_id,"refresh":{"token":t}}).to_string().into())).await;
                    sonraki_id += 1;
                    yenileme = Some(Instant::now() + Duration::from_secs(30 * 60));
                }
                // Ağ kısa süreli kesildiyse çalışan bağlantı kapatılmaz: token'ın süresi dolmadan yeniden denenir
                Err(Bitis::Koptu(neden)) => {
                    tracing::info!("gerçek zamanlı bağlantı token'ı yenilenemedi ({neden}); yeniden denenecek");
                    yenileme = Some(Instant::now() + Duration::from_secs(30));
                }
                Err(b) => return b,
            }
        }
    }
}

/// Görev iptal edilene kadar çalışır; kopmalarda artan bekleme ile yeniden bağlanır.
pub async fn calistir(http: reqwest::Client, oda: u64, gonder: impl Fn(SohbetOlayi)) {
    let kanallar = [format!("chatrooms.{oda}.v2")];
    surekli(&http, &kanallar, "sohbet", &|d| gonder(SohbetOlayi::Durum(d)), &|v| {
        if let Some(o) = olay_yorumla(v) {
            gonder(o);
        }
    })
    .await
}

/// `bir_oturum`u iptal edilene (görev bırakılana) kadar sürdürür: kopmada 2, 4, 8 … en çok 30 sn bekleyip
/// yeniden bağlanır (uzun süre bağlı kaldıysa bekleme sıfırlanır). Sunucu reddederse (401/403) durur, aşılmaz.
pub async fn surekli(http: &reqwest::Client, kanallar: &[String], ad: &str, durum: &impl Fn(SohbetDurumu), itme: &impl Fn(&Value)) {
    let mut bekleme = 2u64;
    loop {
        durum(SohbetDurumu::Baglaniyor);
        let bas = Instant::now();
        match bir_oturum(http, kanallar, &|| durum(SohbetDurumu::Bagli), itme).await {
            Bitis::Engellendi => {
                tracing::warn!("{ad}: gerçek zamanlı sunucu bağlantıyı reddetti; aşılmayacak");
                durum(SohbetDurumu::Engellendi);
                return;
            }
            Bitis::Koptu(neden) => {
                tracing::info!("{ad} bağlantısı koptu: {neden}");
                durum(SohbetDurumu::Koptu);
            }
        }
        if bas.elapsed() > Duration::from_secs(120) {
            bekleme = 2; // uzun süre bağlı kaldıysa beklemeyi sıfırla
        }
        tokio::time::sleep(Duration::from_secs(bekleme)).await;
        bekleme = (bekleme * 2).min(30);
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn emote_parcalama() {
        assert_eq!(
            parcala("selam [emote:37226:KEKW] naber [emote:1:a]"),
            vec![
                Parca::Metin("selam ".into()),
                Parca::Emote { id: 37226, ad: "KEKW".into() },
                Parca::Metin(" naber ".into()),
                Parca::Emote { id: 1, ad: "a".into() }
            ]
        );
        assert_eq!(parcala("[emote:x:y] z"), vec![Parca::Metin("[emote:x:y]".into()), Parca::Metin(" z".into())]);
        assert_eq!(parcala("düz metin"), vec![Parca::Metin("düz metin".into())]);
    }

    #[test]
    fn renk_bozuksa_cokmez() {
        assert_eq!(renk("#FF8800"), Some([255, 136, 0]));
        assert_eq!(renk("#FF88"), None);
        assert_eq!(renk("ışık"), None); // 6 bayt ama harf sınırları çift değil
        assert_eq!(renk("aşaşş"), None);
        assert_eq!(renk("€€"), None); // 6 bayt
    }

    #[test]
    fn rozetler_gercek_bicim() {
        // kick.com sohbetinden (14 Ara): abone süresi + seviye ve kozmetik rozetler
        let k = json!({"color":"#1475E1",
            "badges":[{"type":"subscriber","text":"Subscriber","count":14,"sort_order":9},{"type":"moderator","text":"Moderator","sort_order":2}],
            "badges_v2":[
                {"name":"Flyby","badge_type":"global","image_url":"https://ext.cdn.kick.com/chat/badges/Flyby_1.png","selected":true,"sort_order":4},
                {"name":"level","badge_type":"global","image_url":"https://ext.cdn.kick.com/chat/badges/55_2.png","selected":true,"metadata":{"level":55},"sort_order":1},
                {"name":"Gizli","image_url":"https://ext.cdn.kick.com/x.png","selected":false,"sort_order":0},
                {"name":"Dis","image_url":"https://kotu.test/kick.com.png","selected":true,"sort_order":0}]});
        let r = rozetleri_ayristir(Some(&k));
        assert_eq!(
            r,
            vec![
                Rozet::Resim { url: "https://ext.cdn.kick.com/chat/badges/55_2.png?width=36".into(), ad: "Lv. 55".into() },
                Rozet::Tur("moderator".into()),
                Rozet::Resim { url: "https://ext.cdn.kick.com/chat/badges/Flyby_1.png?width=36".into(), ad: "Flyby".into() },
                Rozet::Abone { ay: 14 },
            ]
        );
        // Çok kozmetik rozet olsa da abone rozeti düşmez
        let cok = json!({"badges":[{"type":"subscriber","count":3,"sort_order":9}],
            "badges_v2":(0..6).map(|i| json!({"name":format!("k{i}"),"image_url":format!("https://ext.cdn.kick.com/{i}.png"),"sort_order":i})).collect::<Vec<_>>()});
        let r = rozetleri_ayristir(Some(&cok));
        assert_eq!(r.len(), 4);
        assert_eq!(r.last(), Some(&Rozet::Abone { ay: 3 }));
        assert!(matches!(&r[0], Rozet::Resim { ad, .. } if ad == "k0"));
        assert!(kick_resmi_mi("https://files.kick.com/channel_subscriber_badges/1/original.png"));
        assert!(!kick_resmi_mi("https://kick.com.kotu.test/a.png"));
        assert!(!kick_resmi_mi("https://user@kotu.test/a.png"));
        assert!(!kick_resmi_mi("http://files.kick.com/a.png"));
        assert_eq!(rozetleri_ayristir(None), vec![]);
    }

    #[test]
    fn yanit_gercek_bicim() {
        // Kick'in canlı sohbetindeki yanıt olayı (29 Ara 2026; adlar ve metinler değiştirildi)
        let ic = json!({"id":"2c186b21-d565-4535-9f87-d247fbba6cff","chatroom_id":26581095,"content":"katılıyorum [emote:37226:KEKW]","type":"reply",
            "sender":{"id":139,"username":"veli","slug":"veli","identity":{"color":"#4CFF75","badges":[]}},
            "metadata":{"original_sender":{"id":85056553,"username":"Ali_Can"},
                "original_message":{"id":"01a2c272-2d8e-7c91-bef0-d3424f032e7b","content":"bugün  çok iyi\n[emote:5:LUL]"},"message_ref":"1798558636762"},
            "thread_parent_id":"01a2c26d-3f70-7418-8ba2-4dfcd7435a3e"});
        let m = mesaj_ayristir(&ic).unwrap();
        let y = m.yanit.as_ref().unwrap();
        assert_eq!((y.mesaj_id.as_str(), y.kullanici.as_str()), ("01a2c272-2d8e-7c91-bef0-d3424f032e7b", "Ali_Can"));
        assert_eq!((y.ozet.as_str(), y.silindi), ("bugün çok iyi LUL", false));
        assert_eq!(m.konu.as_deref(), Some("01a2c26d-3f70-7418-8ba2-4dfcd7435a3e"));
        assert_eq!((m.kullanici_id, m.ham_icerik().as_str()), (139, "katılıyorum [emote:37226:KEKW]"));
        // Kendi mesajımıza yanıt da bahistir (ad büyük/küçük harfe bakmadan)
        assert!(m.bahsi_hesapla("ali_can") && !m.bahsi_hesapla("ali") && !m.bahsi_hesapla(""));

        // Düz mesajda alıntı yok; asıl mesajı eksik/bozuk yanıt düz mesaj olarak gösterilir
        let duz = json!({"id":"a","content":"x","type":"message","sender":{"username":"b"},"metadata":{"message_ref":"1"}});
        assert!(mesaj_ayristir(&duz).is_some_and(|m| m.yanit.is_none() && m.konu.is_none()));
        for bozuk in [json!(null), json!({}), json!({"original_message":{"id":"1"}}), json!({"original_message":5,"original_sender":[]})] {
            let ic = json!({"id":"a","content":"x","type":"reply","sender":{"username":"b"},"metadata":bozuk});
            assert!(mesaj_ayristir(&ic).is_some_and(|m| m.yanit.is_none()));
        }
        // Asıl mesajın metni yoksa silinmiştir
        let ic = json!({"content":"x","type":"reply","sender":{"username":"b"},"metadata":{"original_message":{"id":"1","content":""},"original_sender":{"username":"c"}}});
        assert!(mesaj_ayristir(&ic).unwrap().yanit.unwrap().silindi);
    }

    #[test]
    fn bahis_ad_siniri() {
        for m in ["@ali", "selam @ali!", "@ALI naber", "(@Ali)", "@veli @ali", "@ali'ye", "@@ali", "şu @ali, bu", "@ali-", "こんにちは@aliさん", "@ali\nnaber"]
        {
            assert!(bahsediyor(m, "ali"), "{m}");
        }
        for m in ["ali", "@aliveli", "@ali_1", "@ali2", "posta@ali", "@ ali", "@al", "@ali-veli", "@", "", "@şali"] {
            assert!(!bahsediyor(m, "ali"), "{m}");
        }
        assert!(bahsediyor("@Ali_Can?", "ali_can"));
        assert!(!bahsediyor("@ali", ""));
        // Kendi yazdığımız mesaj bize bahis sayılmaz
        let m = mesaj_ayristir(&json!({"content":"@ali deneme","sender":{"username":"Ali"}})).unwrap();
        assert!(!m.bahsi_hesapla("ali"));
    }

    #[test]
    fn ozet_kisalir() {
        let o = ozetle(&parcala(&"ş".repeat(400)));
        assert_eq!(o.chars().count(), OZET_SINIRI + 1);
        assert!(o.ends_with('…'));
        assert_eq!(ozetle(&parcala("  a \n b[emote:1:KEKW]c ")), "a b KEKW c");
        assert_eq!(ozetle(&parcala("   ")), "");
    }

    #[test]
    fn mesaj_ve_olaylar() {
        let ic = json!({"id":"m1","content":"hi [emote:5:LUL]","sender":{"username":"ali","identity":{"color":"#FF8800","badges":[{"type":"moderator"}]}}});
        let push = json!({"push":{"channel":"chatrooms.1.v2","pub":{"data":{"event":"App\\Events\\ChatMessageEvent","data": ic.to_string()}}}});
        match olay_yorumla(&push) {
            Some(SohbetOlayi::Mesaj(m)) => {
                assert_eq!(m.kullanici, "ali");
                assert_eq!(m.renk, Some([255, 136, 0]));
                assert_eq!(m.rozetler, vec![Rozet::Tur("moderator".into())]);
                assert_eq!(m.parcalar.len(), 2);
            }
            o => panic!("beklenmeyen: {o:?}"),
        }
        let sil = json!({"push":{"pub":{"data":{"event":"App\\Events\\MessageDeletedEvent","data":"{\"message\":{\"id\":\"m1\"}}"}}}});
        assert!(matches!(olay_yorumla(&sil), Some(SohbetOlayi::Silindi(id)) if id == "m1"));
    }
}
