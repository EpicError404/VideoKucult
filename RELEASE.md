### Windows 11 x64

`VideoKucult-Windows-x64.zip` dosyasını indirip bir klasöre çıkarın. ZIP, FFmpeg içermez. Mevcut uyumlu `ffmpeg.exe` dosyanızı aynı klasöre kopyalayın veya internet bağlantısıyla `ffmpeg-kur.cmd` dosyasını bir kez çalıştırın. Sonrasında `videokucult.exe` çevrimdışı çalışır.

Kurulum aracı, PyPI üzerinden imageio-ffmpeg 0.6.0 paketini indirir ve SHA-256 değerini doğrular. İçerdiği FFmpeg 7.1 eski bir sürümdür; güvenilmeyen videolar için güncel, güvenlik yamaları uygulanmış bir FFmpeg kullanın.

### Yenilikler

- Varsayılan kodlayıcı H.265/HEVC. Sıkıştırma sekmesinden H.264 veya AV1 de seçilebilir.
- Geçersiz renk bilgileri için geçici kopyada otomatik onarım denemesi.
- H.264 kodlayıcı başlatma hatalarında düşük kaynak kullanımlı ikinci deneme.
