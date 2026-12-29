# Değişiklikler

[English](CHANGELOG.md) · **Türkçe**

Levha'daki önemli değişiklikler. Türkçe notlar 2.2.0 ile başlar; önceki sürümler [İngilizce listede](CHANGELOG.md).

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
