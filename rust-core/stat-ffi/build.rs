use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=GIT_SHA");
    let git_sha = env::var("GIT_SHA").ok().or_else(|| {
        let output = Command::new("git").args(["rev-parse", "HEAD"]).output().ok()?;
        if !output.status.success() {
            return None;
        }
        let value = String::from_utf8(output.stdout).ok()?;
        let value = value.trim();
        (!value.is_empty()).then(|| value.to_owned())
    });
    println!("cargo:rustc-env=GIT_SHA={}", git_sha.as_deref().unwrap_or("unknown"));
}
