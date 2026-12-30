# Değişiklikler

[English](CHANGELOG.md) · **Türkçe**

Levha'daki önemli değişiklikler. Türkçe notlar 2.2.0 ile başlar; önceki sürümler [İngilizce listede](CHANGELOG.md).

## [3.1.0] - 2026-12-30

### Eklendi
- **Ekran görüntüsü yapıştırma**: açık ya da seçili karta Ctrl+V ile yapıştırın; resim olarak eklenir.
- **Hafta görünümü**: takvimde saatli kartlar kendi saatinde, tahmini süresi kadar uzun durur. Kartı başka bir saate sürükleyin ya da boş bir saate tıklayıp oraya kart ekleyin.
- **Küçük pencere**: Günüm ya da bir kısa liste, diğer pencerelerin üstünde duran küçük bir pencerede açılır; Levha tepsideyken de kalır. Bugün sayfasından ya da listeden açın.
- **Odak süresi**: kaç dakika çalışıp kaç dakika dinleneceğinizi belirleyin ve bir kartta başlatın. Süre karta yazılır; ne zaman bırakacağınızı ve molanın bittiğini bir bildirim söyler.
- **Takvim dosyası (.ics)**: son tarihleri Google Takvim, Outlook ya da Apple Takvim için kaydedin; Ayarlar → İçe ve dışa aktarma altında.

### Düzeltildi
- Levha ile diğer programlar arasında kopyalayıp yapıştırma. Şimdiye kadar metin yalnızca Levha'nın içinde kopyalanıp yapıştırılabiliyordu.

## [3.0.0] - 2026-12-30

Şimdiye kadarki en büyük güncelleme. **Bilgisayarlar arasında eşitleme yapıyorsanız hepsini birlikte güncelleyin:** eski sürüm, yeni bilgileri (bağlantılar, süreler, kurallar, kısa listeler) kaydederken siler.

### Eklendi
- **Zaman çizelgesi**: kartları günler, haftalar ya da aylar üzerinde çubuk olarak gösteren yeni sekme. Taşımak için çubuğu, süreyi değiştirmek için ucunu sürükleyin.
- **Bağlı kartlar**: bir kart başka bir kartı bekleyebilir ya da daha büyük bir kartın parçası olabilir; farklı projelerde de olsa. Bekleyen kartta kilit görünür, büyük kart biten parçalarını sayar, zaman çizelgesi okları çizer.
- **Kurallar**: proje kartları kendiliğinden taşır, etiketler, tarihler, tamamlar ya da arşivler. Proje ayarlarında, hazır kurallarla birlikte.
- **Süre takibi**: her kartta sayaç ve tahmini süre; Özet'te haftaya, projeye ve karta göre toplamlar.
- Bugün'de **Günüm**: kartları yıldızla seçin, sürükleyerek sıralayın.
- **Kısa listeler**: alışveriş gibi, işaretleyip geçeceğiniz listeler; kenar çubuğunda.
- **Tahtada kontrol listesi**: karttaki sayıya tıklayınca liste açılır, maddeler orada işaretlenir. Maddelere tarih verilebilir, sıraları değiştirilebilir, karta dönüştürülebilirler.
- **Akıllı başlık**: `Fatura öde yarın 15:00 #acil` yazınca tarih, saat ve etiket kendiliğinden eklenir; tahtada ve hızlı eklemede.
- Kartlarda **öncelik**: düşük, orta, yüksek.
- Bir projeyi ya da tek kartı **yazdırma veya PDF olarak kaydetme**.
- Listeleri başlığından sürükleme ve listedeki kartları sıralama.
- Kartı menüsünden başka bir projeye taşıma.
- Birkaç günde, haftada ya da ayda bir veya yalnızca hafta içi tekrar.

### Değişti
- **Tablo**: etiket, tarih, öncelik, alan ve başlık doğrudan hücrede değiştirilir; sütunlar gizlenebilir; yana kaydırınca kart adları görünür kalır.
- Hesap tablosu çıktısında öncelik, tahmini süre ve çalışılan süre de var.

