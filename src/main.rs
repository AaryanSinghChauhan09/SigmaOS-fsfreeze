// SPDX-License-Identifier: GPL-3.0-or-later
//! fsfreeze — suspend access to a filesystem.
//! Port of util-linux `sys-utils/fsfreeze.c` (v2.41.3).

#![forbid(unsafe_code)]

use sigmaos_fsfreeze as fz;
use std::collections::HashSet;
use std::env;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<String> = OnceLock::new();
static PROG: OnceLock<String> = OnceLock::new();

fn argv0_raw() -> &'static str {
    ARGV0.get().map(String::as_str).unwrap_or("fsfreeze")
}
fn prog() -> &'static str {
    PROG.get().map(String::as_str).unwrap_or("fsfreeze")
}

const USAGE: &str = "\nUsage:\n fsfreeze [options] <mountpoint>\n\nSuspend access to a filesystem.\n\nOptions:\n -f, --freeze      freeze the filesystem\n -u, --unfreeze    unfreeze the filesystem\n\n -h, --help        display this help\n -V, --version     display version\n\nFor more details see fsfreeze(8).\n";

const VERSION: &str = "fsfreeze from util-linux 2.41.3\n";

fn usage() -> ! {
    fz::fputs_stdout(USAGE);
    fz::close_stdout_or_exit(0);
}

fn version() -> ! {
    fz::fputs_stdout(VERSION);
    fz::close_stdout_or_exit(0);
}

/// `errtryhelp`: diagnostic + Try-line then exit 1.
fn gopt_err(msg: &str) -> ! {
    fz::stderr_write(&format!("{}: {}\n", argv0_raw(), msg));
    fz::stderr_write(&format!("Try '{} --help' for more information.\n", prog()));
    exit(1);
}

/// Long option table in declaration order.
const LONGOPTS: &[(&str, u8)] = &[
    ("help", b'h'),
    ("freeze", b'f'),
    ("unfreeze", b'u'),
    ("version", b'V'),
];

/// Exclusivity groups (`ul_excl_t excl[]`): {f,u} in ASCII order.
const EXCL_GROUPS: &[&[u8]] = &[b"fu"];

fn long_name(c: u8) -> &'static str {
    match c {
        b'h' => "help",
        b'f' => "freeze",
        b'u' => "unfreeze",
        b'V' => "version",
        _ => "?",
    }
}

/// `err_exclusive_options` equivalent: on conflict prints
/// `mutually exclusive arguments: --a --b` (all group members, in
/// group order) and exits 1.
fn check_excl(c: u8, seen: &mut HashSet<u8>) {
    for group in EXCL_GROUPS {
        if !group.contains(&c) {
            continue;
        }
        for &m in *group {
            if m != c && seen.contains(&m) {
                let names: Vec<String> = group
                    .iter()
                    .map(|&x| format!("--{}", long_name(x)))
                    .collect();
                fz::errx(
                    1,
                    &format!("mutually exclusive arguments: {}", names.join(" ")),
                );
            }
        }
    }
    seen.insert(c);
}

struct Opts {
    action: fz::Action,
    operands: Vec<Vec<u8>>,
}

/// Handle one resolved option char (post-exclusivity).
fn apply_flag(o: &mut Opts, c: u8) {
    match c {
        b'f' => o.action = fz::Action::Freeze,
        b'u' => o.action = fz::Action::Unfreeze,
        b'h' => usage(),
        b'V' => version(),
        _ => unreachable!(),
    }
}

/// `getopt_long("hfuV")` emulation — permuting; `--` ends options;
/// operands keep relative order; `POSIXLY_CORRECT` stops at the first
/// non-option.  Option chars that take no argument only.
fn getopt(args: &[Vec<u8>]) -> Opts {
    let mut o = Opts {
        action: fz::Action::Noop,
        operands: Vec::new(),
    };
    let mut seen: HashSet<u8> = HashSet::new();
    let posix = env::var_os("POSIXLY_CORRECT").is_some();
    let mut i = 0usize;
    let mut boundary = false;
    while i < args.len() {
        let a = &args[i];
        if boundary {
            o.operands.push(a.clone());
            i += 1;
            continue;
        }
        let b = a.as_slice();
        if b == b"--" {
            boundary = true;
            i += 1;
            continue;
        }
        if b.len() <= 1 || b[0] != b'-' {
            if posix {
                o.operands.extend_from_slice(&args[i..]);
                break;
            }
            o.operands.push(a.clone());
            i += 1;
            continue;
        }
        if b[1] == b'-' {
            // long option
            let body = &b[2..];
            let eq = body.iter().position(|&c| c == b'=');
            let (name, attached) = match eq {
                Some(p) => (&body[..p], true),
                None => (body, false),
            };
            let mut cands: Vec<&'static str> = Vec::new();
            for (lname, _) in LONGOPTS {
                if lname.as_bytes().starts_with(name) {
                    cands.push(*lname);
                }
            }
            let elem_str = String::from_utf8_lossy(b);
            let chosen = if cands.len() == 1 {
                cands[0]
            } else if cands.iter().any(|l| l.as_bytes() == name) {
                *cands.iter().find(|l| l.as_bytes() == name).unwrap()
            } else if cands.is_empty() {
                gopt_err(&format!("unrecognized option '{elem_str}'"));
            } else {
                let list: String = cands.iter().map(|c| format!(" '--{c}'")).collect();
                gopt_err(&format!(
                    "option '{elem_str}' is ambiguous; possibilities:{list}"
                ));
            };
            let (_, ch) = *LONGOPTS.iter().find(|(l, _)| *l == chosen).unwrap();
            if attached {
                gopt_err(&format!("option '--{chosen}' doesn't allow an argument"));
            }
            check_excl(ch, &mut seen);
            apply_flag(&mut o, ch);
            i += 1;
            continue;
        }
        // short cluster — each char resolved in order; excl check
        // runs before the switch for every option (as in C).
        let mut j = 1usize;
        while j < b.len() {
            let c = b[j];
            match c {
                b'h' | b'f' | b'u' | b'V' => {
                    check_excl(c, &mut seen);
                    apply_flag(&mut o, c);
                }
                _ => {
                    let mut bytes = format!("{}: invalid option -- '", argv0_raw()).into_bytes();
                    bytes.push(c);
                    bytes.extend_from_slice(b"'\n");
                    fz::stderr_write_bytes(&bytes);
                    fz::stderr_write(&format!("Try '{} --help' for more information.\n", prog()));
                    exit(1);
                }
            }
            j += 1;
        }
        i += 1;
    }
    o
}

fn main() {
    let raw0 = env::args_os()
        .next()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "fsfreeze".to_string());
    let _ = ARGV0.set(raw0);
    let base = std::path::Path::new(argv0_raw())
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "fsfreeze".to_string());
    let _ = PROG.set(base);
    fz::set_prog(prog());

    let args: Vec<Vec<u8>> = env::args_os()
        .skip(1)
        .map(|a| a.as_bytes().to_vec())
        .collect();
    let o = getopt(&args);

    // Post-parse validation in C order.
    if o.action == fz::Action::Noop {
        fz::errx(1, "neither --freeze or --unfreeze specified");
    }
    if o.operands.is_empty() {
        fz::errx(1, "no filename specified");
    }
    let path = o.operands[0].clone();
    if o.operands.len() > 1 {
        fz::errtryhelp(1, "unexpected number of arguments");
    }

    let rc = fz::run(&path, o.action);
    fz::close_stdout_or_exit(rc);
}
