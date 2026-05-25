use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const BACKUP_FILES: [&str; 3] = ["src/main.rs", "Cargo.toml", "Cargo.lock"];

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        return Err(usage());
    }

    match args[0].as_str() {
        "push" => {
            if args.len() != 2 {
                return Err("push requires one contest argument".to_string());
            }
            let key = ContestKey::parse(&args[1])?;
            cmd_push(&key).map_err(|e| format!("push failed: {e}"))
        }
        "pull" => {
            if args.len() != 2 {
                return Err("pull requires one contest argument".to_string());
            }
            let key = ContestKey::parse(&args[1])?;
            cmd_pull(&key).map_err(|e| format!("pull failed: {e}"))
        }
        "init" => {
            if args.len() != 1 {
                return Err("init does not take contest arguments".to_string());
            }
            cmd_init().map_err(|e| format!("init failed: {e}"))
        }
        _ => Err(usage()),
    }
}

fn usage() -> String {
    "usage: rstool [push|pull|init] [contest type]-[contest no]-[problem index]".to_string()
}

#[derive(Debug, Clone)]
struct ContestKey {
    contest_type: String,
    contest_no: u32,
    problem_index: String,
}

impl ContestKey {
    fn parse(value: &str) -> Result<Self, String> {
        let parts: Vec<&str> = value.split('-').collect();
        if parts.len() != 3 {
            return Err(format!(
                "invalid contest key '{value}'. expected format like ABC-042-A"
            ));
        }

        let contest_type = parts[0].to_ascii_uppercase();
        if contest_type != "ABC" {
            return Err(format!(
                "unsupported contest type '{contest_type}'. only ABC is supported"
            ));
        }

        let contest_no = parts[1]
            .parse::<u32>()
            .map_err(|_| format!("invalid contest number '{}'", parts[1]))?;
        if contest_no == 0 {
            return Err("contest number must be >= 1".to_string());
        }

        let problem_index = parts[2].to_ascii_uppercase();
        if problem_index.is_empty()
            || !problem_index
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Err(format!("invalid problem index '{}'", parts[2]));
        }

        Ok(Self {
            contest_type,
            contest_no,
            problem_index,
        })
    }

    fn canonical_name(&self) -> String {
        format!(
            "{}-{:03}-{}",
            self.contest_type, self.contest_no, self.problem_index
        )
    }

    fn backup_dir(&self) -> PathBuf {
        let hundred_start = ((self.contest_no - 1) / 100) * 100 + 1;
        let hundred_end = hundred_start + 99;
        let ten_start = ((self.contest_no - 1) / 10) * 10 + 1;
        let ten_end = ten_start + 9;

        Path::new(&self.contest_type)
            .join(format!("{:03}-{:03}", hundred_start, hundred_end))
            .join(format!("{:03}-{:03}", ten_start, ten_end))
            .join(self.canonical_name())
    }
}

fn cmd_push(key: &ContestKey) -> io::Result<()> {
    let backup_root = key.backup_dir();

    for rel in BACKUP_FILES {
        let src = Path::new(rel);
        if !src.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("source file not found: {}", src.display()),
            ));
        }
    }

    for rel in BACKUP_FILES {
        let src = Path::new(rel);
        let dst = backup_root.join(rel);
        move_path(src, &dst)?;
    }

    println!("pushed to {}", backup_root.display());
    Ok(())
}

fn cmd_pull(key: &ContestKey) -> io::Result<()> {
    let backup_root = key.backup_dir();

    for rel in BACKUP_FILES {
        let src = backup_root.join(rel);
        if !src.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("backup file not found: {}", src.display()),
            ));
        }
    }

    for rel in BACKUP_FILES {
        let src = backup_root.join(rel);
        let dst = Path::new(rel);
        copy_path(&src, dst)?;
    }

    println!("pulled from {}", backup_root.display());
    Ok(())
}

fn cmd_init() -> io::Result<()> {
    let src_dir = Path::new("src");
    if src_dir.exists() {
        fs::remove_dir_all(src_dir)?;
    }

    let target_dir = Path::new("target");
    if target_dir.exists() {
        fs::remove_dir_all(target_dir)?;
    }

    for entry in fs::read_dir(".")? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with("Cargo.") {
                fs::remove_file(path)?;
            }
        }
    }

    println!("initialized workspace for cargo init");
    Ok(())
}

fn move_path(src: &Path, dst: &Path) -> io::Result<()> {
    ensure_parent_dir(dst)?;
    remove_if_exists(dst)?;
    fs::rename(src, dst)
}

fn copy_path(src: &Path, dst: &Path) -> io::Result<()> {
    ensure_parent_dir(dst)?;
    remove_if_exists(dst)?;
    fs::copy(src, dst)?;
    Ok(())
}

fn ensure_parent_dir(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    if !path.exists() {
        return Ok(());
    }

    let meta = fs::metadata(path)?;
    if meta.is_file() {
        fs::remove_file(path)?;
    } else if meta.is_dir() {
        fs::remove_dir_all(path)?;
    }
    Ok(())
}
