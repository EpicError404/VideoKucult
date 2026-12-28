use std::{
    fs,
    io::{BufRead, BufReader},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, String>;
pub const FORMATS: [&str; 4] = ["mp4", "mkv", "mov", "webm"];
#[derive(Clone, Default)]
pub struct Settings {
    pub size: Option<(u32, u32)>,
    pub fit: usize,
    pub scaler: usize,
    pub codec: usize,
    pub device: usize,
    pub format: usize,
    pub quality: usize,
    pub rate: usize,
    pub value: u32,
    pub audio: usize,
    pub fps: usize,
    pub effect: usize,
    pub start: u32,
    pub length: u32,
    pub folder: Option<PathBuf>,
}
impl Settings {
    pub fn validate(&self) -> Result<()> {
        if let Some((w, h)) = self.size
            && [w, h].iter().any(|v| !(2..=8192).contains(v) || v % 2 != 0)
        {
            return Err("Ölçüler 2–8192 arasında çift sayı olmalı.".into());
        }
        if self.format == 3 && self.codec != 2 {
            return Err("WebM için AV1 seçin.".into());
        }
        if self.rate != 0 && self.value == 0 {
            return Err("Hedef değer sıfır olamaz.".into());
        }
        if self.rate == 1 && self.audio == 2 {
            return Err("Hedef MB için sesi kopyalamak yerine AAC/Opus veya sessiz seçin.".into());
        }
        Ok(())
    }
    fn filters(&self) -> String {
        let mut f = vec![];
        if self.effect > 0 {
            f.push(
                [
                    "",
                    "transpose=clock",
                    "hflip,vflip",
                    "transpose=cclock",
                    "hflip",
                    "vflip",
                    "unsharp",
                    "hqdn3d",
                ][self.effect]
                    .to_owned(),
            )
        }
        let flag = ["lanczos", "bicubic", "bilinear", "neighbor"][self.scaler];
        if let Some((w, h)) = self.size {
            let base = format!("scale={w}:{h}:flags={flag}");
            f.push(match self.fit {
 0=>format!("{base}:force_original_aspect_ratio=decrease:force_divisible_by=2,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"),
 1=>format!("{base}:force_original_aspect_ratio=increase:force_divisible_by=2,crop={w}:{h}"),
 _=>base});
            f.push("setsar=1".into());
        } else {
            f.push("pad=ceil(iw/2)*2:ceil(ih/2)*2".into())
        }
        if self.fps > 0 {
            f.push(format!("fps={}", [0, 24, 25, 30, 50, 60, 120][self.fps]))
        }
        f.join(",")
    }
    fn encode(&self, c: &mut Command, seconds: f64, compatibility: bool) -> Result<()> {
        let encoder = [
            ["libx264", "libx265", "libaom-av1"],
            ["h264_nvenc", "hevc_nvenc", "av1_nvenc"],
            ["h264_qsv", "hevc_qsv", "av1_qsv"],
            ["h264_amf", "hevc_amf", "av1_amf"],
        ][self.device][self.codec];
        c.args([
            "-map",
            "0:V:0",
            "-vf",
            &self.filters(),
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            encoder,
        ]);
        if self.device == 0 {
            if self.codec == 2 {
                c.args(["-cpu-used", "6", "-row-mt", "1"]);
            } else if compatibility {
                c.args(["-threads:v", "2", "-preset", "veryfast"]);
            } else {
                c.args(["-preset", "fast"]);
            }
        }
        if self.codec == 1 && matches!(self.format, 0 | 2) {
            c.args(["-tag:v", "hvc1"]);
        }
        let audio = [128, 192, 0, 0][self.audio];
        if self.rate == 0 {
            // CRF scales differ between software encoders; hardware uses its own quality controls.
            let levels = match (self.device, self.codec) {
                (0, 1) => [23, 28, 32],
                (_, 2) => [27, 31, 36],
                _ => [19, 23, 28],
            };
            let q = levels[self.quality].to_string();
            match self.device {
                0 => {
                    c.args(["-crf", &q]);
                }
                1 => {
                    c.args(["-rc", "vbr", "-cq", &q, "-b:v", "0"]);
                }
                2 => {
                    c.args(["-global_quality", &q]);
                }
                _ => {
                    c.args(["-rc", "cqp", "-qp_i", &q, "-qp_p", &q]);
                }
            }
        } else {
            let kbps = if self.rate == 1 {
                if seconds <= 0.0 {
                    return Err("Hedef boyut için süre okunamadı.".into());
                }
                (self.value as f64 * 7840.0 / seconds) as i64 - audio
            } else {
                i64::from(self.value)
            };
            if kbps < 50 {
                return Err("Bit hızı çok düşük. Hedefi büyütün.".into());
            }
            c.args(["-b:v", &format!("{kbps}k")]);
        }
        if self.audio == 3 {
            c.arg("-an");
        } else {
            c.args([
                "-map",
                "0:a:0?",
                "-c:a",
                match self.audio {
                    2 => "copy",
                    _ if self.format == 3 => "libopus",
                    _ => "aac",
                },
            ]);
            if audio > 0 {
                c.args(["-b:a", &format!("{audio}k")]);
            }
        }
        if self.format == 0 {
            c.args(["-movflags", "+faststart"]);
        }
        Ok(())
    }
}
fn duration(text: &str) -> Option<f64> {
    let mut parts = text
        .split_once("Duration: ")?
        .1
        .split(',')
        .next()?
        .split(':');
    let mut seconds = 0.;
    for _ in 0..3 {
        seconds = seconds * 60. + parts.next()?.parse::<f64>().ok()?;
    }
    Some(seconds)
}
fn command(bin: &Path) -> Command {
    let mut c = Command::new(bin);
    c.creation_flags(0x08000000)
        .args(["-nostdin", "-hide_banner", "-n"]);
    c
}
fn run(
    bin: &Path,
    input: &Path,
    out: &Path,
    s: &Settings,
    cancel: &AtomicBool,
    update: impl Fn(u32, String),
) -> Result<()> {
    let probe = command(bin)
        .arg("-i")
        .arg(input)
        .output()
        .map_err(|e| e.to_string())?;
    let info = String::from_utf8_lossy(&probe.stderr);
    let total = duration(&info).unwrap_or(0.);
    let mut seconds = (total - s.start as f64).max(0.);
    if s.length > 0 {
        seconds = if total > 0. {
            seconds.min(s.length as f64)
        } else {
            s.length as f64
        };
    }
    if total > 0. && seconds <= 0. {
        return Err("Başlangıç video süresini aşıyor.".into());
    }
    let repaired = out.with_file_name("color-repair.mkv");
    let attempt = |mode| {
        let source = if mode == Mode::RepairColor {
            update(0, "Geçersiz renk bilgisi düzeltiliyor…".into());
            // The decoder reads the matrix from the bitstream before video filters run.
            // Clear the invalid tag without guessing a new matrix or re-encoding pixels.
            let mut copy = command(bin);
            copy.arg("-i").arg(input).args(["-map", "0:V:0"]);
            if s.audio != 3 {
                copy.args(["-map", "0:a:0?"]);
            }
            copy.args(["-c", "copy", "-colorspace:v", "unknown"]);
            if let Some(filter) = color_filter(&info) {
                copy.args(["-bsf:v", filter]);
            }
            execute(copy, &repaired, total, cancel, &|p, _| {
                update(0, format!("Renk bilgisi düzeltiliyor: %{p}"));
            })?;
            repaired.as_path()
        } else {
            input
        };
        let compatibility = mode == Mode::LowResource;
        let mut c = command(bin);
        if compatibility {
            update(0, "H.264 uyumluluk modunda yeniden deneniyor…".into());
            c.args(["-filter_threads", "1", "-threads:v", "2"]);
        }
        if s.start > 0 {
            c.arg("-ss").arg(s.start.to_string());
        }
        c.arg("-i").arg(source);
        if s.length > 0 {
            c.arg("-t").arg(s.length.to_string());
        }
        s.encode(&mut c, seconds, compatibility)?;
        execute(c, out, seconds, cancel, &update)
    };
    let result = with_retry(s, out, cancel, attempt);
    let _ = fs::remove_file(repaired);
    result
}

fn color_filter(info: &str) -> Option<&'static str> {
    let codec = info
        .lines()
        .filter(|line| !line.contains("(attached pic)"))
        .find_map(|line| line.split_once("Video: "))?
        .1
        .split([',', ' '])
        .next()?;
    match codec {
        "h264" => Some("h264_metadata=matrix_coefficients=2"),
        "hevc" => Some("hevc_metadata=matrix_coefficients=2"),
        "av1" => Some("av1_metadata=matrix_coefficients=2"),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Normal,
    RepairColor,
    LowResource,
}

fn with_retry(
    s: &Settings,
    out: &Path,
    cancel: &AtomicBool,
    attempt: impl Fn(Mode) -> Result<()>,
) -> Result<()> {
    let Err(first) = attempt(Mode::Normal) else {
        return Ok(());
    };
    let encoder_error = first.contains("libx264")
        && [
            "Could not open encoder before EOF",
            "Error while opening encoder",
            "Error initializing output stream",
        ]
        .iter()
        .any(|message| first.contains(message));
    if cancel.load(Ordering::Relaxed) {
        return Err(first);
    }
    let (mode, reason) = if first.contains("Invalid color space") {
        (
            Mode::RepairColor,
            "Geçersiz renk bilgisiyle karşılaşıldı. Renk onarımıyla dönüşüm tamamlanamadı.",
        )
    } else if s.device == 0 && s.codec == 0 && encoder_error {
        (Mode::LowResource, "H.264 kodlayıcısı başlatılamadı.")
    } else {
        return Err(first);
    };
    // Only the private staging file may be removed; keep FFmpeg's -n protection.
    if let Err(e) = fs::remove_file(out)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        return Err(format!("{first}\nGeçici çıktı temizlenemedi: {e}"));
    }
    attempt(mode).map_err(|second| format!("{reason}\nSon hata: {second}\nİlk deneme: {first}"))
}

