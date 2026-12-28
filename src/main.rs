#![cfg_attr(not(test), windows_subsystem = "windows")]
mod engine;
mod queue;
mod theme;
use eframe::egui::*;
use engine::{Event as Report, Settings};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use theme::*;

const PRESETS: [(&str, u32, u32); 8] = [
    ("Platform seç…", 0, 0),
    ("YouTube   16:9", 1920, 1080),
    ("Reels / TikTok   9:16", 1080, 1920),
    ("Instagram   1:1", 1080, 1080),
    ("Instagram   4:5", 1080, 1350),
    ("Klasik   4:3", 1440, 1080),
    ("Sinema   21:9", 2520, 1080),
    ("Fotoğraf   3:2", 1620, 1080),
];
const SIZES: [(u32, u32); 8] = [
    (426, 240),
    (640, 360),
    (854, 480),
    (1280, 720),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
    (7680, 4320),
];
fn select_codec(ui: &mut Ui, s: &mut Settings) {
    ui.add_enabled_ui(s.format != 3, |ui| {
        select(
            ui,
            "Video kodlayıcı",
            &mut s.codec,
            &["H.264", "H.265 / HEVC", "AV1"],
        );
    });
}

#[derive(Default)]
struct App {
    logo: Option<TextureHandle>,
    files: Vec<PathBuf>,
    options: Settings,
    tab: usize,
    resolution: usize,
    preset: usize,
    custom: (u32, u32),
    dark: bool,
    worker: Option<mpsc::Receiver<Report>>,
    cancel: Arc<AtomicBool>,
    progress: u32,
    status: String,
    notice: Option<String>,
}
impl App {
    fn add(&mut self, paths: Vec<PathBuf>) {
        let before = self.files.len();
        queue::add(&mut self.files, paths);
        self.progress = 0;
        self.status = if before == self.files.len() {
            "Yeni ve desteklenen bir video bulunamadı.".into()
        } else {
            format!("{} video eklendi", self.files.len() - before)
        };
    }
    fn start(&mut self) {
        if self.files.is_empty() {
            return;
        }
        if let Err(err) = self.options.validate() {
            self.notice = Some(err);
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.worker = Some(rx);
        self.cancel = Arc::default();
        self.progress = 0;
        self.status = "Hazırlanıyor…".into();
        let (files, options, cancel) = (
            self.files.clone(),
            self.options.clone(),
            self.cancel.clone(),
        );
        std::thread::spawn(move || engine::batch(files, options, cancel, tx));
    }
    fn poll(&mut self, ctx: &Context) {
        while let Some(rx) = &self.worker {
            match rx.try_recv() {
                Ok(Report::Progress(n, msg)) => {
                    self.progress = n;
                    self.status = msg;
                }
                Ok(Report::Done(msg)) => {
                    self.worker = None;
                    self.status = msg.lines().next().unwrap_or_default().to_owned();
                    if msg.contains('\n') {
                        self.notice = Some(msg);
                    } else {
                        self.progress = 100;
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.notice = Some("Dönüştürme beklenmedik şekilde durdu.".into());
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(100));
                    break;
                }
            }
        }
    }
    fn queue(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Video kuyruğu").size(18.).strong());
            ui.label(
                RichText::new(self.files.len().to_string())
                    .color(accent(ui))
                    .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !self.files.is_empty() && ui.link("Temizle").clicked() {
                    self.files.clear();
                    self.progress = 0;
                    self.status.clear();
                }
            });
        });
        ui.add_space(5.);
        let (rect, response) = ui.allocate_exact_size(
            vec2(
                ui.available_width(),
                if self.files.is_empty() { 158. } else { 84. },
            ),
            Sense::click(),
        );
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let c = rect.center();
        let a = accent(ui);
        let p = ui.painter();
        let hover = response.hovered() || ui.input(|i| !i.raw.hovered_files.is_empty());
        p.rect(
            rect,
            12.,
            soft(ui),
            Stroke::new(
                if hover { 2_f32 } else { 1_f32 },
                a.gamma_multiply(if hover { 1. } else { 0.45 }),
            ),
        );
        let top = c - vec2(0., if self.files.is_empty() { 27. } else { 13. });
        let line = Stroke::new(2_f32, a);
        p.line_segment([top + vec2(0., 7.), top - vec2(0., 10.)], line);
        p.add(Shape::line(
            vec![
                top + vec2(-7., -3.),
                top - vec2(0., 10.),
                top + vec2(7., -3.),
            ],
            line,
        ));
        p.add(Shape::line(
            vec![
                top + vec2(-12., 5.),
                top + vec2(-12., 12.),
                top + vec2(12., 12.),
                top + vec2(12., 5.),
            ],
            line,
        ));
        p.text(
            top + vec2(0., 32.),
            Align2::CENTER_CENTER,
            "Videoları buraya bırakın",
            FontId::proportional(15.),
            a,
        );
        if self.files.is_empty() {
            p.text(
                top + vec2(0., 56.),
                Align2::CENTER_CENTER,
                "MP4, MKV, MOV, AVI, WebM…",
                FontId::proportional(12.),
                muted(ui),
            );
        }
        ui.add_space(3.);
        ui.columns(2, |cols| {
            if (primary(&mut cols[0], "+  Video ekle", rect.width() / 2. - 5.).clicked()
                || response.clicked())
                && let Some(files) = rfd::FileDialog::new().set_title("Video seç").pick_files()
            {
                self.add(files);
            }
            if cols[1]
                .add_sized([rect.width() / 2. - 5., 40.], Button::new("Klasör ekle"))
                .clicked()
                && let Some(dir) = rfd::FileDialog::new().pick_folder()
            {
                self.add(vec![dir]);
            }
        });
        ui.add_space(4.);
        if self.files.is_empty() {
            caption(
                ui,
                "Videolar sırayla işlenir. Orijinal dosyalarınız korunur.",
            );
        } else {
            let mut remove = None;
            ScrollArea::vertical()
                .id_salt("files")
                .max_height(220.)
                .show_rows(ui, 36., self.files.len(), |ui, range| {
                    for i in range {
                        let path = &self.files[i];
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{:02}", i + 1)).color(accent(ui)));
                            ui.add_sized(
                                [ui.available_width() - 42., 34.],
                                Label::new(path.file_name().unwrap_or_default().to_string_lossy())
                                    .truncate(),
                            )
                            .on_hover_text(path.display().to_string());
                            if ui
                                .small_button("×")
                                .on_hover_text("Kuyruktan çıkar")
                                .clicked()
                            {
                                remove = Some(i);
                            }
                        });
                    }
                });
            if let Some(i) = remove {
                self.files.remove(i);
                self.status.clear();
                self.progress = 0;
            }
        }
    }
    fn settings(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Dönüştürme ayarları").size(18.).strong());
        ui.add_space(4.);
        ui.columns(3, |cols| {
            for (i, title) in ["Boyut", "Sıkıştırma", "Düzenleme"].iter().enumerate() {
                let ui = &mut cols[i];
                let active = i == self.tab;
                let mut b = Button::new(*title);
                if active {
                    b = Button::new(RichText::new(*title).color(accent(ui)).strong())
                        .fill(soft(ui))
                        .stroke(Stroke::NONE);
                }
                if ui.add_sized([ui.available_width(), 36.], b).clicked() {
                    self.tab = i;
                }
            }
        });
        ui.add_space(8.);
        let s = &mut self.options;
        match self.tab {
            0 => {
                ui.columns(2, |col| {
                    if select(
                        &mut col[0],
                        "Hazır ölçüler",
                        &mut self.preset,
                        &PRESETS.map(|p| p.0),
                    ) && self.preset > 0
                    {
                        let (_, w, h) = PRESETS[self.preset];
                        self.custom = (w, h);
                        self.resolution = 9;
                    }
                    if select(
                        &mut col[1],
                        "Çözünürlük",
                        &mut self.resolution,
                        &[
                            "Kaynak boyutu",
                            "426 × 240",
                            "640 × 360",
                            "854 × 480",
                            "1280 × 720",
                            "1920 × 1080",
                            "2560 × 1440",
                            "3840 × 2160",
                            "7680 × 4320",
                            "Özel ölçü",
                        ],
                    ) {
                        self.preset = 0;
                        if (1..=8).contains(&self.resolution) {
                            self.custom = SIZES[self.resolution - 1];
                        }
                    }
                });
                if self.resolution == 9 {
                    let old = self.custom;
                    ui.columns(2, |col| {
                        number(&mut col[0], "Genişlik (px)", &mut self.custom.0, 8192);
                        number(&mut col[1], "Yükseklik (px)", &mut self.custom.1, 8192);
                    });
                    if old != self.custom {
                        self.preset = 0;
                    }
                }
                s.size = match self.resolution {
                    0 => None,
                    9 => Some(self.custom),
                    i => Some(SIZES[i - 1]),
                };
                ui.add_enabled_ui(s.size.is_some(), |ui| {
                    ui.columns(2, |col| {
                        select(
                            &mut col[0],
                            "Yerleşim",
                            &mut s.fit,
                            &["Sığdır + siyah kenar", "Ortadan kırp", "Esnet"],
                        );
                        select(
                            &mut col[1],
                            "Ölçekleme",
                            &mut s.scaler,
                            &["Lanczos", "Bicubic", "Bilinear", "Nearest Neighbor"],
                        );
                    });
                });
                ui.add_space(6.);
                ui.separator();
                ui.add_space(3.);
                ui.columns(2, |col| {
                    if select(
                        &mut col[0],
                        "Dosya biçimi",
                        &mut s.format,
                        &["MP4", "MKV", "MOV", "WebM"],
                    ) && s.format == 3
                    {
                        s.codec = 2;
                    }
                    select_codec(&mut col[1], s);
                });
            }
            1 => {
                ui.columns(2, |col| {
                    select(
                        &mut col[0],
                        "Sıkıştırma yöntemi",
                        &mut s.rate,
                        &["Sabit kalite", "Hedef boyut", "Bit hızı"],
                    );
                    match s.rate {
                        0 => {
                            select(
                                &mut col[1],
                                "Görüntü kalitesi",
                                &mut s.quality,
                                &["Yüksek", "Dengeli", "Küçük dosya"],
                            );
                        }
                        1 => number(&mut col[1], "Hedef boyut (MB)", &mut s.value, u32::MAX),
                        _ => number(&mut col[1], "Bit hızı (kb/sn)", &mut s.value, u32::MAX),
                    }
                });
                caption(
                    ui,
                    [
                        "Dosya boyutu, videonun içeriğine göre değişir.",
                        "Hedef yaklaşık bir değerdir. Ses dahil hesaplanır.",
                        "Yüksek bit hızı dosya boyutunu artırır.",
                    ][s.rate],
                );
                ui.add_space(8.);
                ui.columns(2, |col| {
                    select(
                        &mut col[0],
                        "Kodlama donanımı",
                        &mut s.device,
                        &["CPU", "NVIDIA NVENC", "Intel Quick Sync", "AMD AMF"],
                    );
                    select(
                        &mut col[1],
                        "Ses",
                        &mut s.audio,
                        &["128 kb/sn", "192 kb/sn", "Aynen kopyala", "Sesi kaldır"],
                    );
                });
                ui.columns(2, |col| {
                    select_codec(&mut col[0], s);
                    col[1].add_space(14.);
                    let hint = if s.format == 3 {
                        "WebM için AV1 seçili."
                    } else {
                        [
                            "Eski cihazlarla geniş uyumluluk.",
                            "Daha verimli sıkıştırma. Oynatıcı HEVC desteklemeli.",
                            "Yüksek sıkıştırma. CPU ile kodlama daha uzun sürebilir.",
                        ][s.codec]
                    };
                    caption(&mut col[1], hint);
                });
                if s.device > 0 {
                    caption(ui, "GPU kodlaması için uyumlu donanım ve sürücü gerekir.");
                }
            }
            _ => {
                ui.columns(2, |col| {
                    select(
                        &mut col[0],
                        "Görüntü işlemi",
                        &mut s.effect,
                        &[
                            "Değiştirme",
                            "90° sağa",
                            "180°",
                            "90° sola",
                            "Yatay ayna",
                            "Dikey ayna",
                            "Keskinleştir",
                            "Gürültü azalt",
                        ],
                    );
                    select(
                        &mut col[1],
                        "Kare hızı",
                        &mut s.fps,
                        &[
                            "Kaynak FPS",
                            "24 FPS",
                            "25 FPS",
                            "30 FPS",
                            "50 FPS",
                            "60 FPS",
                            "120 FPS",
                        ],
                    );
                });
                ui.add_space(10.);
                ui.separator();
                ui.add_space(6.);
                ui.columns(2, |col| {
                    number(&mut col[0], "Başlangıç (sn)", &mut s.start, u32::MAX);
                    number(&mut col[1], "Süre (sn)", &mut s.length, u32::MAX);
                });
                caption(ui, "Süreyi 0 bırakırsanız video sonuna kadar işlenir.");
            }
        }
    }
    fn footer(&mut self, ui: &mut Ui) {
        let busy = self.worker.is_some();
        let s = &self.options;
        let size = s
            .size
            .map_or_else(|| "Kaynak boyutu".to_owned(), |(w, h)| format!("{w} × {h}"));
        let summary = format!(
            "{}   ·   {}   ·   {}   ·   {}",
            engine::FORMATS[s.format].to_uppercase(),
            ["H.264", "H.265", "AV1"][s.codec],
            size,
            ["CPU", "NVIDIA", "Intel", "AMD"][s.device]
        );
        ui.horizontal(|ui| {
            let w = ui.available_width() - 202.;
            ui.allocate_ui_with_layout(vec2(w, 48.), Layout::top_down(Align::Min), |ui| {
                ui.set_width(w);
                ui.label(RichText::new(summary).strong());
                if busy {
                    ui.add(
                        ProgressBar::new(self.progress as f32 / 100.)
                            .fill(BRAND)
                            .desired_width(w)
                            .desired_height(6.),
                    );
                }
                let msg = if self.status.is_empty() && !self.files.is_empty() {
                    "Dönüştürmeye hazır"
                } else if self.status.is_empty() {
                    "Dönüştürmek için video ekleyin."
                } else {
                    &self.status
                };
                ui.add(Label::new(RichText::new(msg).size(13.).color(muted(ui))).truncate())
                    .on_hover_text(msg);
            });
            if busy {
                if ui
                    .add_sized(
                        [190., 42.],
                        Button::new(format!("İptal et   ·   %{}", self.progress)),
                    )
                    .clicked()
                {
                    self.cancel.store(true, Ordering::Relaxed);
                    self.status = "İptal ediliyor…".into();
                }
            } else if ui
                .add_enabled_ui(!self.files.is_empty(), |ui| primary(ui, "Dönüştür", 190.))
                .inner
                .clicked()
            {
                self.start();
                ui.ctx().request_repaint();
            }
        });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.render(ctx);
    }
}
impl App {
    fn render(&mut self, ctx: &Context) {
        self.poll(ctx);
        let busy = self.worker.is_some();
        if busy && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.cancel.store(true, Ordering::Relaxed);
            self.status = "İptal ediliyor…".into();
        }
        if !busy {
            let paths = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            });
            if !paths.is_empty() {
                self.add(paths);
            }
        }
        let panel = Frame::none()
            .fill(ctx.style().visuals.panel_fill)
            .inner_margin(Margin::symmetric(24., 15.));
        TopBottomPanel::top("header").frame(panel).show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(logo) = &self.logo {
                    ui.image((logo.id(), vec2(40., 40.)));
                }
                ui.label(RichText::new("Video Küçült").size(23.).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(if self.dark {
                            "Açık tema"
                        } else {
                            "Koyu tema"
                        })
                        .clicked()
                    {
                        self.dark = !self.dark;
                        theme::set(ctx, self.dark);
                    }
                    caption(ui, "Çevrimdışı");
                });
            });
        });
        TopBottomPanel::bottom("footer")
            .frame(panel)
            .show(ctx, |ui| self.footer(ui));
        CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(ctx.style().visuals.faint_bg_color)
                    .inner_margin(20.),
            )
            .show(ctx, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        let width = ui.available_width();
                        let left = width * 0.39;
                        let height = (ui.available_height() - 42.).max(404.);
                        ui.horizontal_top(|ui| {
                            card(ui).show(ui, |ui| {
                                ui.set_width(left - 42.);
                                ui.set_min_height(height);
                                ui.vertical(|ui| self.queue(ui));
                            });
                            card(ui).show(ui, |ui| {
                                ui.set_width(width - left - 52.);
                                ui.set_min_height(height);
                                ui.vertical(|ui| {
                                    self.settings(ui);
                                    ui.add_space(10.);
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        ui.label("Kayıt yeri");
                                        let path = self
                                            .options
                                            .folder
                                            .as_ref()
                                            .map(|p| p.display().to_string())
                                            .unwrap_or_else(|| "Kaynak klasörü".into());
                                        let w = ui.available_width()
                                            - if self.options.folder.is_some() {
                                                150.
                                            } else {
                                                100.
                                            };
                                        ui.add_sized(
                                            [w.max(50.), 34.],
                                            Label::new(RichText::new(&path).color(muted(ui)))
                                                .truncate(),
                                        )
                                        .on_hover_text(path);
                                        if ui.button("Değiştir").clicked()
                                            && let Some(dir) = rfd::FileDialog::new().pick_folder()
                                        {
                                            self.options.folder = Some(dir);
                                        }
                                        if self.options.folder.is_some()
                                            && ui
                                                .small_button("×")
                                                .on_hover_text("Kaynak klasörüne dön")
                                                .clicked()
                                        {
                                            self.options.folder = None;
                                        }
                                    });
                                });
                            });
                        });
                    });
                });
            });
        if let Some(msg) = &self.notice {
            let mut dismiss = false;
            Window::new("Video Küçült")
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .collapsible(false)
                .resizable(false)
                .default_width(430.)
                .show(ctx, |ui| {
                    ScrollArea::vertical().max_height(230.).show(ui, |ui| {
                        ui.label(msg);
                    });
                    dismiss = ui.button("Tamam").clicked();
                });
            if dismiss {
                self.notice = None;
            }
        }
    }
}
fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("Geçersiz uygulama simgesi");
    let logo =
        ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([940., 690.])
            .with_min_inner_size([790., 500.])
            .with_drag_and_drop(true),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Video Küçült",
        options,
        Box::new(|cc| {
            theme::set(&cc.egui_ctx, false);
            let mut app = App {
                logo: Some(
                    cc.egui_ctx
                        .load_texture("logo", logo, TextureOptions::LINEAR),
                ),
                tab: 1,
                custom: (1280, 720),
                options: Settings {
                    codec: 1,
                    quality: 2,
                    audio: 2,
                    value: 25,
                    ..Default::default()
                },
                ..Default::default()
            };
            queue::add(
                &mut app.files,
                std::env::args_os().skip(1).map(PathBuf::from).collect(),
            );
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests;
