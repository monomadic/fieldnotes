use std::{env, fs, io, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TARGET: &str = "aarch64-apple-ios";

fn run(cmd: &mut Command) -> Result<()> {
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!("{:?} exited with {status}", cmd.get_program()).into());
    }
    Ok(())
}

fn setting(key: &str) -> Result<String> {
    let output = Command::new("plutil")
        .args(["-extract", key, "raw", "ios/Info.plist"])
        .output()?;
    if !output.status.success() {
        return Err(format!("missing {key} in ios/Info.plist").into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

fn required(key: &str) -> Result<String> {
    env::var(key)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("set {key} first").into())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let device = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["ios", "build"] => None,
        ["ios", "run"] => Some((required("IOS_TEAM")?, required("IOS_UDID")?)),
        _ => return Err("usage: cargo xtask ios build | cargo xtask ios run".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    env::set_current_dir(root)?;
    let name = setting("CFBundleName")?;
    let bundle = setting("CFBundleIdentifier")?;
    let minimum = setting("MinimumOSVersion")?;
    let bin = env::var("IOS_BIN").unwrap_or_else(|_| name.clone());
    for value in [&name, &bin, &bundle] {
        if value.is_empty()
            || value.starts_with('.')
            || !value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
        {
            return Err(format!("invalid app, binary or bundle name: {value}").into());
        }
    }
    if device.is_some() && bundle.starts_with("com.example.") {
        return Err("replace the example bundle ID before signing".into());
    }
    let out = root.join("target/ios-xtask");
    let project = out.join("Signing.xcodeproj");
    let icon = out.join("Media.xcassets/AppIcon.appiconset");
    fs::create_dir_all(&project)?;
    fs::create_dir_all(&icon)?;
    fs::copy("ios/signing.pbxproj", project.join("project.pbxproj"))?;
    fs::copy("ios/Info.plist", out.join("Signing.plist"))?;
    fs::write(
        out.join("Media.xcassets/Contents.json"),
        r#"{"info":{"author":"xcode","version":1}}"#,
    )?;
    fs::write(
        icon.join("Contents.json"),
        r#"{"images":[{"filename":"Icon.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"xcode","version":1}}"#,
    )?;
    run(Command::new("sips")
        .args(["-z", "1024", "1024", "ios/Icon.png", "--out"])
        .arg(icon.join("Icon.png")))?;

    // Keep Cargo's app artifacts separate from the host xtask.
    let artifacts = out.join("cargo");
    run(Command::new(env!("CARGO"))
        .env("IPHONEOS_DEPLOYMENT_TARGET", &minimum)
        .args([
            "build",
            "--locked",
            "--release",
            "--target",
            TARGET,
            "--bin",
            &bin,
            "--target-dir",
        ])
        .arg(&artifacts))?;
    fs::copy(
        artifacts.join(TARGET).join("release").join(bin),
        out.join("RustBinary"),
    )?;

    let derived = out.join(if device.is_some() {
        "Signed"
    } else {
        "Unsigned"
    });
    let mut build = Command::new("xcodebuild");
    build
        .args(["-quiet", "-project"])
        .arg(project)
        .args([
            "-scheme",
            "RustApp",
            "-configuration",
            "Release",
            "-derivedDataPath",
        ])
        .arg(&derived)
        .arg(format!("PRODUCT_NAME={name}"))
        .arg(format!("PRODUCT_BUNDLE_IDENTIFIER={bundle}"))
        .arg(format!("IPHONEOS_DEPLOYMENT_TARGET={minimum}"));
    if let Some((team, id)) = &device {
        build
            .arg("-destination")
            .arg(format!("id={id}"))
            .arg(format!("DEVELOPMENT_TEAM={team}"))
            .args([
                "-allowProvisioningUpdates",
                "-allowProvisioningDeviceRegistration",
            ]);
    } else {
        build.args([
            "-destination",
            "generic/platform=iOS",
            "CODE_SIGNING_ALLOWED=NO",
        ]);
    }
    run(build.arg("build"))?;
    let app = derived
        .join("Build/Products/Release-iphoneos")
        .join(format!("{name}.app"));
    if !app.join(&name).is_file() || !app.join("Assets.car").is_file() {
        return Err(io::Error::other("missing executable or compiled assets").into());
    }
    println!("{}", app.display());
    if let Some((_, id)) = device {
        run(Command::new("codesign")
            .args(["--verify", "--strict"])
            .arg(&app))?;
        run(Command::new("xcrun")
            .args(["devicectl", "device", "install", "app", "--device", &id])
            .arg(app))?;
        run(Command::new("xcrun").args([
            "devicectl",
            "device",
            "process",
            "launch",
            "--device",
            &id,
            "--terminate-existing",
            &bundle,
        ]))?;
    }
    Ok(())
}
