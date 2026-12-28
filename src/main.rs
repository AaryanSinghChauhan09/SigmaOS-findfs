// SPDX-License-Identifier: GPL-3.0-or-later
//! findfs — find a filesystem by label or UUID.
//! Port of util-linux `misc-utils/findfs.c`.

#![forbid(unsafe_code)]

use sigmaos_findfs::evaluate_tag;
use std::env;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<String> = OnceLock::new();
static PROG: OnceLock<String> = OnceLock::new();

fn argv0_raw() -> &'static str {
    ARGV0.get().map(String::as_str).unwrap_or("findfs")
}
fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("findfs")
}

const USAGE: &str = "\
\nUsage:
 findfs [options] {LABEL,UUID,PARTUUID,PARTLABEL}=<value>

Find a filesystem by label or UUID.

Options:
 -h, --help     display this help
 -V, --version  display version

For more details see findfs(8).
";

fn usage() -> ! {
    print!("{USAGE}");
    let _ = std::io::stdout().flush();
    exit(0);
}

fn version() -> ! {
    println!("findfs from util-linux 2.41.3");
    exit(0);
}

/// util-linux `errtryhelp`: Try-help line only, no prog prefix.
fn tryhelp(rc: i32) -> ! {
    eprintln!("Try '{} --help' for more information.", prog());
    exit(rc);
}

fn main() {
    let args_os: Vec<Vec<u8>> = env::args_os()
        .map(|a| a.as_os_str().as_bytes().to_vec())
        .collect();
    if !args_os.is_empty() {
        let _ = ARGV0.set(String::from_utf8_lossy(&args_os[0]).into_owned());
        let base = args_os[0]
            .iter()
            .rposition(|&b| b == b'/')
            .map(|i| &args_os[0][i + 1..])
            .unwrap_or(&args_os[0]);
        let _ = PROG.set(String::from_utf8_lossy(base).into_owned());
    }

    let argc = args_os.len();

    // `if (argc != 2)` — checked *before* getopt.
    if argc != 2 {
        eprintln!("{}: bad usage", prog());
        tryhelp(2);
    }

    // getopt_long "Vh" — argv[1] is the only possible option/operand.
    let arg = &args_os[1];
    if arg == b"--" {
        // end-of-options marker; argv[1] still evaluated verbatim
    } else if arg.starts_with(b"--") {
        let body = &arg[2..];
        let (name, eq) = match body.iter().position(|&b| b == b'=') {
            Some(p) => (&body[..p], Some(&body[p + 1..])),
            None => (body, None),
        };
        let name_s = String::from_utf8_lossy(name).into_owned();
        // longopts table order: version first, then help (matters for
        // ambiguity diagnostics).
        const LONGS: &[(&str, u8)] = &[("version", b'V'), ("help", b'h')];
        let exact = LONGS.iter().position(|(n, _)| *n == name_s);
        let matches: Vec<usize> = match exact {
            Some(e) => vec![e],
            None => LONGS
                .iter()
                .enumerate()
                .filter(|(_, (n, _))| n.starts_with(name_s.as_str()))
                .map(|(i, _)| i)
                .collect(),
        };
        if matches.len() != 1 {
            let body_s = String::from_utf8_lossy(body).into_owned();
            if matches.is_empty() {
                eprintln!("{}: unrecognized option '--{}'", argv0_raw(), body_s);
            } else {
                let list: Vec<String> = matches
                    .iter()
                    .map(|&j| format!("'--{}'", LONGS[j].0))
                    .collect();
                eprintln!(
                    "{}: option '--{}' is ambiguous; possibilities: {}",
                    argv0_raw(),
                    body_s,
                    list.join(" ")
                );
            }
            tryhelp(2);
        }
        if eq.is_some() {
            eprintln!(
                "{}: option '--{}' doesn't allow an argument",
                argv0_raw(),
                LONGS[matches[0]].0
            );
            tryhelp(2);
        }
        match LONGS[matches[0]].1 {
            b'h' => usage(),
            b'V' => version(),
            _ => unreachable!(),
        }
    } else if arg.len() > 1 && arg[0] == b'-' {
        // short option: every outcome exits, so only the first
        // cluster character is ever examined (matches getopt order).
        match arg[1] {
            b'V' => version(),
            b'h' => usage(),
            c => {
                eprintln!("{}: invalid option -- '{}'", argv0_raw(), c as char);
                tryhelp(2);
            }
        }
    }
    // any other argv[1] (including "-" and operands) falls through to
    // blkid_evaluate_tag(argv[1], NULL, NULL)

    let dev = evaluate_tag(&args_os[1]);
    match dev {
        Some(d) => {
            println!("{d}");
        }
        None => {
            let s = String::from_utf8_lossy(&args_os[1]).into_owned();
            eprintln!("{}: unable to resolve '{}'", prog(), s);
            exit(1);
        }
    }
}
