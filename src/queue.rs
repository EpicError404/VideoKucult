use std::path::PathBuf;

pub fn add(queue: &mut Vec<PathBuf>, paths: Vec<PathBuf>) {
    for p in paths {
        if p.is_dir() {
            if let Ok(entries) = p.read_dir() {
                let mut files: Vec<_> = entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_file())
                    .collect();
                files.sort();
                add(queue, files);
            }
            continue;
        }
        let ext = p
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if p.is_file()
            && [
                "mp4", "mkv", "avi", "mov", "webm", "wmv", "m4v", "ts", "mts", "m2ts", "flv",
                "mpg", "mpeg", "3gp",
            ]
            .contains(&ext.as_str())
            && !queue.contains(&p)
        {
            queue.push(p)
        }
    }
}