fn execute(
    mut c: Command,
    out: &Path,
    seconds: f64,
    cancel: &AtomicBool,
    update: &impl Fn(u32, String),
) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        return Err("İptal edildi".into());
    }
    let mut child = c
        .args(["-loglevel", "error", "-nostats", "-progress", "pipe:1"])
        .arg(out)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let errors = thread::spawn(move || {
        BufReader::new(stderr)
            .lines()
            .map_while(std::result::Result::ok)
            .fold(String::new(), |mut acc, line| {
                if acc.len() < 3000 {
                    acc.push_str(&line);
                    acc.push('\n');
                }
                acc
            })
    });
    let (tx, rx) = mpsc::channel();
    let now = Instant::now();
    thread::spawn(move || {
        for line in BufReader::new(stdout)
            .lines()
            .map_while(std::result::Result::ok)
        {
            if let Some(us) = line
                .strip_prefix("out_time_us=")
                .and_then(|n| n.parse::<f64>().ok())
            {
                let _ = tx.send(us / 1e6);
            }
        }
    });
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("İptal edildi".into());
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            if status.success() {
                return Ok(());
            }
            let err = errors.join().unwrap_or_default();
            return Err(format!("FFmpeg {status}: {err}"));
        }
        if let Ok(t) = rx.try_recv()
            && seconds > 0.
            && t > 0.
        {
            let fraction = (t / seconds).min(1.);
            update(
                (fraction * 100.) as u32,
                format!(
                    "Kalan ≈ {:.0} sn",
                    now.elapsed().as_secs_f64() * (1. / fraction - 1.)
                ),
            );
        }
        thread::sleep(Duration::from_millis(100));
    }
}
pub enum Event {
    Progress(u32, String),
    Done(String),
}
pub fn batch(files: Vec<PathBuf>, s: Settings, cancel: Arc<AtomicBool>, tx: mpsc::Sender<Event>) {
    let bin = std::env::current_exe()
        .unwrap()
        .with_file_name("ffmpeg.exe");
    let count = files.len();
    let mut ok = 0;
    let mut errors = vec![];
    for (i, input) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let name = input.file_name().unwrap().to_string_lossy();
        let update = |p: u32, msg: String| {
            let _ = tx.send(Event::Progress(
                ((i * 100 + p as usize) / count) as u32,
                format!("{} / {count}   •   {name}   •   %{p}   {msg}", i + 1),
            ));
        };
        update(0, "İnceleniyor…".into());
        let dir = s
            .folder
            .as_deref()
            .unwrap_or_else(|| input.parent().unwrap());
        let stem = input.file_stem().unwrap().to_string_lossy();
        let ext = FORMATS[s.format];
        let temp = dir.join(format!(".videokucult-{}-{i}", std::process::id()));
        if let Err(e) = fs::create_dir(&temp) {
            errors.push(format!("{name}: {e}"));
            continue;
        }
        let out = temp.join(format!("video.{ext}"));
        let result = run(&bin, input, &out, &s, &cancel, update).and_then(|_| {
            for n in 1..=9999 {
                let path = dir.join(format!("{stem}_VK{n}.{ext}"));
                match fs::hard_link(&out, &path) {
                    Ok(()) => return Ok(()),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(_) => {
                        let mut dest = match fs::File::create_new(&path) {
                            Ok(f) => f,
                            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                            Err(e) => return Err(e.to_string()),
                        };
                        return std::io::copy(
                            &mut fs::File::open(&out).map_err(|e| e.to_string())?,
                            &mut dest,
                        )
                        .map(|_| ())
                        .map_err(|e| e.to_string());
                    }
                }
            }
            Err("Boş dosya adı bulunamadı".into())
        });
        let _ = fs::remove_file(out);
        let _ = fs::remove_dir(temp);
        match result {
            Ok(()) => ok += 1,
            Err(e) => errors.push(format!("{name}: {e}")),
        }
    }
    let mut msg = format!("{ok} / {count} video kaydedildi.");
    if cancel.load(Ordering::Relaxed) {
        msg.push_str(" İşlem iptal edildi.");
    }
    if !errors.is_empty() {
        let summary = errors[0].lines().take(2).collect::<Vec<_>>().join("\n");
        msg.push_str(&format!("\n{summary}"));
        let log = std::env::temp_dir().join(format!("videokucult-{}.log", std::process::id()));
        if fs::write(&log, errors.join("\n")).is_ok() {
            msg.push_str(&format!("\nAyrıntılı kayıt: {}", log.display()));
        } else {
            msg.push_str(&format!("\n{}", errors.join("\n")));
        }
    }
    let _ = tx.send(Event::Done(msg));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_only_for_cpu_h264_startup_failure() {
        let failure = "libx264: Could not open encoder before EOF";
        for (device, codec, cancelled, message) in [
            (1, 0, false, failure),
            (0, 1, false, failure),
            (0, 0, true, failure),
            (0, 0, false, "Disk full"),
        ] {
            let s = Settings {
                device,
                codec,
                ..Default::default()
            };
            let result = with_retry(&s, Path::new(""), &AtomicBool::new(cancelled), |retry| {
                assert_eq!(retry, Mode::Normal);
                Err(message.into())
            });
            assert_eq!(result, Err(message.to_owned()));
        }
    }

    #[test]
    #[ignore = "requires dist/ffmpeg.exe"]
    fn real_h264_retry() {
        let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("dist/ffmpeg.exe");
        let dir = std::env::temp_dir().join(format!("vk-retry-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let out = dir.join("test.mp4");
        let s = Settings {
            quality: 2,
            audio: 2,
            ..Default::default()
        };
        let cancel = AtomicBool::new(false);
        let retried = std::cell::Cell::new(false);
        let result = with_retry(&s, &out, &cancel, |retry| {
            let mut c = command(&bin);
            c.args(["-f", "lavfi", "-i", "testsrc=size=321x181:duration=0.4"]);
            s.encode(&mut c, 0.4, retry == Mode::LowResource)?;
            if retry == Mode::Normal {
                c.args(["-preset", "deliberately-invalid"]);
            } else {
                retried.set(true);
                assert!(!out.exists());
            }
            execute(c, &out, 0.4, &cancel, &|_, _| {})
        });
        let decoded = command(&bin)
            .args(["-v", "error", "-xerror", "-i"])
            .arg(&out)
            .args(["-map", "0:v:0", "-f", "null", "-"])
            .output()
            .unwrap();
        let _ = fs::remove_file(&out);
        fs::remove_dir(dir).unwrap();
        result.unwrap();
        assert!(retried.get() && decoded.status.success());
    }

    #[test]
    #[ignore = "requires dist/ffmpeg.exe"]
    fn invalid_color_space_is_repaired_before_encoding() {
        let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("dist/ffmpeg.exe");
        let dir = std::env::temp_dir().join(format!("vk-color-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let input = dir.join("invalid.mp4");
        let out = dir.join("video.mp4");
        let generated = command(&bin)
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=320x180:duration=0.6",
                "-f",
                "lavfi",
                "-i",
                "sine=duration=0.6",
                "-c:a",
                "aac",
                "-c:v",
                "libx264",
                "-bsf:v",
                "h264_metadata=matrix_coefficients=3",
            ])
            .arg(&input)
            .status()
            .unwrap();
        assert!(generated.success());
        let original = fs::read(&input).unwrap();
        let s = Settings {
            quality: 2,
            audio: 2,
            ..Default::default()
        };
        let repaired = std::cell::Cell::new(false);
        let result = run(&bin, &input, &out, &s, &AtomicBool::new(false), |_, msg| {
            if msg.contains("Geçersiz renk") {
                repaired.set(true);
            }
        });
        let decoded = command(&bin)
            .args(["-v", "error", "-xerror", "-i"])
            .arg(&out)
            .args(["-map", "0:v:0", "-map", "0:a:0", "-f", "null", "-"])
            .output()
            .unwrap();
        assert_eq!(fs::read(&input).unwrap(), original);
        fs::remove_file(input).unwrap();
        let _ = fs::remove_file(out);
        fs::remove_dir(dir).unwrap();
        result.unwrap();
        assert!(repaired.get() && decoded.status.success());
    }

    #[test]
    #[ignore = "requires dist/ffmpeg.exe"]
    fn cpu_codecs_produce_playable_mp4() {
        let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join("dist/ffmpeg.exe");
        let dir = std::env::temp_dir().join(format!("vk-codecs-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let source = dir.join("source.mp4");
        assert!(
            command(&bin)
                .args([
                    "-v",
                    "error",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=size=640x360:duration=3",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=duration=3",
                    "-c:v",
                    "libx264",
                    "-c:a",
                    "aac"
                ])
                .arg(&source)
                .status()
                .unwrap()
                .success()
        );
        for (codec, name) in ["h264", "hevc", "av1"].iter().enumerate() {
            let s = Settings {
                codec,
                quality: 2,
                audio: 2,
                ..Default::default()
            };
            let out = dir.join(format!("{name}.mp4"));
            run(&bin, &source, &out, &s, &AtomicBool::new(false), |_, _| {}).unwrap();
            let check = command(&bin)
                .args(["-xerror", "-i"])
                .arg(&out)
                .args(["-map", "0:v:0", "-map", "0:a:0", "-f", "null", "-"])
                .output()
                .unwrap();
            let info = String::from_utf8_lossy(&check.stderr);
            assert!(
                check.status.success()
                    && info.contains(&format!("Video: {name} "))
                    && info.contains("Audio: aac"),
                "{info}"
            );
            println!("{name}: {} bytes", out.metadata().unwrap().len());
            fs::remove_file(out).unwrap();
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn read_duration() {
        assert_eq!(duration(" Duration: 01:02:03.50, start"), Some(3723.5));
        assert_eq!(duration("Duration: N/A,"), None);
    }
}
