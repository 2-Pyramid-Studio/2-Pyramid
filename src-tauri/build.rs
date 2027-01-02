fn main() {
    let attrs = tauri_build::Attributes::new();
    let profile = std::env::var("PROFILE").unwrap_or_default();

    // ── Inject BUILD_NUMBER for compile-time version stamping ────────
    // In release builds the build number is auto-incremented from a
    // starting value of `BUILD_START` (see below) and persisted to the
    // repo-root `BUILD` file. In dev builds we just read it for display
    // without mutating it.
    let build_number = inject_build_number(&profile);
    println!("cargo:rerun-if-changed=../BUILD");
    println!("cargo:rerun-if-env-changed=2PYR_BUILD_NUMBER");

    if profile == "release" {
        tauri_build::try_build(attrs).expect("failed to run tauri-build");
    } else {
        if let Err(e) = tauri_build::try_build(attrs) {
            println!("cargo:warning=tauri-build partial (dev profile): {e}");
            // Embed Windows manifest for comctl32 v6 activation and DPI awareness
            embed_windows_manifest();
        }
    }

    // Touch the chosen number into the build output so CI logs show it.
    println!("cargo:warning=2-Pyramid build number: {}", build_number);

    // ALWAYS inject BUILD_NUMBER, regardless of profile. The crate
    // reads it via `env!("BUILD_NUMBER")` so it must be set at compile
    // time. Release builds use the auto-bumped value; debug builds use
    // the `dev.N` form (which also surfaces a useful marker in the UI).
    println!("cargo:rustc-env=BUILD_NUMBER={}", build_number);
}

/// First build number to use when the repo-root `BUILD` file is
/// missing or contains a value below this floor. Chosen so it leaves
/// plenty of headroom for hotfix builds while still being clearly
/// distinguishable from any legacy 1.x builds.
const BUILD_START: u64 = 20000;

/// Reads the repo-root `BUILD` file and decides what value to expose
/// to the crate as `BUILD_NUMBER`.
///
/// BUILD 是 `tools/versioning.py` 从 version.json + VARIANT + ORIGIN 派生的只读标识。
/// 构建脚本不再递增或改写仓库里的 BUILD；`build_release.py` 用
/// `2PYR_BUILD_NUMBER` 显式注入本次产物的规范 BUILD（Direct / Store、Actions / Local）。
///
fn inject_build_number(profile: &str) -> String {
    if let Ok(injected) = std::env::var("2PYR_BUILD_NUMBER") {
        let injected = injected.trim();
        if !injected.is_empty() && injected.bytes().all(|b| b.is_ascii_digit()) {
            return injected.to_string();
        }
        println!("cargo:warning=ignoring invalid 2PYR_BUILD_NUMBER: {}", injected);
    }

    // CARGO_MANIFEST_DIR points at src-tauri/, so the BUILD file is one level up.
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let build_file = std::path::Path::new(&manifest_dir).join("..").join("BUILD");

    let current = read_build_number(&build_file);

    if profile == "release" {
        current
            .filter(|v| *v >= BUILD_START)
            .unwrap_or(BUILD_START)
            .to_string()
    } else {
        // Dev: just read, prefix with "dev." for the UI to display.
        match current {
            Some(v) => format!("dev.{}", v),
            None => "dev".to_string(),
        }
    }
}

// (the `value` computed by `inject_build_number` is captured into
//  `BUILD_NUMBER` for the crate via the `cargo:rustc-env` line emitted
//  at the bottom of this file.)

/// Read the BUILD file and return its value if it is a non-empty
/// integer. Returns `None` for missing / empty / malformed files.
fn read_build_number(path: &std::path::Path) -> Option<u64> {
    let raw = std::fs::read_to_string(path).ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<u64>().ok()
}

#[cfg(target_os = "windows")]
fn embed_windows_manifest() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let manifest_path = std::path::Path::new(&out_dir).join("app.manifest");

    let manifest = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
      <supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
    </application>
  </compatibility>
</assembly>"#;

    std::fs::write(&manifest_path, manifest).expect("failed to write manifest");
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
        manifest_path.display()
    );
}

#[cfg(not(target_os = "windows"))]
fn embed_windows_manifest() {}
