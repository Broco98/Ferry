// migration 파일만 더해도 `sqlx::migrate!()`가 다시 읽게 한다.
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
