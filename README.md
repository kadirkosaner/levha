# Levha

Windows için proje tahtası. Tarayıcı yok: `Levha.exe` dosyasına çift tıklayınca program açılır.

Soldan bir proje seçilir veya yenisi oluşturulur. Her yeni proje üç sütunla başlar: Yapılacak, Sürüyor, Bitti. Sütunların arasındaki `+` ile araya yeni bir sütun eklenir. Kartlar sürüklenerek başka sütuna veya aynı sütunda başka bir sıraya taşınır.

Kartlar bu bilgisayarda kalır. Windows’ta kayıt dosyası `%APPDATA%\Levha\levha.json` yolundadır. Soldaki **Ayarlar**’dan görünüm seçilir: Kağıt, Gece (koyu mod), Deniz ve Zeytin. Seçim aynı dosyada durur.

## Çalıştırma

`release/Levha.exe` dosyasını indirip çift tıklayın. İlk açılışta örnek bir “Ev işleri” tahtası gelir; “Anladım” deyince o uyarı bir daha çıkmaz.

## Kaynaktan derlemek

Windows hedefi için Rust ve MinGW gerekir (`x86_64-w64-mingw32-gcc`).

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

Çıkan dosya `target/x86_64-pc-windows-gnu/release/Levha.exe` olur.

Aynı kodu Linux’ta denemek için:

```bash
cargo run
```
