// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI integration tests for sigmaos-findfs.

use std::process::Command;

fn ff(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-findfs"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}
fn stdout(o: &std::process::Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn version_string() {
    let o = ff(&["--version"]);
    assert!(o.status.success());
    assert_eq!(stdout(&o), "findfs from util-linux 2.41.3\n");
}

#[test]
fn help_exits_zero() {
    let o = ff(&["--help"]);
    assert!(o.status.success());
    assert!(stdout(&o).contains("Find a filesystem"));
}

#[test]
fn bad_usage_needs_two_args() {
    for args in [&[][..], &["a", "b"][..]] {
        let o = ff(args);
        assert_eq!(o.status.code(), Some(2));
        let e = stderr(&o);
        assert!(e.contains("bad usage"), "{e}");
        assert!(e.contains("Try 'sigmaos-findfs --help'"), "{e}");
    }
}

#[test]
fn invalid_option_rc2() {
    let o = ff(&["-x"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("invalid option -- 'x'"));
}

#[test]
fn unresolvable_rc1() {
    let o = ff(&["LABEL=no-such-label-xyz"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(
        stderr(&o),
        "sigmaos-findfs: unable to resolve 'LABEL=no-such-label-xyz'\n"
    );
}

#[test]
fn plain_token_echoed() {
    for tok in ["/dev/null", "8:1", "-", "--", "foo"] {
        let o = ff(&[tok]);
        assert!(o.status.success(), "{tok}");
        assert_eq!(stdout(&o), format!("{tok}\n"));
    }
}

#[test]
fn getopt_errors_rc2() {
    let o = ff(&["--bogus"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("unrecognized option '--bogus'"));
    let o = ff(&["--=x"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(stderr(&o).contains("is ambiguous"));
    assert!(stderr(&o).contains("'--version' '--help'"));
}
