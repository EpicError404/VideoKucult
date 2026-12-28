# Video Küçült — Windows 11 x64

[Son Windows sürümünü indir](https://github.com/EpicError404/VideoKucult/releases/latest/download/VideoKucult-Windows-x64.zip) · [SHA-256](https://github.com/EpicError404/VideoKucult/releases/latest/download/VideoKucult-Windows-x64.zip.sha256)

1. ZIP'i yazma izniniz olan bir klasöre çıkarın.
2. GitHub paketi FFmpeg içermez. Uyumlu `ffmpeg.exe` dosyanızı klasöre kopyalayın veya internet bağlantısıyla `ffmpeg-kur.cmd` dosyasını bir kez çalıştırın. Araç PyPI'dan yaklaşık 31 MB indirir ve SHA-256 özetini doğrular. Mevcut `ffmpeg.exe` dosyasını değiştirmez.
3. `videokucult.exe` dosyasını açın. Dönüştürme çevrimdışı çalışır ve yönetici izni gerektirmez.

## Kullanım

 Video ya da klasör sürükleyin, ayarları seçin ve Dönüştür'e basın. Boyut, Sıkıştırma ve Düzenleme sekmelerinden seçeneklerinizi ayarlayın. Sağ üstten açık veya koyu tema seçebilirsiniz. Arayüz OpenGL destekli bir grafik sürücüsü gerektirir. Alt klasörler taranmaz. Çıktılar `_VK1`, `_VK2` şeklinde oluşturulur. Varsayılan konum kaynak dosyanın yanıdır.

* Özel ölçüde çift piksel değerleri kullanın. Sığdır siyah kenar ekler, kırp merkezden keser, esnet oranı değiştirebilir. Hazır ölçüler yalnızca çözünürlüğü değiştirir.
* Varsayılan video kodlayıcı H.265 (HEVC). Sıkıştırma veya Boyut sekmesinden AV1 ya da H.264 seçilebilir. H.265 ve AV1 için uyumlu oynatıcı gerekir. Daha geniş cihaz desteği için H.264 seçin.
* Sabit kalite dosya boyutunu garanti etmez. Hedef MB tek geçişli yaklaşık hesaptır. Çok küçük hedefler kaliteyi ciddi biçimde düşürebilir. FPS dönüşümü kare atlar veya tekrarlar; yapay zekâ kullanılmaz.
* İlk video ve ilk ses işlenir. Altyazılar ve diğer akışlar aktarılmaz. Çıkış 8 bit SDR kullanımına yöneliktir; HDR renkleri korunmayabilir. Ses kopyalama hedef kapsayıcıyla uyum gerektirir. WebM için AV1 ve Opus kullanın. GPU kodlama uygun sürücü ve donanım gerektirir. Hata alırsanız CPU + MP4 + H.264 deneyin.

## Geliştirme ve sürüm yayımlama

Windows'ta Rust MSVC ve Windows SDK ile `./paket.ps1` yerel kullanım için FFmpeg dahil ZIP oluşturur. `./paket.ps1 -GitHub` ise FFmpeg yerine kurulum aracını ekler. Tüm testler için paketlemeden sonra `cargo test --locked -- --include-ignored` çalıştırın.

GitHub Actions, `main` dalına yapılan gönderimlerde ve çekme isteklerinde biçimlendirme, Clippy, derleme ve gerçek FFmpeg testlerini çalıştırır. Yayın için `Cargo.toml`, `Cargo.lock` ve `RELEASE.md` dosyalarını güncelleyin. İlgili commit'i `main` dalına gönderin, ardından sürümle eşleşen `vX.Y.Z` etiketini oluşturup gönderin. Etiketli derleme başarılı olursa Windows ZIP'i ve SHA-256 özeti GitHub Releases üzerinde yayımlanır.

## FFmpeg

Ayrı çalışan FFmpeg 7.1 essentials (Gyan.dev), GPL v3: `GPL-3.0.txt`. Kaynak: https://ffmpeg.org/releases/ffmpeg-7.1.tar.xz ; derleme bilgileri: `ffmpeg.exe -version`, https://www.gyan.dev/ffmpeg/builds/ . Eski bir derlemedir; yalnızca güvenilir yerel videolar kullanın. Dış dağıtımdan önce güncel güvenlik yamalarını ve GPL kapsamında tam karşılık gelen kaynak kodunu, bağımlılıkları ve derleme betiklerini sağlama yükümlülüklerini kontrol edin.
