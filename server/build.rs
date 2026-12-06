fn main() {
    rebuild_sqlx_migrate_when_migrations_change();
}

fn rebuild_sqlx_migrate_when_migrations_change() {
    println!("cargo:rerun-if-changed=migrations");
}
