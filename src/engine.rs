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
    fn encode(&self, c: &mut Command, seconds: f64) -> Result<()> {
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
            } else {
                c.args(["-preset", "fast"]);
            }
        }
        let audio = [128, 192, 0, 0][self.audio];
        if self.rate == 0 {
            let q = ([19, 23, 28][self.quality] + if self.codec == 2 { 8 } else { 0 }).to_string();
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
    let total = duration(&String::from_utf8_lossy(&probe.stderr)).unwrap_or(0.);
    let mut seconds = (total - s.start as f64).max(0.);
    let mut c = command(bin);
    if s.start > 0 {
        c.arg("-ss").arg(s.start.to_string());
    }
    c.arg("-i").arg(input);
    if s.length > 0 {
        seconds = if total > 0. {
            seconds.min(s.length as f64)
        } else {
            s.length as f64
        };
        c.arg("-t").arg(s.length.to_string());
    }
    if total > 0. && seconds <= 0. {
        return Err("Başlangıç video süresini aşıyor.".into());
    }
    s.encode(&mut c, seconds)?;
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
        msg.push_str(&format!("\n{}", errors[0]));
        let log = std::env::temp_dir().join(format!("videokucult-{}.log", std::process::id()));
        if fs::write(&log, errors.join("\n")).is_ok() {
            msg.push_str(&format!("\nKayıt: {}", log.display()));
        }
    }
    let _ = tx.send(Event::Done(msg));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_duration() {
        assert_eq!(duration(" Duration: 01:02:03.50, start"), Some(3723.5));
        assert_eq!(duration("Duration: N/A,"), None);
    }
}
