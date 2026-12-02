use std::env;
use std::process::Command;

fn php_config(flag: &str) -> String {
    let bin = env::var("PHP_CONFIG").unwrap_or_else(|_| "php-config".into());
    let out = Command::new(&bin)
        .arg(flag)
        .output()
        .unwrap_or_else(|e| panic!("failed to run: {bin}, {flag}, error: {e}"));
    assert!(out.status.success(), "{bin}, {flag} failed");
    String::from_utf8_lossy(&out.stdout).trim().into()
}

fn main() {
    println!("cargo:rerun-if-env-changed=PHP_CONFIG");
    println!("cargo:rerun-if-changed=c/vfs_hooks.c");

    let includes = php_config("--includes");
    let ldflags = php_config("--ldflags");
    let prefix = php_config("--prefix");

    let mut build = cc::Build::new();
    build.file("c/vfs_hooks.c").warnings(true);

    for inc in includes.split_whitespace() {
        if let Some(dir) = inc.strip_prefix("-I") {
            build.include(dir);
        }
    }
    build.compile("mini_vfs_hooks");
    println!("cargo:rustc-link-search=native={prefix}/lib");

    for flag in ldflags.split_whitespace() {
        if let Some(dir) = flag.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={dir}");
        }
    }

    println!("cargo:rustc-link-lib=php");
}
