# Video Küçült — Windows 11 x64

ZIP'i klasöre çıkarın. `videokucult.exe` ve `ffmpeg.exe` aynı dizinde kalmalı. Kurulum, yönetici izni veya internet gerekmez. Video ya da klasör sürükleyin, ayarları seçin ve Dönüştür'e basın. Boyut, Sıkıştırma ve Düzenleme sekmelerinden seçeneklerinizi ayarlayın. Sağ üstten açık veya koyu tema seçebilirsiniz. Arayüz OpenGL destekli bir grafik sürücüsü gerektirir. Alt klasörler taranmaz. Çıktılar `_VK1`, `_VK2` şeklinde oluşturulur. Varsayılan konum kaynak dosyanın yanıdır.

* Özel ölçüde çift piksel değerleri kullanın. Sığdır siyah kenar ekler, kırp merkezden keser, esnet oranı değiştirebilir. Hazır ölçüler yalnızca çözünürlüğü değiştirir.
* Sabit kalite dosya boyutunu garanti etmez. Hedef MB tek geçişli yaklaşık hesaptır. Çok küçük hedefler kaliteyi ciddi biçimde düşürebilir. FPS dönüşümü kare atlar veya tekrarlar; yapay zekâ kullanılmaz.
* İlk video ve ilk ses işlenir. Altyazılar ve diğer akışlar aktarılmaz. Çıkış 8 bit SDR kullanımına yöneliktir; HDR renkleri korunmayabilir. Ses kopyalama hedef kapsayıcıyla uyum gerektirir. WebM için AV1 ve Opus kullanın. GPU kodlama uygun sürücü ve donanım gerektirir. Hata alırsanız CPU + MP4 + H.264 deneyin.
* Geliştirme: Rust MSVC ile `cargo test`, ardından PowerShell'de `./paket.ps1`. Paketleme ilk seferde PyPI'dan SHA256 doğrulamalı imageio-ffmpeg 0.6.0 paketini indirir. Uygulamanın kendisi ağdan indirme yapmaz.

## FFmpeg

Ayrı çalışan FFmpeg 7.1 essentials (Gyan.dev), GPL v3: `GPL-3.0.txt`. Kaynak: https://ffmpeg.org/releases/ffmpeg-7.1.tar.xz ; derleme bilgileri: `ffmpeg.exe -version`, https://www.gyan.dev/ffmpeg/builds/ . Eski bir derlemedir; yalnızca güvenilir yerel videolar kullanın. Dış dağıtımdan önce güncel güvenlik yamalarını ve GPL kapsamında tam karşılık gelen kaynak kodunu, bağımlılıkları ve derleme betiklerini sağlama yükümlülüklerini kontrol edin.
