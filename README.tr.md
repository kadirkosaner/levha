# Levha

[English](README.md) · **Türkçe**

[![CI](https://github.com/kadirkosaner/levha/actions/workflows/ci.yml/badge.svg)](https://github.com/kadirkosaner/levha/actions/workflows/ci.yml)

Windows için, Trello tarzında bir proje tahtası. Tek, küçük bir program olarak çalışır: `Levha.exe` dosyasına çift tıkla, açılır. Tarayıcı, hesap, internet gerekmez. Kartların kendi bilgisayarında kalır.

Arayüz 36 dilde kullanılabilir: English, Türkçe, Azərbaycanca, Bahasa Indonesia, Català, Čeština, Dansk, Deutsch, Eesti, Español, Français, Hrvatski, Italiano, Latviešu, Lietuvių, Magyar, Nederlands, Norsk (bokmål), Polski, Português (Brasil), Română, Slovenčina, Slovenščina, Srpski, Suomi, Svenska, Tiếng Việt, Ελληνικά, Български, Қазақша, Русский, Українська, 日本語, 简体中文, 繁體中文 ve 한국어.

![Açık temada Levha tahtası](docs/tr/board-light.png)

## Özellikler

**Tahtalar ve listeler**

- Soldan bir proje seç ya da yeni bir tane oluştur. Her proje üç listeyle başlar: Yapılacak, Sürüyor, Bitti.
- Sağdaki **Liste ekle** kutusundan ya da herhangi bir listenin `···` menüsünden o listenin sağına liste ekle. Adını değiştirmek için listenin başlığına tıkla; listeyi aynı menüden taşı.
- Listeyi taşımak için başlığından sürükle; kartlarını `···` menüsünden tarihe, ada, etikete, önceliğe ya da yeniliğe göre sırala.
- Kartları listeler arasında ya da liste içinde sürükle. Sürüklerken kartın bırakılacağı yerde kesik çizgili bir boşluk açılır.
- **Akıllı başlık**: `Fatura öde yarın 15:00 #acil` yaz; kart tarihini, saatini ve etiketini kendiliğinden alır. Ne anlaşıldığı kutunun altında görünür; sözcükler başlıkta kalsın istersen üzerine tıkla. Tarihler Türkçe, İngilizce ve arayüz dilinde okunur.
- Kart eklerken birkaç satır yazar ya da yapıştırırsan her satır ayrı bir kart olur (Shift+Enter yeni satır açar).
- Listenin `···` menüsünden:
  - **Listeyi katla**, listeyi başlığı yan duran dar bir şeride dönüştürür. Yeniden açmak için tıkla; katlıyken de üzerine kart bırakabilirsin.
  - **Kart sınırı**, listede belirlediğinden fazla kart olunca kart sayacını kırmızıya çevirir. Kart eklemek engellenmez.
  - **Bütün kartları arşivle**, listeyi boşaltır; örneğin Bitti listesini.

**Kartlar**

Bir kartı açmak için üzerine tıkla:

- Başlığın altındaki düğmeler etiket, tarih, kontrol listesi, dosya, öncelik, bağlantı, süre ya da kapak ekler. Köşedeki `···` kartı şablon olarak kaydeder, yazdırır, arşivler ya da siler.
- **Öncelik**: düşük, orta ya da yüksek; kartta küçük bir bayrak olarak görünür.
- **Bağlı kartlar**: bir kartın başka bir kartı beklediğini belirt ya da küçük kartları büyük bir kartın parçası yap. Bekleyen kartta, öteki bitene kadar kilit görünür; büyük kart biten parçalarını sayar. Bağlantılar projeler arasında da çalışır.
- **Süre**: kart üzerinde çalışırken sayacı başlat ya da süreyi elle yaz, tahmininle karşılaştır. Çalışan sayaç durum çubuğunda görünür. **Odak**, sayacı belirlediğin dakika kadar çalıştırır, ardından yine senin belirlediğin kadar mola verir.
- **Etiketler**: her proje altı etiketle başlar (Kolay, Bekliyor, Önemli, Acil, Fikir, Bilgi). Kartta küçük renkli bir nokta ve ad olarak görünür. Adlarını ve renklerini değiştir ya da kendi etiketlerini ekle.
- Takvimden seçilen **Son tarih**; istersen **saat** ve **başlangıç** tarihi de eklenir. Tarih yaklaşınca sarıya, gecikince kırmızıya döner; yeşil onay işareti tamamlandığını gösterir.
- Son tarih günü ya da 1, 2 veya 7 gün öncesi için, seçtiğin saatte **Hatırlatıcı**; her gün, her hafta veya her ay, birkaç günde, haftada ya da ayda bir veya yalnızca hafta içi için **Tekrar**. Tekrarlanan bir kart tamamlanınca altında yenisi açılır.
- **Kapak**: yumuşak renkli bir şerit ya da karttaki görsellerden biri.
- **Kontrol listesi**: ilerleme kartın üzerinde görünür, örneğin `☑ 2/4`. Bu sayıya tıklayınca liste tahtada açılır, maddeleri orada işaretleyebilirsin. Maddelere tarih verilebilir, sürükleyerek sıraları değiştirilebilir ve ayrı bir karta dönüştürülebilirler.
- Markdown ile **Açıklama**: başlıklar, **kalın**, *eğik*, listeler, işaretlenebilen görev kutuları (`- [ ]`), alıntılar, `kod` ve bağlantılar. `[[Kart adı]]`, projedeki başka bir karta bağlantı verir. Açıklamayı düzenlemek için üzerine tıkla.
- **Ekler**: dosyaları **Dosya ekle** düğmesiyle ekle ya da kart penceresine sürükleyip bırak; ekran görüntüsünü Ctrl+V ile yapıştır. Görsellerin küçük önizlemesi görünür. Dosyalar Levha'nın veri klasörüne kopyalanır; asıl dosya taşınsa bile kartta kalır.
- **Yorumlar** ve **Geçmişi göster** altında kartın ne zaman oluşturulduğu, taşındığı, arşivlendiği, geri yüklendiği ya da tamamlandı olarak işaretlendiği.

Değişiklikler sen yaptıkça kaydedilir. Kartı Esc tuşuyla, × düğmesiyle ya da dışına tıklayarak kapat. Bir kartı açmadan etiketlemek, tarih vermek, taşımak, kopyalamak veya arşivlemek için tahtada ya da başka bir görünümde üzerine sağ tıkla.

![Kart penceresi](docs/tr/card.png)

**Aradığını bulmak**

- **Arama** (Ctrl+F) kart başlıklarına, açıklamalara, kontrol listesi maddelerine, yorumlara ve ek adlarına bakar. I, ı, İ ve i birbiriyle eşleşir; böylece kartlar hangi dilde olursa olsun arama aynı şekilde çalışır.
- **Arama terimleri** sonuçları daraltır: `label:urgent`, `list:doing`, `date:overdue` (ya da `today`, `tomorrow`, `week`, `done`), `no:date`, `no:label`; bir terimi hariç tutmak için önüne `-` koy. Terimleri Türkçe de yazabilirsin (`etiket:acil`, `tarih:gecikti`). Bunlar komut paletinde de çalışır. Sık kullandığın bir aramayı arama kutusunun yanındaki yer imi düğmesiyle sakla; kenar çubuğunda **Kayıtlı aramalar** altında görünür.
- Etikete ya da tarih durumuna göre **Filtre** uygula; etiketi ya da tarihi olmayan kartlar da seçilebilir. Listelerde yalnızca eşleşen kartlar görünür, durum çubuğu da kaç tane olduğunu söyler.
- Kenar çubuğundaki **Bugün**, bütün projelerden geciken ve son tarihi önümüzdeki yedi gün içinde olan kartları toplar. Bir kartı tamamlandı olarak işaretlemek için daireyi işaretle. En üstteki **Günüm** senin kendi planındır: yıldızla kart ekle, istediğin sıraya sürükle.
- **Zaman çizelgesi** kartları günler, haftalar ya da aylar üzerinde çubuk olarak gösterir; bağlı kartların arasında oklar vardır. Taşımak için çubuğu, uzatmak için ucunu sürükle. Tarihi olmayan bir karta tarih vermek için satırındaki bir güne tıkla.
- **Tablo**, her kartı listesi, etiketleri, son tarihi, önceliği, özel alanları, kontrol listesi ilerlemesi ve oluşturulma tarihiyle listeler. Bir hücreyi yerinde değiştirmek için üzerine, sıralamak için sütun başlığına tıkla; gerekmeyen sütunları **Sütunlar** ile gizle. Yana kaydırınca kart adları görünür kalır.
- **Özet**, sayı kutucuklarını (son yedi günde biten, geciken, açık ve önümüzdeki yedi günde teslim edilecek kartlar; bu kartları görmek için gecikenlere ya da teslim edileceklere tıkla), haftada biten kartların çubuk grafiğini, listelerdeki kart sayılarını ve en çok geciken kartları gösterir. Sayacı kullanırsan süreni haftaya, projeye ve karta göre de toplar.
- Tahta'nın yanındaki **Takvim** sekmesi ayı gösterir; her kart son tarihinin üzerinde ya da başlangıç tarihinden son tarihine kadar her günde durur. Tarihini değiştirmek için kartı başka bir güne sürükle; tarihsiz kartlar, sen onları bir güne bırakana kadar sağda bekler. O güne kart eklemek için güne tıkla. **Hafta** günleri saatleriyle gösterir: kartı istediğin saate sürükle.

**Kısa listeler**

Alışveriş gibi, tahta gerektirmeyen şeyler için: kenar çubuğunda **Kısa listeler** yanındaki **+** düğmesine bas, listeye ad ver ve yaz. Maddeleri işaretle, işaretlenenleri temizle ya da listeyi haftaya yeniden kullanmak için tümünün işaretini kaldır. Birden çok satır yapıştırırsan her satır ayrı madde olur. **Küçük pencere**, listeyi ya da Günüm'ü diğerlerinin üstünde duran küçük bir pencerede tutar.

![Bir kısa liste](docs/tr/quick-list.png)

**Kurallar**

**Proje ayarları → Kurallar** ile proje küçük işleri kendiliğinden yapar: kart bir listeye girince, bir etiket alınca, tamamlanınca ya da bir listede birkaç gün kalınca onu tamamlandı işaretler, taşır, etiket ekler ya da kaldırır, son tarih verir veya arşivler. Dört hazır kural tek tıkla eklenir. Kural bundan sonraki değişikliklerde çalışır; yaptığını Ctrl+Z geri alır.

**Yazdırma**

Projenin ya da kartın `···` menüsündeki **Yazdır veya PDF olarak kaydet**, tarayıcında sade bir sayfayı yazdırma penceresiyle açar. Orada bir yazıcı ya da "PDF olarak kaydet" seç.

**Güvenlik**

- Ctrl+Z ile **geri al**, Ctrl+Y ile **ileri al**; en fazla 50 adım.
- Bir kartı silmek yerine **arşivle** (üzerine sağ tıkla ya da seçili karttayken Delete tuşuna bas). Projenin `···` menüsündeki **Arşiv** bölümünden geri yükle. Silerken onay sorulmaz; çıkan bildirimde **Geri al** düğmesi vardır.
- Kayıt dosyasının ve eklerin **günlük yedeği** 10 gün saklanır (JSON dosyası ve yanında bir `-files` klasörü). **Ayarlar → Yedek ve eşitleme** altından elle yedek al ya da herhangi bir kopyayı geri yükle; geri yükleme de Ctrl+Z ile geri alınabilir.
- **Ayarlar → İçe ve dışa aktarma**, tahtayı ve ayarları seçtiğin yere JSON dosyası olarak kaydeder. **Dosyadan geri yükle** bu dosyayı (ya da bir yedeği) yeniden açar; Ctrl+Z bunu geri alır. Yedeğin `-files` klasörü varsa ekler de geri gelir; düz dışa aktarılan JSON dosyasında ekler yoktur.
- Kayıt dosyası okunamazsa Levha üzerine yazmaz. Dosyayı `levha-corrupt-<time>.json` adıyla kenara ayırır ve örnek bir tahtayla açılır.

**Uygulamada gezinme**

- **Kenar çubuğunda** arama, Bugün, projelerin ve ayarlar bulunur. Projeleri sıralamak için sürükle; menüsünü açmak için birine sağ tıkla ya da `···` düğmesini kullan. Ctrl+B kenar çubuğunu dar bir simge şeridine katlar.
- **Her yerde ara** (Ctrl+P ya da Ctrl+K), her komutu, projeyi ve kartı tek kutudan bulur.
- Alttaki **durum çubuğu** projede kaç kart olduğunu, bütün projelerde kaçının geciktiğini (görmek için tıkla) ve tahtanın en son ne zaman kaydedildiğini gösterir.

![Takvim](docs/tr/calendar.png)

![Zaman çizelgesi](docs/tr/timeline.png)

![Tablo](docs/tr/table.png)

**Hızlı ekle**

Önce uygulamayı arayıp bulmadan kart eklemek için, Levha bildirim alanında beklerken bile Windows'un herhangi bir yerinde **Ctrl+Alt+Space** tuşlarına bas: kartı yaz, projeyi ve listeyi seç, Enter'a bas. Aynı komut bildirim alanı menüsünde ve komut paletinde de (Ctrl+P) bulunur. Kısayolu başka bir program kullanıyorsa bildirim alanı menüsü ve palet yine çalışır.

**Proje ayarları**

Bir projenin kenar çubuğundaki ya da tahtanın üstündeki ⋯ menüsü **Proje ayarları** penceresini açar: projenin adı, rengi ve arka planı, etiketleri, özel alanları, kuralları ve arşivi, her biri kendi bölümünde.

**Özel alanlar**

**Proje ayarları → Alanlar**, projeye kendi alanlarını ekler: metin, sayı ya da "Düşük, Orta, Yüksek" gibi bir listeden seçim. Projedeki her kart bunları doldurabilir; tablo görünümü alanları sıralanabilir sütunlar olarak gösterir, arama da değerlerini bulur.

**Tablo olarak dışa aktarma**

Ayarlar → İçe ve dışa aktarma → **Tablo (CSV)**, açık projenin kartlarını, özel alanlar dahil, Excel ya da Google E-Tablolar için kaydeder. **Takvim dosyası (.ics)**, bu projenin ya da tüm projelerin son tarihlerini Google Takvim, Outlook ya da Apple Takvim için kaydeder.

**Bilgisayarlar arasında eşitleme**

**Ayarlar → Yedek ve eşitleme → Eşitleme klasörü** altında OneDrive, Dropbox ya da Google Drive'ın eşitlediği bir klasör seç, sonra diğer bilgisayarlarında da aynı klasörü seç. Tahta ve ekleri oraya taşınır. Levha dosyaya birkaç saniyede bir bakar; başka bir bilgisayar dosyayı değiştirdiyse iki taraftaki değişiklikler birleştirilir, ikisi de aynı şeyi değiştirdiyse başında olduğun bilgisayarınki geçerli olur. İki bilgisayar aynı anda yazdığında eşitleme uygulamasının bıraktığı kopyalar ("conflicted copy") birleştirilip `backups/` klasörüne taşınır. Açılışta klasör bulunamazsa, örneğin sürücü bağlı değilse, Levha bu bilgisayardaki kopyayı açar ve bunu bildirir. **Eşitlemeyi durdur**, tahtayı bu bilgisayara geri getirir. Bütün bilgisayarlarda aynı Levha sürümünü kullan: eski sürüm, tanımadığı bilgileri kaydederken siler.

**Hatırlatıcılar**

Hatırlatıcının zamanı gelince pencerenin köşesinde **Kartı aç**, **1 saat ertele** ve **Tamamlandı** seçenekleriyle görünür. Windows'ta ayrıca sistem bildirimi olarak da gelir; hatırlatıcılar gelmeye devam etsin diye pencereyi kapatınca Levha bildirim alanında çalışmayı sürdürür, oradaki simgesinden çıkabilirsin. İki ayar da **Ayarlar → Genel** altındadır.

![Komut paleti](docs/tr/palette.png)

**Birçok kartla çalışmak**

Kartları tek tek seçmek için Ctrl tuşunu basılı tutup tıkla, bir aralık seçmek için Shift ile tıkla. Altta çıkan çubuk seçilenlerin hepsini başka bir listeye taşır, onlara etiket ekler, son tarih verir ya da arşivler. Birini sürüklersen diğerleri de onunla gelir. Esc seçimi kaldırır, Ctrl+Z her işlemi tek adımda geri alır.

**Klavye**

Tam liste için `?` tuşuna bas. Ok tuşları kartlar arasında gezer, Enter kartı açar, Ctrl+ok tuşları kartı taşır, N kart ekler, Delete arşivler, Ctrl+B kenar çubuğunu gizler, Ctrl+, ayarları açar.

**Ayarlar**

Arayüz bilerek sade tutuldu: renk yalnızca bir anlam taşıdığında görünür. Ayarlar (kenar çubuğunun altında ya da Ctrl+,) diğer modern uygulamalardaki gibi gruplanmıştır:

- **Genel**: dil, açılışta Bugün görünümünün gösterilip gösterilmeyeceği ve Windows'ta bildirim alanı ile hatırlatıcı bildirimleri.
- **Görünüm**: dört temadan biri (Açık, Kum, Koyu, Grafit), arayüz boyutu, liste genişliği, sıkışık görünüm, kartlarda etiket adları, durum çubuğu.
- **Kısayollar**: bütün klavye kısayolları.
- **Yedek ve eşitleme**: "Şimdi yedekle" düğmesi ve her birinin yanında **Geri yükle** bulunan yedek listesi; eşitleme klasörü ve veri klasörü.
- **İçe ve dışa aktarma**: bir Trello panosu, tahtanın tamamı dosya olarak ya da açık proje tablo olarak.
- **Hakkında**: sürüm ve emeği geçenler, ayrıca yeni sürüm denetimi. Windows'ta **Güncelle ve yeniden başlat** yeni sürümü indirir, SHA-256 değerini denetler ve programı onunla yeniden başlatır.

![Ayarlar](docs/tr/settings.png)

Her projeye ayrıca yumuşak bir **Arka plan** tonu verilebilir: Düz, Taş, Sis ya da Kâğıt.

![Koyu temada Levha](docs/tr/board-dark.png)

## Başlarken

[Releases sayfasından](https://github.com/kadirkosaner/levha/releases/latest) `Levha.exe` dosyasını indir ve çift tıkla. Kurulum gerekmez. İlk açılışta örnek bir tahta gelir. "Anladım" düğmesine tıklayınca ipucu bir daha çıkmaz.

İndirdiğin dosyayı doğrulayabilmen için her sürümde bir de `Levha.exe.sha256` dosyası bulunur. Windows PowerShell'de:

```powershell
Get-FileHash .\Levha.exe -Algorithm SHA256
```

Çıkan özet değerini `Levha.exe.sha256` dosyasının içeriğiyle karşılaştır.

### Windows SmartScreen

Levha henüz kod imzalı değil, bu yüzden Windows ilk açışta uyarı verebilir. **Ek bilgi**'yi, ardından **Yine de çalıştır**'ı seç. Uyarının nedeni dosyanın değiştirilmiş olması değil, yayıncı imzasının bulunmamasıdır; yukarıdaki sağlama toplamı, elindekinin yayımlanan sürüm olduğunu doğrular.

### Dil

Levha ilk açılışta hangi dilin kullanılacağını sorar; bilgisayarının dili seçili gelir (desteklenmiyorsa İngilizce). Örnek tahta seçtiğin dilde oluşturulur. Dili istediğin zaman **Ayarlar → Genel** altından değiştirebilirsin.

Çince, Japonca ve Korece için işletim sistemiyle gelen bir yazı tipi kullanılır (Windows'ta Microsoft YaHei, Microsoft JhengHei, Yu Gothic ve Malgun Gothic), böylece program küçük kalır. Kartlara bu yazılarla girilen metin her arayüz dilinde görünür. Listeler, etiketler ve örnek tahta, oluşturuldukları sırada etkin olan dilde adlandırılır; sonradan dil değiştirmek adlarını değiştirmez.

## Trello'dan geçiş

Trello'da pano menüsünü aç, **Yazdır, dışa aktar ve paylaş**'ı, ardından **JSON olarak dışa aktar**'ı seç ve dosyayı kaydet. Levha'da **Trello'dan içe aktar…** seçeneğini (Ayarlar → İçe ve dışa aktarma ya da Ctrl+P) seç ve o dosyayı göster. Herhangi bir şey değişmeden önce bir önizleme, panonun listelerini ve kaç kart, kontrol listesi maddesi ve yorum içerdiğini gösterir.

Pano yeni bir proje olur. Listeler, kartlar, etiketler ve renkleri, son tarihler ve tamamlanma durumları, kapak renkleri, açıklamalar, kontrol listeleri ve yorumlar birlikte gelir. Birden fazla kontrol listesi olan bir kartta bunlar tek listede toplanır; her listenin adı başlık maddesi olarak yazılır. Trello ekleri Trello'nun sunucularında kalır; kartın açıklamasının sonuna bağlantı olarak eklenir. Arşivlenmiş kartlar projenin arşivine alınabilir. Ctrl+Z içe aktarmanın tamamını geri alır.

## Verilerin nerede durur

Her şey bilgisayarındaki tek bir dosyadadır. Windows'ta:

```
%APPDATA%\Levha\levha.json
```

Bütün ayarlar aynı dosyada saklanır. Ekler `%APPDATA%\Levha\attachments\` klasörüne, her kart için ayrı bir klasöre kopyalanır; artık hiçbir kartın kullanmadığı kopya, Levha bir sonraki açılışında silinir. Her günün ilk açılışında kayıt dosyasının bir kopyası `%APPDATA%\Levha\backups\` klasörüne `levha-YYYY-MM-DD.json` adıyla, ekler de yanındaki `levha-YYYY-MM-DD-files\` klasörüne yazılır; son 10 yedek saklanır. **Ayarlar → Yedek ve eşitleme** altındaki **Klasörü aç** veri klasörünü açar.

Eski sürümlerin dosyaları olduğu gibi açılır. Eski tema adları bugünkü en yakın temaya karşılık gelir, renk geçişli arka planlar düz arka plana dönüşür, yeni alanlar boş başlar. 1.1'den önceki sürümlerin yedekleri (`yedekler\` içindekiler) ilk açılışta `backups\` klasörüne taşınır.

## Kaynaktan derleme

### Windows'ta (en kolayı)

1. https://rustup.rs adresinden Rust'ı kur (`rustup-init.exe`). Kurulum programı Visual Studio C++ Build Tools isterse onları da kur.
2. Proje klasöründe yeni bir PowerShell aç ve şunu çalıştır:

```powershell
cargo build --release
```

Program `target\release\Levha.exe` dosyasıdır. Tek başına çalışır; yanında başka bir şey gerekmez.

Değişiklikleri hızlıca denemek için:

```powershell
cargo run
```

Testleri çalıştırmak için:

```powershell
cargo test
```

### Windows programını Linux'ta derleme

MinGW gerekir (`x86_64-w64-mingw32-gcc`; Ubuntu'da `sudo apt install gcc-mingw-w64-x86-64`).

```bash
rustup target add x86_64-pc-windows-gnu
```

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Program `target/x86_64-pc-windows-gnu/release/Levha.exe` dosyasıdır.

### Linux'ta çalıştırma

```bash
cargo run
```

Ubuntu'da pencere açılmazsa:

```bash
sudo apt install libxkbcommon-x11-0 libgl1-mesa-dri
```

## Denetimler ve sürümler

Her push ve pull request, Linux'ta `cargo fmt --check`, `cargo clippy -D warnings` ve testleri çalıştırır, ardından Windows'ta `Levha.exe` dosyasını derler ([CI](.github/workflows/ci.yml)). Bir değişiklik göndermeden önce aynı denetimleri kendi bilgisayarında çalıştır:

```bash
cargo fmt --all
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

Sürüm yayımlamak için:

1. `Cargo.toml` içindeki `version` değerini yükselt ve [`CHANGELOG.md`](CHANGELOG.md) ve [`CHANGELOG.tr.md`](CHANGELOG.tr.md) dosyalarına tarihiyle birlikte bu sürüm için bir bölüm ekle.
2. GitHub'da **Releases → Draft a new release** sayfasını aç, `main` üzerinde `1.3.0` gibi bir etiket (tag) oluştur ve yayımla. Etiketi komut satırından göndermek de olur (`git tag 1.3.0`, ardından `git push origin 1.3.0`).

[Release iş akışı](.github/workflows/release.yml) `Levha.exe` dosyasını Windows'ta derler ve sürüme ekler; sürüm notu olarak iki değişiklik günlüğündeki o sürümün bölümlerini kullanır; önce İngilizcesi gelir. Programı bulunmayan bir sürüme eklemek için iş akışını **Actions** sekmesinden çalıştır ve etiketi ver.

## Dil ekleme

Arayüz metinleri `src/i18n/` klasöründe, her dil için ayrı bir dosyada durur. Her dosya aynı `Strings` yapısını doldurur; bu yüzden eksik bir çeviri boş bir düğmeye değil, derleme hatasına yol açar.

1. `src/i18n/en.rs` dosyasını `src/i18n/nl.rs` gibi yeni bir dosyaya kopyala, sabitin adını değiştir ve bütün metinleri çevir. Her `{}` yer tutucusunu ve `shortcuts` içinde soldaki tuş adlarını olduğu gibi bırak; testler ikisini de denetler.
2. `src/i18n/mod.rs` dosyasına modülü, bir `Lang` varyantını (`Lang::ALL` sonuna), `native_name` içine dilin adını, `strings` içine sabitini ve `from_locale` içine yerel ayar kodunu ekle.
3. Tarihler farklı bir sırayla yazılıyorsa `format_day_in`, `format_month_in` ve `format_long_in` içine bir durum ekle. `months_in_date`, ay adlarını çekimleyen diller için ayın tam tarih içinde göründüğü biçimi tutar.
4. Inter'in kapsamadığı bir yazı için `src/fonts.rs` dosyasında onu kapsayan bir sistem yazı tipi göster.

Arapça ve İbranice gibi sağdan sola yazılar ile Hintçe gibi karmaşık şekillendirme gerektiren yazılar henüz desteklenmiyor: arayüz kütüphanesi egui bunları doğru dizemiyor.

## Proje yapısı

| Dosya | İçeriği |
|---|---|
| `src/app.rs` | Uygulamanın durumu, başlangıç, kaydetme, geri alma ve kare döngüsü |
| `src/app/board_view.rs` | Tahta: üst bölüm ve sekmeler, listeler, kartlar, sürükleme |
| `src/app/chrome.rs` | Kenar çubuğu, bildirimler ve durum çubuğu |
| `src/app/keys.rs` | Klavye kısayolları ve vurgulanan kartı taşıma |
| `src/app/today_view.rs` | Bugün görünümü |
| `src/app/dialog_host.rs` | O an açık olan pencereyi gösterme |
| `src/app/card_menu.rs` | Kartın sağ tık menüsü ve yaptıkları |
| `src/card_fields.rs` | Kart penceresindeki özel alanlar |
| `src/app/project_settings.rs` | Proje ayarları penceresi |
| `src/app/quick_add.rs` | Hızlı ekleme penceresi (Ctrl+Alt+Space, bildirim alanı, palet) |
| `src/app/sync_host.rs` | Kayıt dosyasını izleme, başka bilgisayarın değişikliklerini birleştirme, eşitleme klasörünü seçme |
| `src/sync.rs` | İki tahtanın üç yönlü birleştirilmesi ve eşitleme uygulamalarının çakışan kopyalarını bulma |
| `src/card_modal.rs` | Kart penceresi |
| `src/calendar_view.rs` | Takvim görünümü |
| `src/table_view.rs` | Tablo görünümü |
| `src/summary_view.rs` | Özet görünümü |
| `src/selection.rs` | Birden fazla kart seçme ve bunlar üzerinde işlem yapan çubuk |
| `src/welcome.rs` | İlk açılıştaki dil penceresi |
| `src/reminders.rs` | Hatırlatıcı şeridi ve bildirim alanına kapanma |
| `src/desktop.rs` | Windows bildirim alanı simgesi ve sistem bildirimleri |
| `src/card_sections.rs` | Kart penceresindeki açıklama, ekler ve yorumlar |
| `src/trello.rs` | Trello pano dışa aktarımını okuma |
| `src/import_dialog.rs` | İçe aktarma önizleme penceresi |
| `src/export.rs` | Tahtayı JSON olarak dışa aktarma ve dosyadan geri yükleme |
| `src/dialogs.rs` | Metin, onay ve boş tahta pencereleri |
| `src/window.rs` | Ayarlar ile Proje ayarlarının ortak çerçevesi |
| `src/markdown.rs` | Açıklamalar ve yorumlar için Markdown |
| `src/system.rs` | Dosya, klasör ve web bağlantısı açma |
| `src/settings.rs` | Ayarlar penceresi |
| `src/command_palette.rs` | Komut paleti |
| `src/icons.rs` | Simge adları |
| `src/model.rs` | Projeler, listeler, kartlar ve bunlar üzerindeki işlemler |
| `src/store.rs` | Yükleme, kaydetme ve günlük yedekler |
| `src/history.rs` | Geri alma ve ileri alma |
| `src/filter.rs` | Arama ve filtre |
| `src/theme.rs` | Dört tema ve etiket renkleri |
| `src/i18n/` | Arayüz metinleri, her dil için bir dosya |
| `src/fonts.rs` | Yazı tipleri; Çince, Japonca ve Korece için sistem yazı tipleri dahil |
| `src/widgets.rs` | Küçük çizim yardımcıları |
| `build.rs` | Simgeyi ve sürüm bilgilerini `Levha.exe` içine gömer |
| `assets/` | Yazı tipleri, simge yazı tipi ve uygulama simgesi |

Levha, Rust ile [egui](https://github.com/emilk/egui) kullanılarak yazıldı.

## Kod imzalama politikası

Sürümler henüz imzalı değil ve şu an bir sertifika yok. İndirdiğin dosyanın gerçek olduğundan emin olmak için onu yalnızca [Sürümler sayfasından](https://github.com/kadirkosaner/levha/releases/latest) al ve yukarıda anlatıldığı gibi sağlama toplamını karşılaştır. Her sürüm bu depodan [Release iş akışı](.github/workflows/release.yml) ile derlenir ve yalnızca [kadirkosaner](https://github.com/kadirkosaner) tarafından yayımlanır.

### Gizlilik

Levha'da hesap, analiz ya da telemetri yoktur. Tahtalar bilgisayarındaki dosyalarda ya da seçtiğin eşitleme klasöründe kalır. Kullanıcı veya programı kuran ya da işleten kişi özellikle istemedikçe bu program ağa bağlı başka sistemlere hiçbir bilgi aktarmaz. **Ayarlar → Hakkında** bölümünü açmak GitHub'a son sürümün numarasını sorar, **Güncelle ve yeniden başlat** ise o sürümü oradan indirir; denetim Ayarlar'dan kapatılabilir. Hiçbir tahta verisi gönderilmez.

## Lisans

Levha [MIT Lisansı](LICENSE) ile yayımlanır.

## Emeği geçenler

Yazı tipi, SIL Open Font License ile dağıtılan [Inter](https://rsms.me/inter/) (`assets/Inter-LICENSE.txt`). Simgeler, ISC lisanslı [Lucide](https://lucide.dev) setinden (`assets/Lucide-LICENSE.txt`); `assets/Lucide.ttf` yalnızca Levha'nın kullandığı simgeleri içerir.
