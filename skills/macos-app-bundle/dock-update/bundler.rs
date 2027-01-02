// Optional replacement for the template's tools/app/src/main.rs.
use std::{env, os::unix::process::CommandExt, path::Path, process::Command};

#[path = "../../../src/updates.rs"]
mod updates;

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let [flag, app] = &args[..] {
        if flag == "--dock-tile" {
            if let Err(error) = updates::UPDATES.add_dock_tile(Path::new(app)) {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
            return;
        }
    }
    let error = Command::new("/bin/zsh")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .env("BUNDLER", env::current_exe().expect("bundler path"))
        .arg("tools/app/package.zsh")
        .args(args)
        .exec();
    eprintln!("cargo bundle: {error}");
    std::process::exit(1);
}
