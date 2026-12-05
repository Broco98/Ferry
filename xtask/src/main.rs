mod comments;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

fn main() -> ExitCode {
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [command] if command == "no-comments" => no_comments(),
        _ => {
            eprintln!("쓰는 법: cargo xtask no-comments");
            ExitCode::from(2)
        }
    }
}

fn no_comments() -> ExitCode {
    let root = repository_root();
    let files = match tracked_and_new_files(&root) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };

    let mut found = 0;
    for path in files {
        let Some(language) = comments::language_of(&path) else {
            continue;
        };
        let Ok(text) = fs::read_to_string(root.join(&path)) else {
            continue;
        };
        for offset in comments::find(language, &text) {
            let (line, column) = line_and_column(&text, offset);
            println!(
                "{path}:{line}:{column}: 주석 {}",
                first_line(&text[offset..])
            );
            found += 1;
        }
    }

    if found == 0 {
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "주석 {found}개. Ferry 코드에는 주석을 두지 않는다(docs/agents/checks.md를 본다)."
        );
        ExitCode::FAILURE
    }
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask는 저장소 루트 바로 아래에 있다")
        .to_path_buf()
}

fn tracked_and_new_files(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .map_err(|e| format!("git ls-files를 부르지 못했다: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files가 실패했다: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let mut files: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let column = text[line_start..offset].chars().count() + 1;
    (line, column)
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default().trim_end();
    let mut shown: String = line.chars().take(60).collect();
    if shown.len() < line.len() {
        shown.push('…');
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 위치는_한_줄_한_칸부터_센다() {
        let text = "fn a() {}\n  // 둘째 줄";
        assert_eq!(line_and_column(text, text.find("//").unwrap()), (2, 3));
    }

    #[test]
    fn 위치의_칸은_바이트가_아니라_글자로_센다() {
        let text = "let 이름 = 1; // 끝";
        assert_eq!(line_and_column(text, text.find("//").unwrap()), (1, 13));
    }

    #[test]
    fn 저장소_루트에는_워크스페이스_매니페스트가_있다() {
        assert!(repository_root().join("Cargo.toml").is_file());
        assert!(repository_root().join("server").is_dir());
    }

    #[test]
    fn 검사할_파일_목록에_이_파일이_들어_있다() {
        let files = tracked_and_new_files(&repository_root()).unwrap();
        assert!(files.iter().any(|path| path == "xtask/src/main.rs"));
        assert!(files.iter().all(|path| !path.starts_with("target/")));
    }
}
