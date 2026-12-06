use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    rebuild_sqlx_migrate_when_migrations_change();
    embed_font_files();
}

fn rebuild_sqlx_migrate_when_migrations_change() {
    println!("cargo:rerun-if-changed=migrations");
}

fn embed_font_files() {
    println!("cargo:rerun-if-changed=fonts");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let fonts_dir = manifest_dir.join("fonts");
    let mut files = Vec::new();
    collect_files(&fonts_dir, &mut files);
    files.sort();

    let mut table = String::from("pub(crate) static FONT_FILES: &[(&str, &[u8])] = &[\n");
    for path in files {
        let served = path
            .strip_prefix(&fonts_dir)
            .expect("글꼴 폴더 안의 파일")
            .components()
            .map(|part| part.as_os_str().to_str().expect("글꼴 파일 이름은 UTF-8"))
            .collect::<Vec<_>>()
            .join("/");
        table.push_str(&format!(
            "    ({served:?}, include_bytes!({:?})),\n",
            path.display().to_string()
        ));
    }
    table.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("font_files.rs"), table).expect("글꼴 표를 쓴다");
}

fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("글꼴 폴더를 읽는다") {
        let path = entry.expect("글꼴 폴더 항목").path();
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}
