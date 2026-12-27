// trs/src/main.rs
// Author: Echopraxium with the collaboration of Claude AI
// Version: 0.1.0

use std::{env, fs, path::{Path, PathBuf}, process::{exit, Command, Output}, time::Instant};
use trs::{compile, Compiled, Mode};

fn stop(msg: String) -> ! {
    eprintln!("{msg}");
    exit(2)
}

fn compiled(file: &str, mode: Mode) -> Compiled {
    let source = fs::read_to_string(file).unwrap_or_else(|e| stop(format!("{file}: {e}")));
    compile(&source, mode).unwrap_or_else(|e| stop(format!("{file}:{}:{}: error: {}", e.0, e.1, e.2)))
}

/// Compiles the generated Rust with cargo, and returns the executable.
fn build(file: &str, mode: Mode) -> PathBuf {
    let home = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = home.join("target").join("trs");
    let stem = Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or("program");
    let stem: String = stem.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let name = format!("trs_{stem}_{mode:?}").to_lowercase();
    let dir = out.join(&name);
    let rust = compiled(file, mode).rust;
    let write = |p: PathBuf, text: String| {
        // Unchanged files are left alone, so that cargo has nothing to do.
        if fs::read_to_string(&p).ok().as_ref() != Some(&text) {
            fs::write(&p, text).unwrap_or_else(|e| stop(format!("{}: {e}", p.display())));
        }
    };
    fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| stop(format!("{}: {e}", dir.display())));
    write(dir.join("Cargo.toml"), format!(
        "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[dependencies]\ntrs-rt = {{ path = '{}' }}\n[profile.release]\nlto = true\ncodegen-units = 1\n[workspace]\n",
        home.join("rt").display()));
    write(dir.join("src").join("main.rs"), rust);
    let ok = Command::new(env::var("CARGO").unwrap_or("cargo".into()))
        .args(["build", "-q", "--release", "--offline", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", out.join("build"))
        .status();
    if !ok.is_ok_and(|s| s.success()) {
        stop("the generated Rust does not compile: this is a bug in trs".into());
    }
    out.join("build").join("release").join(name + env::consts::EXE_SUFFIX)
}

fn output(exe: &Path) -> Output {
    Command::new(exe).output().unwrap_or_else(|e| stop(e.to_string()))
}

fn percent(part: u64, all: u64) -> f64 {
    if all == 0 { 0.0 } else { 100.0 * part as f64 / all as f64 }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (command, file) = match &args[..] {
        [c, f] => (c.as_str(), f),
        _ => stop("usage: trs run|check|emit|bench FILE.trs".into()),
    };
    match command {
        "emit" => print!("{}", compiled(file, Mode::Normal).rust),
        "check" => {
            let c = compiled(file, Mode::Normal);
            println!("ok: {} places access a private field, {} need a check", c.sites, c.checked);
        }
        "run" => {
            let status = Command::new(build(file, Mode::Normal)).status().unwrap_or_else(|e| stop(e.to_string()));
            exit(status.code().unwrap_or(1));
        }
        "bench" => {
            let c = compiled(file, Mode::Normal);
            println!("{file}");
            println!("  in the source   {:>12} accesses {:>12} checks   {:.0} % removed", c.sites, c.checked, 100.0 - percent(c.checked as u64, c.sites as u64));
            let counted = String::from_utf8_lossy(&output(&build(file, Mode::Count)).stdout).into_owned();
            let numbers = counted.lines().find_map(|l| l.strip_prefix("#count ")).unwrap_or("0 0");
            let mut n = numbers.split(' ').filter_map(|n| n.parse::<u64>().ok());
            let (accesses, checks) = (n.next().unwrap_or(0), n.next().unwrap_or(0));
            println!("  while running   {accesses:>12} accesses {checks:>12} checks   {:.0} % removed", 100.0 - percent(checks, accesses));
            let modes = [(Mode::CheckNone, "no check"), (Mode::CheckAll, "every access"), (Mode::Normal, "where needed")];
            let exes = modes.map(|(m, _)| build(file, m));
            let expected = output(&exes[0]).stdout;
            let mut times = [const { Vec::new() }; 3];
            for _ in 0..11 {
                for (k, exe) in exes.iter().enumerate() {
                    let t0 = Instant::now();
                    let got = output(exe).stdout;
                    times[k].push(t0.elapsed().as_secs_f64() * 1000.0);
                    if got != expected {
                        stop(format!("checking {} changes the output", modes[k].1));
                    }
                }
            }
            let medians = times.map(|mut t| { t.sort_by(f64::total_cmp); t[t.len() / 2] });
            for (k, (_, name)) in modes.iter().enumerate() {
                println!("  {name:<14} {:>9.1} ms   x{:.2}", medians[k], medians[k] / medians[0]);
            }
        }
        _ => stop(format!("unknown command {command}")),
    }
}
