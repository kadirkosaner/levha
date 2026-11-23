# Levha

Windows için proje tahtası. Tarayıcı yok: `Levha.exe` dosyasına çift tıklayınca program açılır.

Soldan bir proje seçilir veya yenisi oluşturulur. Her yeni proje üç sütunla başlar: Yapılacak, Sürüyor, Bitti. Sütunların arasındaki `+` ile araya yeni bir sütun eklenir. Kartlar sürüklenerek başka sütuna veya aynı sütunda başka bir sıraya taşınır.

Kartlar bu bilgisayarda kalır. Windows’ta kayıt dosyası `%APPDATA%\Levha\levha.json` yolundadır. Soldaki **Ayarlar**’dan görünüm seçilir: Kağıt, Gece (koyu mod), Deniz ve Zeytin. Seçim aynı dosyada durur.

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
