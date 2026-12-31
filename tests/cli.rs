//! # Command-line tests

use std::process::Command;

#[test]
fn version_flags_should_print_the_package_version() {
  let expected = format!("mdbook-yapp v{}\n", env!("CARGO_PKG_VERSION"));
  for flag in ["-V", "--version"] {
    let output = Command::new(env!("CARGO_BIN_EXE_mdbook-yapp")).arg(flag).output().unwrap();
    assert!(output.status.success(), "{flag} failed: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(expected.as_bytes(), output.stdout, "{flag}");
    assert!(output.stderr.is_empty(), "{flag} wrote to stderr");
  }
}
