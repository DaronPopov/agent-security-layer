#![forbid(unsafe_code)]

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const REVISION: &str = "3dced1795c8772836f65e3efbcabd1f52f3de022";

fn output(command: &mut Command) -> Vec<u8> {
    let result = command
        .output()
        .unwrap_or_else(|error| panic!("could not run {command:?}: {error}"));
    assert!(
        result.status.success(),
        "{command:?} failed ({}):\n{}",
        result.status,
        String::from_utf8_lossy(&result.stderr)
    );
    result.stdout
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_NATIVE_SHIRUDO").is_none() {
        return;
    }

    let target = env::var("TARGET").expect("Cargo target");
    assert!(
        target == "x86_64-unknown-linux-gnu" && env::var("HOST").as_deref() == Ok(&target),
        "native-shirudo requires a native x86_64-unknown-linux-gnu build"
    );
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory"));
    let upstream = root.join("foreign-repos/shirudo");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    for directory in ["native", "foreign-repos/shirudo"] {
        println!("cargo:rerun-if-changed={directory}");
    }
    verify_upstream(&upstream);
    let sources = [
        root.join("native/shirudo/attachment.c"),
        root.join("native/shirudo/artifact.c"),
        root.join("native/shirudo/condition.c"),
        root.join("native/shirudo/digest.c"),
        root.join("native/shirudo/guard.c"),
        upstream.join("util/identity.c"),
        root.join("native/shirudo/selector.c"),
        root.join("native/system/resource.c"),
        upstream.join("util/bpm_tree_overlap.c"),
        upstream.join("util/kernel_release.c"),
        upstream.join("util/upatch.c"),
        upstream.join("util/hex.c"),
        upstream.join("util/string.c"),
        upstream.join("util/malloc.c"),
    ];
    let mut objects = Vec::new();
    for source in sources {
        let object = out
            .join(source.file_name().expect("source file name"))
            .with_extension("o");
        let mut compiler = Command::new("cc");
        if source.ends_with("util/identity.c") {
            compiler.arg("-I").arg(upstream.join("vendor/libbpf"));
            compiler
                .arg("-I")
                .arg(upstream.join("vendor/libbpf/include/uapi"));
        }
        output(
            compiler
                .args([
                    "-std=gnu11",
                    "-O2",
                    "-Wall",
                    "-Wextra",
                    "-Werror",
                    "-fPIC",
                    "-fvisibility=hidden",
                    "-ffunction-sections",
                    "-fdata-sections",
                    "-fstack-protector-strong",
                    "-fno-strict-aliasing",
                    "-fno-strict-overflow",
                    "-funsigned-char",
                    "-D_FORTIFY_SOURCE=3",
                    "-D_GNU_SOURCE",
                    "-D_FILE_OFFSET_BITS=64",
                ])
                .arg("-I")
                .arg(&upstream)
                .arg("-I")
                .arg(upstream.join("include"))
                .arg("-c")
                .arg(source)
                .arg("-o")
                .arg(&object),
        );
        objects.push(object);
    }
    let archive = out.join("libasl_shirudo_native.a");
    let fresh = archive.with_extension("tmp");
    match std::fs::remove_file(&fresh) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("remove stale {}: {error}", fresh.display()),
    }
    output(Command::new("ar").arg("rcsD").arg(&fresh).args(&objects));
    std::fs::rename(&fresh, &archive).expect("publish native archive");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=asl_shirudo_native");
}

fn verify_upstream(upstream: &Path) {
    assert!(
        upstream.join(".git").exists(),
        "native-shirudo requires a pinned Git checkout at {}",
        upstream.display()
    );

    let git = || {
        let mut command = Command::new("git");
        command.arg("-C").arg(upstream);
        command
    };
    let top = output(git().args(["rev-parse", "--show-toplevel"]));
    let top = Path::new(
        std::str::from_utf8(&top)
            .expect("Git root encoding")
            .trim_end(),
    );
    assert_eq!(
        top,
        upstream.canonicalize().expect("canonical Shirudo path"),
        "native-shirudo requires an independent checkout at foreign-repos/shirudo"
    );
    let revision = output(git().args(["rev-parse", "HEAD"]));
    assert_eq!(
        std::str::from_utf8(&revision).expect("Git revision").trim(),
        REVISION,
        "unexpected Shirudo source revision"
    );
    let changes = output(git().args([
        "status",
        "--porcelain=v1",
        "--untracked-files=all",
        "--ignored",
    ]));
    assert!(
        changes.is_empty(),
        "Shirudo source checkout must be pristine:\n{}",
        String::from_utf8_lossy(&changes)
    );
}
