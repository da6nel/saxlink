// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! Windows: the program's icon and version inside saxlink.exe (windres, from the MSYS2 toolchain; WINDRES can
//! name another one). Nothing is done for Linux.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=packaging/windows/saxlink.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        // Platz für die neuen Pfade der Bibliotheken im Programmpaket (packaging/mac/app.py)
        println!("cargo:rustc-link-arg-bins=-Wl,-headerpad_max_install_names");
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let var = |n: &str| env::var(n).unwrap_or_default();
    let saida = PathBuf::from(var("OUT_DIR"));
    let ico = PathBuf::from(var("CARGO_MANIFEST_DIR")).join("packaging/windows/saxlink.ico");
    let ico = ico.to_string_lossy().replace('\\', "/");
    let (ma, mi, pa) = (var("CARGO_PKG_VERSION_MAJOR"), var("CARGO_PKG_VERSION_MINOR"), var("CARGO_PKG_VERSION_PATCH"));
    let versao = lib_versao(&var("CARGO_PKG_VERSION"));
    let rc = format!(
        r#"#pragma code_page(65001)
1 ICON "{ico}"
1 VERSIONINFO
FILEVERSION {ma},{mi},{pa},0
PRODUCTVERSION {ma},{mi},{pa},0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040704B0"
    BEGIN
      VALUE "CompanyName", "Daniel Gappel DA6NEL"
      VALUE "FileDescription", "SaxLink"
      VALUE "FileVersion", "{versao}"
      VALUE "InternalName", "saxlink"
      VALUE "LegalCopyright", "© 2026 Daniel Gappel DA6NEL, Octávio Filipe Pereira Gonçalves CT7BFV, KI6UIT · GPL-3.0-or-later"
      VALUE "OriginalFilename", "saxlink.exe"
      VALUE "ProductName", "SaxLink"
      VALUE "ProductVersion", "{versao}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x407, 1200
  END
END
"#
    );
    let rc_ficheiro = saida.join("saxlink.rc");
    let objecto = saida.join("saxlink-recursos.o");
    std::fs::write(&rc_ficheiro, rc).expect("writing saxlink.rc");
    let windres = env::var("WINDRES").unwrap_or_else(|_| "windres".into());
    let estado = Command::new(&windres)
        .args(["--codepage=65001", "-O", "coff", "-i"])
        .arg(&rc_ficheiro)
        .arg("-o")
        .arg(&objecto)
        .status()
        .unwrap_or_else(|e| panic!("{windres}: {e}"));
    assert!(estado.success(), "{windres} failed");
    println!("cargo:rustc-link-arg-bins={}", objecto.display());
}

/// "1.0.0-rc12" is shown "1.0.0~rc12", as in the program (src/lib.rs).
fn lib_versao(cargo: &str) -> String {
    cargo.replace("-rc", "~rc")
}
