<div dir="rtl">

<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo-light.png">
    <img alt="RustKicket" src="docs/images/logo-dark.png" width="200">
  </picture>
</h1>

**عميل سطح مكتب خفيف وسريع لـ Kick على Windows، يحترم خصوصيتك.**

[English](README.md) · [Türkçe](README.tr.md) · [Español](README.es.md) · [Português](README.pt.md) · [Русский](README.ru.md) · **العربية**

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Language](https://img.shields.io/badge/language-Rust-B7410E?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)
![Telemetry](https://img.shields.io/badge/telemetry-none-brightgreen)

[الميزات](#الميزات) · [لقطات الشاشة](#لقطات-الشاشة) · [التثبيت](#التثبيت) · [خيارات الحساب](#خيارات-الحساب-اختياري) ·
[الخصوصية والأمان](#الخصوصية-والأمان) · [البناء](#البناء-من-الشفرة-المصدرية)

</div>

https://github.com/user-attachments/assets/5e5dd6bb-17c6-4648-be42-80ede45722f1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/showcase-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/showcase-light.png">
  <img alt="RustKicket: عميل سطح مكتب خفيف وسريع لـ Kick يحترم خصوصيتك. بلا حساب، بلا قياس عن بُعد، مكتوب بالكامل بلغة Rust، مفتوح المصدر." src="docs/images/showcase-dark.png" width="100%">
</picture>

> [!NOTE]
> RustKicket مشروع مستقل. ليس منتجًا رسميًا من Kick ولا يرتبط بـ Kick بأي شكل.

## لماذا RustKicket؟

- **لا حاجة إلى حساب.** افتح بثًا وشاهده. التسجيل أو تسجيل الدخول أو ضبط أي إعداد ليس إلزاميًا أبدًا.
- **خفيف.** مكتوب بالكامل بلغة Rust؛ لا يعمل أي محرك متصفح داخل التطبيق الرئيسي. يتراوح استهلاك الذاكرة عادةً بين 130 و170 ميغابايت ويبقى غالبًا دون 200 ميغابايت، بحسب جودة البث وجهازك.
- **بلا إعلانات ولا قياس عن بُعد.** لا يتصل التطبيق إلا بخوادم Kick (وبـ GitHub للتحديثات)، وكل تشغيل للاختبارات يتحقق من ذلك تلقائيًا.
- **كلمة مرورك لا تدخل التطبيق أبدًا.** إذا اخترت تسجيل الدخول، فإنك تفعل ذلك في صفحة Kick نفسها، في نافذة منفصلة.
- **تأخير منخفض.** تشاهد البث افتراضيًا بتأخر يبلغ نحو 3–4 ثوانٍ، وهو قريب من مشغّل Kick على الويب. [كيف يعمل](#تأخير-البث-المباشر)

## الميزات

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.png">
  <img alt="الميزات: التصفح والمشاهدة وقراءة الدردشة والمفضلة المحلية والسمات واللغات الست تعمل دون حساب؛ أما إرسال الرسائل وقائمة المتابعة في Kick فتتطلب تسجيل دخول اختياريًا." src="docs/images/features-dark.png" width="100%">
</picture>

| المجال | ما يقدّمه | هل يلزم حساب؟ |
|---|---|---|
| **التصفح** | البثوث المباشرة والفئات، البحث عن القنوات، تصفية حسب اللغة، الترتيب، معاينة مباشرة على البطاقات | لا |
| **المشاهدة** | اختيار الجودة، وضع المسرح، ملء الشاشة، وضع «مستقر» / «تأخير منخفض»، وضع الصوت فقط، معلومات القناة مع عدد المتابعين والمشاهدين | لا |
| **المشغل المصغر** | انقل البث إلى نافذة صغيرة تبقى في المقدمة (صورة داخل صورة) يمكنك تحريكها وتغيير حجمها؛ وتابع التصفح أو صغّر النافذة الرئيسية أثناء تشغيله | لا |
| **إضاءة سينمائية** | توهّج ناعم حول الفيديو يتبع ألوان البث ويصل إلى اللوحة اليسرى والدردشة والقائمة العلوية. مفعّلة افتراضيًا؛ ويمكن إيقافها من الإعدادات ← المظهر أو من قائمة المشغّل | لا |
| **القنوات المقترحة** | الاقتراحات في اللوحة الجانبية تتبع منطقتك ولغتك. تُقرأ المنطقة من إعدادات Windows ولا تُرسل إلى أي مكان | لا |
| **القائمة العلوية** | الرئيسية وتصفّح وبحث في الوسط؛ وفي النوافذ الضيقة تتحوّل النصوص إلى أيقونات | لا |
| **قراءة الدردشة** | الشارات، الرموز التعبيرية، قواعد الدردشة؛ عند إغلاق الدردشة ينقطع الاتصال تمامًا | لا |
| **المفضلة المحلية** | احفظ القنوات بزر النجمة؛ تُحفظ القائمة على هذا الحاسوب فقط | لا |
| **الكتابة في الدردشة** | الدردشة بحساب Kick الخاص بك | نعم ([اختياري](#خيارات-الحساب-اختياري)) |
| **قائمة المتابعة في Kick** | القنوات التي تتابعها في Kick وحالة بثها؛ المتابعة / إلغاء المتابعة بزر Kick نفسه | نعم ([اختياري](#خيارات-الحساب-اختياري)) |
| **المظهر** | ثلاث سمات (أسود AMOLED، داكن، فاتح)، حجم الواجهة من 70٪ إلى 130٪ | لا |
| **اللغات** | English، Türkçe، Español، Português، Русский، العربية | لا |

يجعل Kick بعض الفئات (مثل Slots & Casino) غير متاحة على بعض الاتصالات. يخبرك RustKicket عند حدوث ذلك ولا يتجاوز هذا القيد.

**هل تُحتسب مشاهدتي؟** بحسب ما تمكنّا من التحقق منه، لا تُضاف المشاهدة عبر RustKicket حاليًا إلى عدد مشاهدي القناة. يُبلغ موقع Kick عن مشاهديه عبر اتصال خاص به، ولا نعرف طريقة رسمية تتيح لتطبيقات الطرف الثالث القيام بالأمر نفسه. وقد يبدو تقليد الموقع كأنه برنامج لزيادة المشاهدات، لذلك لا يفعل RustKicket ذلك. سنضيف هذا الدعم عندما يسمح Kick به. وحتى ذلك الحين، إذا أردت أن تُحتسب مشاهدتك، فشاهد البث على موقع Kick.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/themes-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/themes-light.png">
  <img alt="السمات واللغات: سمات أسود AMOLED وداكن وفاتح، حجم الواجهة من 70٪ إلى 130٪، ست لغات." src="docs/images/themes-dark.png" width="100%">
</picture>

## تأخير البث المباشر

في وضع **«تأخير منخفض»** (الوضع الافتراضي) يتأخر RustKicket عن البث عادةً بنحو **3–4 ثوانٍ**. أما مشغّل HLS القياسي فيبدأ متأخرًا بثلاثة أضعاف المدة المستهدفة للمقطع، أي نحو 18 ثانية على Kick.

- **يبدأ من حافة البث المباشر.** تعلن قوائم التشغيل في Kick عن مقاطع الفيديو القادمة مسبقًا (`EXT-X-PREFETCH`)، وتتجاهل المشغّلات القياسية هذه الأسطر. يستخدمها RustKicket: يبدأ التشغيل من المقطع الذي ما زال قيد الإنتاج، وتُعرض البيانات فور وصولها.
- **يبدأ بسرعة.** مع الاتصال السريع تُملأ الذاكرة المؤقتة من مقاطع مكتملة، ويُتخطى الفائض قبل بدء التشغيل، فيبدأ البث أسرع دون أن يتأخر أكثر عن المباشر. يمكنك تغيير ذلك من الإعدادات ← الفيديو.
- **مخزن مؤقت يتكيّف مع اتصالك.** يبدأ بـ 3 ثوانٍ، وإذا تقطّع الاتصال يكبر تدريجيًا حتى 8 ثوانٍ، ثم يصغر من جديد ويعود إلى حافة البث المباشر.
- **قياس لا تقدير.** يُحسب التأخير من الطوابع الزمنية في البث نفسه، ويظهر مباشرةً في شريط المشغّل.
- **لا تضحية بجودة الصورة من أجل السرعة.** لا تُخفَّض الجودة تلقائيًا أبدًا، وهي نفسها في الوضعين. أما وضع **«مستقر»** فيعرض البث بتأخر أكبر، وهو مخصص للاتصالات غير الموثوقة.

**مقارنةً بمشغّل Kick على الويب:** في اختبار متزامن على بث واحد (ديسمبر 2026) تأخر RustKicket عنه بنحو 1.5 ثانية. وجزء كبير من هذا الفارق مقصود: يُبقي RustKicket نحو 3 ثوانٍ من الفيديو جاهزة، مقابل نحو ثانيتين في مشغّل Kick، ما يترك هامشًا أكبر لامتصاص تقلبات الشبكة القصيرة. تختلف النتيجة بحسب البث واتصالك.

## لقطات الشاشة

لقطات حقيقية من التطبيق بالواجهة الإنجليزية. انقر على الصورة لعرضها بالحجم الكامل. البثوث والأسماء ورسائل الدردشة ملك لأصحابها.

<p align="center">
  <a href="docs/images/screenshots/watch.webp"><img src="docs/images/screenshots/watch.webp" alt="المشاهدة مع الإضاءة السينمائية" width="100%"></a><br>
  <sub><b>المشاهدة مع الإضاءة السينمائية</b></sub>
</p>

<table>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/home.webp"><img src="docs/images/screenshots/home.webp" alt="الرئيسية" width="100%"></a><br><sub><b>الرئيسية</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/categories.webp"><img src="docs/images/screenshots/categories.webp" alt="التصفح: الفئات" width="100%"></a><br><sub><b>التصفح: الفئات</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/category.webp"><img src="docs/images/screenshots/category.webp" alt="صفحة فئة" width="100%"></a><br><sub><b>صفحة فئة</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/player-menu.webp"><img src="docs/images/screenshots/player-menu.webp" alt="قائمة المشغّل: الجودة ووضع الصوت والإضاءة السينمائية" width="100%"></a><br><sub><b>قائمة المشغّل: الجودة ووضع الصوت والإضاءة السينمائية</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theater.webp"><img src="docs/images/screenshots/theater.webp" alt="وضع المسرح" width="100%"></a><br><sub><b>وضع المسرح</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-dark.webp"><img src="docs/images/screenshots/theme-dark.webp" alt="السمة الداكنة" width="100%"></a><br><sub><b>السمة الداكنة</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-light.webp"><img src="docs/images/screenshots/theme-light.webp" alt="السمة الفاتحة" width="100%"></a><br><sub><b>السمة الفاتحة</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-general.webp"><img src="docs/images/screenshots/settings-general.webp" alt="الإعدادات: عام" width="100%"></a><br><sub><b>الإعدادات: عام</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-appearance.webp"><img src="docs/images/screenshots/settings-appearance.webp" alt="الإعدادات: المظهر" width="100%"></a><br><sub><b>الإعدادات: المظهر</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-video.webp"><img src="docs/images/screenshots/settings-video.webp" alt="الإعدادات: الفيديو" width="100%"></a><br><sub><b>الإعدادات: الفيديو</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-account.webp"><img src="docs/images/screenshots/settings-account.webp" alt="الإعدادات: الحساب" width="100%"></a><br><sub><b>الإعدادات: الحساب</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-about.webp"><img src="docs/images/screenshots/settings-about.webp" alt="الإعدادات: حول" width="100%"></a><br><sub><b>الإعدادات: حول</b></sub></td>
  </tr>
</table>

## التثبيت

**المتطلبات:** Windows 10 أو 11 (64 بت). يتطلب تسجيل الدخول بحساب Kick أيضًا Microsoft Edge WebView2، وهو مثبّت
مسبقًا في Windows 11.

1. نزّل الملف `RustKicket-<version>-setup.exe` من صفحة [Releases](../../releases).
2. شغّله. لا يحتاج إلى صلاحيات المسؤول؛ يُثبَّت في مجلد المستخدم ويضيف اختصارات إلى سطح المكتب وقائمة ابدأ.

**النسخة المحمولة:** نزّل `RustKicket-<version>-windows-x64.zip` بدلًا من ذلك، وفك ضغطه في أي مجلد، ثم شغّل
`rustkicket.exe`.

مكوّنات GStreamer اللازمة للفيديو مضمّنة في النسختين. لإزالة التطبيق استخدم إعدادات Windows ← التطبيقات؛ وفي النسخة
المحمولة يكفي حذف المجلد. وإذا أردت حذف بياناتك الشخصية أيضًا، فراجع
[أين تخزن البيانات؟](#أين-تخزن-البيانات)

## خيارات الحساب (اختياري)

لـ RustKicket ثلاثة مستويات للاستخدام. المستوى الافتراضي لا يحتاج إلى حساب؛ والمستويان الآخران اختياريان تمامًا
ويمكن تفعيلهما أو إيقافهما في أي وقت.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/account-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/account-light.png">
  <img alt="خيارات الحساب: ضيف (افتراضي)، حساب Kick (اختياري) وتطبيق المطوّر الخاص بك (متقدم)، إضافة إلى كيفية تسجيل الدخول إلى Kick في نافذة منفصلة." src="docs/images/account-dark.png" width="100%">
</picture>

### 1. دون حساب (افتراضي)

لا شيء يحتاج إلى إعداد. التصفح والبحث والمشاهدة وقراءة الدردشة والمفضلة المحلية وجميع الإعدادات تعمل دون حساب. في
هذا المستوى لا تُخزَّن أي بيانات جلسة على حاسوبك.

### 2. تسجيل الدخول بحساب Kick

**ما يضيفه:** الكتابة في الدردشة، وقائمة المتابعة في Kick، والمتابعة / إلغاء المتابعة في Kick.

**كيف يعمل:**

- عند الضغط على **سجّل الدخول بحساب Kick** تُفتح صفحة تسجيل الدخول الحقيقية لـ Kick في نافذة منفصلة. تكتب كلمة
  المرور ورمز التحقق بخطوتين مباشرة في Kick.
- بعد تسجيل الدخول تُغلق تلك النافذة وعملية المتصفح التي تقف خلفها تمامًا.
- لا يتلقى التطبيق سوى مفتاح الجلسة الذي يصدره Kick بعد تسجيل الدخول، ويُحفظ مشفّرًا في مدير بيانات الاعتماد في
  Windows.
- عند **تسجيل الخروج** يُحذف مفتاح الجلسة وملفات تعريف الارتباط لنافذة تسجيل الدخول والنسخة المحلية من قائمة
  متابعتك.

### 3. تطبيق المطوّر الخاص بك (متقدم)

معظم المستخدمين لا يحتاجون إلى هذا. إذا أنشأت تطبيق مطوّر خاصًا بك في Kick، يمكنك إدخال بياناته لجلب القوائم من
واجهة Kick البرمجية الرسمية وتسجيل الدخول عبر OAuth الرسمي.

1. أنشئ تطبيق مطوّر في Kick واستخدم عنوان إعادة التوجيه التالي:
   `http://localhost:53682/callback`
2. في RustKicket افتح **الإعدادات ← الحساب**، ووسّع قسم **متقدم**، ثم أدخل **Client ID** و**Client Secret**.

| التفصيل | القيمة |
|---|---|
| طريقة تسجيل الدخول | OAuth 2.1 (Authorization Code + PKCE) |
| الأذونات المطلوبة | `user:read`، `chat:write` |
| Client Secret | يُحفظ في مدير بيانات الاعتماد في Windows؛ ولا يُكتب أبدًا في ملف الإعدادات أو السجلات |
| رمز الوصول | في الذاكرة فقط؛ ورمز التحديث يُحفظ في مدير بيانات الاعتماد |

يمكنك حذف هذه البيانات في أي وقت من **الإعدادات ← الحساب**؛ فيعود التطبيق إلى العمل دون حساب.

## الخصوصية والأمان

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/privacy-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/privacy-light.png">
  <img alt="الخصوصية والأمان: لا يتصل RustKicket إلا بخوادم Kick، دون تحليلات أو إعلانات أو تقارير أعطال أو أدوات تتبّع، وتتحقق اختبارات الخصوصية من ذلك في كل تشغيل." src="docs/images/privacy-dark.png" width="100%">
</picture>

- **بلا قياس عن بُعد.** لا تحليلات ولا تقارير أعطال ولا إعلانات ولا شفرة تتبّع. كل تشغيل لـ `cargo test` يفحص
  الاعتماديات وجميع عناوين الشبكة في الشفرة المصدرية ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Kick فقط.** لا يتصل التطبيق إلا بخوادم Kick (بما فيها خوادم الفيديو والصور). الاستثناء الوحيد هو التحديثات: عند كل تشغيل يسأل التطبيق GitHub عن أحدث إصدار، وإن وُجد إصدار جديد ينزّله ويثبّته. ولا يُرسل أي شيء عنك.
- **بلا كلمات مرور.** يتم تسجيل الدخول في صفحة Kick نفسها، في عملية منفصلة.
- **الأسرار محمية.** تُحفظ مفاتيح الجلسة وClient Secret في مدير بيانات الاعتماد في Windows فقط؛ ولا تُكتب أبدًا في
  ملف الإعدادات أو السجلات أو رسائل الخطأ.
- **احترام حمايات الوصول.** لا توجد أي محاولة لتجاوز حمايات Kick ضد الروبوتات أو قيود الوصول (Cloudflare، Kasada).
  تُنفَّذ الإجراءات المحمية في صفحة Kick نفسها.
- **لا مفاتيح مضمّنة.** لا تحتوي الشفرة المصدرية على أي مفاتيح API. وتبقى بيانات تطبيق المطوّر الخاص بك على حاسوبك.

إذا وجدت مشكلة أمنية، فيُرجى إبلاغ مالك المستودع بها بشكل خاص بدلًا من فتح بلاغ (issue) علني.

### أين تخزن البيانات؟

| الموقع | المحتوى |
|---|---|
| `%APPDATA%\RustKicket` | الإعدادات وقاعدة البيانات المحلية (المفضلة، النسخة المحلية من قائمة المتابعة) |
| `%APPDATA%\RustKicket\gunlukler` | السجلات (آخر 7 أيام) و`cokme.log` (سجل الأعطال) |
| `%LOCALAPPDATA%\RustKicket` | ذاكرة التخزين المؤقت للصور (حتى 40 ميغابايت) |
| مدير بيانات الاعتماد في Windows | إدخالات باسم `RustKicket/…`: مفتاح الجلسة، Client Secret (فقط عند استخدامه) |

> [!TIP]
> يمكنك إرفاق ملف سجل عند الإبلاغ عن خطأ. ألقِ نظرة عليه قبل مشاركته: فهو يحتوي على أسماء القنوات التي شاهدتها.

### الإعداد المتقدم

قد تتغير بعض العناوين الداخلية لموقع Kick دون إشعار. وفي هذه الحالة يمكن تحديثها دون إعادة بناء التطبيق باستخدام
الملف `%APPDATA%\RustKicket\uclar.json`. الملف اختياري؛ تُكتب فيه الحقول المتغيرة فقط، وتُتجاهل العناوين الواقعة خارج
Kick:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## البناء من الشفرة المصدرية

**المتطلبات:** Rust (MSVC) وVisual Studio Build Tools (C++) وملفات تطوير GStreamer.
يثبّت هذا البرنامج النصي كل ما ينقص:

```powershell
.\tools\setup-dev.ps1
```

| الأمر | ماذا يفعل |
|---|---|
| `cargo run` | يشغّل نسخة التطوير |
| `cargo test` | اختبارات الوحدات وفحص الخصوصية |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | نسخة دون فيديو (لا تحتاج إلى GStreamer) |
| `.\tools\build.ps1 -Test -Paket` | اختبار + بناء + حزمة توزيع (`dist\*.zip`) |

وثائق المطوّرين وتعليقات الشفرة المصدرية مكتوبة باللغة التركية.
المزيد: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · بنية الشفرة: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ·
المساهمة: [CONTRIBUTING.md](CONTRIBUTING.md) · التغييرات: [CHANGELOG.md](CHANGELOG.md)

### بنية المشروع

- `app/`: التطبيق الرئيسي (`src`: الشفرة، `tests`: الاختبارات، `assets`: الخطوط والأيقونة)
- `login-helper/`: مساعد نافذة تسجيل الدخول (برنامج منفصل؛ لا يعمل إلا أثناء تسجيل الدخول)
- `tools/`: برامج نصية للبناء والتحزيم والقياس
- `docs/`: الوثائق ونتائج الاختبارات

## الترخيص

الشفرة المصدرية مرخّصة بموجب [MIT](LICENSE). وتخضع المكوّنات المضمّنة (GStreamer وFFmpeg والخطوط وغيرها) لتراخيصها
الخاصة: [docs/THIRD-PARTY-LICENSES.md](docs/THIRD-PARTY-LICENSES.md).

</div>