## [2.2.4] - 2026-12-30

Bu sürüm, kodun baştan sona incelenmesiyle hazırlandı. Güncellemeniz önerilir, özellikle de Levha'yı eşitlenen bir klasörde tutuyorsanız.

### Düzeltildi
- **Çökmeler:** yeni açılan bir projeyi geri almak ve çok büyük bir resmi göstermek uygulamayı kapatıyordu. Resim kapaksa Levha her açılışta kapanıyordu.
- **Yazı kutularında geri alma:** kart başlığında veya kontrol listesinde Ctrl+Z, başka bir kartın ya da maddenin yazısını getirebiliyordu.
- **Eşitleme:**
  - Bir bilgisayarda değiştirilen kart, liste veya proje diğerinde silinmişse değişiklikler artık kaybolmuyor.
  - Ayrı ayrı başlatılmış iki pano birleştirilince ikisi de korunuyor. Önceden numarası rastlantıyla aynı olan kartlar birbirinin yerine geçebiliyordu.
  - Diğer bilgisayarın değişiklikleri kaydetmeden hemen önce de alınıyor, o an okunamayan bir dosyanın üzerine yazılmıyor ve çakışma kopyaları yedeklerde saklanıyor.
  - İki bilgisayarda eklenen etiketler artık karışmıyor.
- **Yedekler:** yedekten dönmek, sonradan eklenen dosyaları artık silmiyor.
- **Trello'dan alma:** uzun yorumlar, uzun kontrol listesi maddeleri ve sınırı aşan etiketler kesilmek yerine korunuyor. Parantez içeren bağlantılar çalışıyor.
- **Hatırlatıcılar ve tarihler:** kapatılmış bir hatırlatıcı değiştirilince yeniden çalışıyor. Ayın 31'indeki aylık kart, kısa bir aydan sonra yine 31'ine dönüyor. Günler kendi saat diliminize göre hesaplanıyor.
- **Kart taşıma:** Ctrl+ok tuşları arama yaparken de çalışıyor; kenar çubuğuna bırakılan kart artık görünmeyen bir listeye gitmiyor.
- **Bugün:** buradaki işlemler, panoda önceden seçilmiş kartları artık değiştirmiyor.
- **Kart penceresi:** başka bir karta giden bağlantıya tıklamak, göndermediğiniz yorumu koruyor. Yazı kutuları, kaydederken sonunu kesmek yerine sınırda duruyor; yeni bir kartın uzun başlığı açıklamada tam olarak saklanıyor.
- **Sayılar:** "1.500,50" artık 1500,50 olarak okunuyor.
- **Küçük düzeltmeler:** ad değiştirme penceresinin içine tıklamak yazının tümünü yeniden seçmiyor; hızlı ekleme, listesi kapatılınca açık kalıyor; tamamlananlar listesinin adı değişse de özet doğru sayıyor; arama penceresinden açılan kayıtlı aramalar panoya geçiyor; Excel kontrol listesi ilerlemesini tarih sanmıyor; daha fazla şablon veya arama kaydedilemediğinde Levha bunu söylüyor; bağlantı yanıt vermeyince güncelleme denetimi vazgeçiyor.

## [2.2.3] - 2026-12-29

### Eklendi
- 24 yeni arayüz dili; Levha artık 36 dilde: Azerbaycanca, Bulgarca, Çekçe, Danca, Endonezce, Estonca, Felemenkçe, Fince, Geleneksel Çince, Hırvatça, İsveççe, Katalanca, Kazakça, Letonca, Litvanca, Macarca, Norveççe, Rumence, Sırpça, Slovakça, Slovence, Ukraynaca, Vietnamca ve Yunanca. Dilinde yanlış duran bir ifade görürsen issue açabilirsin.

