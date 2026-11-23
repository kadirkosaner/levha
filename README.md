# Levha

Windows için proje tahtası. Tarayıcı yok: `Levha.exe` dosyasına çift tıklayınca program açılır.

Soldan bir proje seçilir veya yenisi oluşturulur. Her yeni proje üç listeyle başlar: Yapılacak, Sürüyor, Bitti. Yeni liste en sağdaki **Liste ekle** kutusundan eklenir; bir listenin `...` menüsünden soluna veya sağına da liste açılabilir, liste sola-sağa taşınabilir. Kartlar sürüklenerek başka listeye veya aynı listede başka bir sıraya taşınır.

Karta tıklayınca kart penceresi açılır:

- **Etiketler:** Her projede altı hazır etiket vardır (Kolay, Bekliyor, Önemli, Acil, Fikir, Bilgi). Kartta küçük renkli bir nokta ve adıyla görünür. Adı ve rengi değiştirilebilir, yenisi eklenebilir.
- **Son tarih:** Takvimden seçilir. Yaklaşınca sarı, geçince kırmızı zeminle görünür; tamamlandı işaretlenince yeşil bir onay işareti olur.
- **Kapak:** Kartın üstüne soluk renkli bir şerit.
- **Yapılacaklar:** İşaretlenebilir maddeler; kartta `☑ 2/4` gibi ilerleme görünür.
- **Açıklama** ve kartın hangi listede olduğu.

Değişiklikler anında kaydedilir. Kart penceresi Esc ile, × ile ya da dışına tıklayınca kapanır.

Tahtanın üstündeki arama kutusu (Ctrl+F) kart başlığında, açıklamada ve yapılacaklarda arar. **Filtre** etikete ya da son tarih durumuna göre süzer. Uymayan kartlar gizlenmez, soluklaşır.

Kenar çubuğundaki **Bugün**, bütün projelerde geciken ve bugün ya da yarın teslim edilecek kartları tek listede toplar.

Kart eklerken birden çok satır yazılır ya da yapıştırılırsa her satır ayrı kart olur (yeni satır için Shift+Enter). Kart sürüklenirken bırakılacağı yerde kesik çizgili bir boşluk açılır.

Bir listenin `···` menüsünden:

- **Listeyi daralt:** Liste dik yazılı ince bir şeride döner; tıklayınca açılır, üstüne kart bırakılabilir.
- **İş sınırı:** Kart sayısı sınırı aşınca sayaç kırmızıya döner; ekleme engellenmez.
- **Bütün kartları arşivle:** Örneğin "Bitti" listesini temizlemek için.

Kartlar silinmeden **arşivlenebilir** (kart penceresinde "Arşivle" ya da seçili kartta Delete). Tahtanın `···` menüsündeki **Arşiv**'den geri alınır. Her değişiklik **Ctrl+Z** ile geri alınır, **Ctrl+Y** ile yinelenir (son 50 adım).

Klavye kısayollarının listesi için `?` tuşuna bas: oklarla kartlar arasında gezilir, Enter kartı açar, Ctrl+oklar kartı taşır, N kart ekler, Ctrl+B kenar çubuğunu gizler.

Arayüz sade tutuldu: renk yalnızca bir şey anlatınca görünür. **Görünüm ve tema**’dan dört tema seçilir: Açık, Kum, Koyu ve Grafit. Aynı yerden **sık görünüm** açılır: kartlar küçülür, etiketler yalnızca nokta olur. Her projenin tahtasına **Zemin** düğmesinden hafif bir ton verilebilir (Düz, Taş, Sis, Kâğıt).

Kartlar bu bilgisayarda kalır. Windows’ta kayıt dosyası `%APPDATA%\Levha\levha.json` yolundadır; tema ve sık görünüm ayarı da aynı dosyada durur. Her gün ilk açılışta dosyanın bir kopyası `%APPDATA%\Levha\yedekler\` klasörüne alınır, son 10 gün saklanır. **Görünüm ve tema**'daki "Klasörü aç" bu klasörü açar. Eski sürümlerin dosyaları olduğu gibi açılır: eski on temanın her biri en yakın yeni temaya geçer, renk geçişli arka planlar düz zemine döner.

Yazı tipi [Inter](https://rsms.me/inter/) (SIL Open Font License, `assets/Inter-LICENSE.txt`).

## Çalıştırma

`release/Levha.exe` dosyasını indirip çift tıklayın. İlk açılışta örnek bir “Ev işleri” tahtası gelir; “Anladım” deyince o uyarı bir daha çıkmaz.

## Kaynaktan derlemek

### Windows’ta (en kolayı)

1. https://rustup.rs adresinden `rustup-init.exe` indirip kurun. Kurulum “Visual Studio C++ Build Tools” isterse onu da kurun.
2. Yeni bir PowerShell açıp proje klasöründe:

```powershell
cargo build --release
```

Çıkan dosya `target\release\Levha.exe` olur; tek başına çalışır, yanına başka dosya gerekmez.

Geliştirirken hızlıca denemek için `cargo run`, testler için `cargo test`.

### Linux’tan Windows için

MinGW gerekir (`x86_64-w64-mingw32-gcc`; Ubuntu’da `sudo apt install gcc-mingw-w64-x86-64`).

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Çıkan dosya `target/x86_64-pc-windows-gnu/release/Levha.exe` olur.

### Linux’ta çalıştırmak

```bash
cargo run
```

Ubuntu’da pencere açılmazsa: `sudo apt install libxkbcommon-x11-0 libgl1-mesa-dri`.

## Kayıt dosyası bozulursa

`levha.json` okunamazsa Levha onu silmez; aynı klasörde `levha-bozuk-<zaman>.json` adıyla kenara alır ve örnek tahtayla açılır.