### Düzeltildi
- Windows'ta arayüz Korece değilken Korece yazılar kutucuk olarak görünüyordu; ilk açılıştaki dil listesinde de öyleydi.
- Ekran kartı sürücüsü eksik ya da çok eski olan bilgisayarda Levha hiçbir şey söylemeden kapanıyordu. Artık sorunu ve genelde işe yarayan çözümü söylüyor.

## [2.2.2] - 2026-12-29

### Düzeltildi
- Boş Bugün görünümü artık yalnızca bugünü ve yarını değil, önümüzdeki yedi günü gösterdiğini söylüyor.

### Eklendi
- README, değişiklik listesi ve sürüm notları İngilizcenin yanında Türkçe de var.

## [2.2.1] - 2026-12-29

### Düzeltildi
- Ctrl+Z'den sonra, geri alınan değişikliğin bildirimi ekranda kalıyordu ve üzerindeki **Geri al** bir önceki değişikliği de geri alabiliyordu. Bildirim artık kapanıyor.
- Kontrol listesinden tek madde silinince de, öteki silmelerde olduğu gibi **Geri al** düğmeli bir bildirim çıkıyor.

## [2.2.0] - 2026-12-29

### Değişti
- **Daha sade düzen**: soldaki simge şeridi kalktı. Arama, Bugün, projeler ve ayarlar tek kenar çubuğunda; Ctrl+B onu dar bir simge şeridine katlar. Projenin adı bir satırda, görünümler ile arama ve filtre altındaki satırda.
- **Kart penceresi** tek sütun: üstte başlık ve liste; altında etiket, tarih, kontrol listesi, dosya ve kapak düğmeleri; sonra kartın içeriği. Arşivleme, silme ve şablon ⋯ menüsünde. Uzun başlıklar ve maddeler alt satıra geçiyor. Tarih penceresinde takvim, saat, hatırlatıcı ve tekrar yan yana.
- **Ayarlar** ve **Proje ayarları** küçük pencerelere de sığan aynı düzeni kullanıyor. Yedek ve eşitleme ile içe ve dışa aktarma ayrı bölümler oldu; etiketler ve alanlar yerinde düzenleniyor, arşiv Proje ayarları'nda.
- Kart, etiket, alan, kontrol listesi ya da yorum silerken artık soru sorulmuyor: bir bildirim ne olduğunu söylüyor ve **Geri al** düğmesi sunuyor.
- Arama ve filtre, eşleşmeyen kartları tahtada ve takvimde soluklaştırmak yerine gizliyor. Yeni filtreler: etiketsiz, tarihsiz.
- **Bugün** önümüzdeki yedi günü de gösteriyor; kartın yanındaki daire kartı tamamlıyor.
- İlk Esc metin kutusundan çıkıyor, ikincisi pencereyi kapatıyor. Bir menüyü kapatan tıklama arkadaki kartı kapatmıyor.
- İşaretsiz kutular ve ikincil yazılar her temada daha görünür; kaydırma çubukları düğmelerin üstüne binmiyor.

### Eklendi
- Kartlarda (tahta, takvim, tablo, Bugün), listelerde ve projelerde **sağ tık menüsü**.
- Kenar çubuğundaki projeler sürüklenerek sıralanıyor.
- Takvimde bir güne tıklayınca o tarihe kart ekleniyor. Birkaç güne yayılan kart herhangi bir gününden sürüklenebiliyor.
- Yeni proje penceresinde kendi şablonların seçilebiliyor.
- Özet'teki geciken ve yaklaşan kartlar tıklanınca liste olarak açılıyor.

### Düzeltildi
- Yazılıp eklenmemiş yorum ya da kontrol listesi maddesi, kart kapanınca korunuyor.
- Bugün, tablo, özet ve uzun çevirilerde yazıların düğmelere taşması giderildi.
- Filtre açıkken bırakılan kart yanlış yere gidebiliyordu.
- Ayarların bir bölümündeki kaydırma konumu ötekine taşınıyordu.
