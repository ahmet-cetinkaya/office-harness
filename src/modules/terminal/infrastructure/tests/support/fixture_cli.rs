// SPDX-License-Identifier: AGPL-3.0-or-later

//! A child program for the terminal tests. The first argument picks what it
//! does; every mode ends by itself after `WATCHDOG`, so a failed test leaves
//! no process behind.

use std::fmt::Write as _;
use std::io::{BufReader, Read, Write, stdin, stdout};
use std::process::{Command, Stdio, exit};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const WATCHDOG: Duration = Duration::from_secs(60);
const REPLY_TIMEOUT: Duration = Duration::from_secs(5);
const SPLIT_QUERY_GAP: Duration = Duration::from_millis(150);
const RELEASE_POLL: Duration = Duration::from_millis(10);
/// Far enough apart that each line is a separate visible output of a run
/// that shows work again after a quiet period (0050/FR-002).
const WORK_LINE_GAP: Duration = Duration::from_millis(120);
/// How often and how many times `idle-redraw` draws its prompt again.
const REDRAW_GAP: Duration = Duration::from_millis(50);
const REDRAWS: usize = 12;
/// A prompt drawn after a clear of the screen, as an idle `claude` draws it.
const CLEARING_PROMPT: &str = "\x1b[2J\x1b[H> ";
/// The same prompt drawn over itself from the top left, without a clear.
const IN_PLACE_PROMPT: &str = "\x1b[H> ";
/// How often the sign beside a question moves.
const SIGN_GAP: Duration = Duration::from_millis(20);
const SIZE_POLL: Duration = Duration::from_millis(50);
const USAGE_EXIT_CODE: i32 = 64;
/// How long `report-after-quiet` stays quiet before its report.
const QUIET_BEFORE_REPORT: Duration = Duration::from_millis(600);
/// How long `paced-reports` idles after its last report.
const IDLE_AFTER_REPORTS: Duration = Duration::from_millis(1500);
const TIMEOUT_EXIT_CODE: i32 = 2;

fn main() {
    thread::spawn(|| {
        thread::sleep(WATCHDOG);
        exit(TIMEOUT_EXIT_CODE);
    });
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let argument = |index: usize| arguments.get(index).map_or("", String::as_str);
    match argument(0) {
        "exit" => exit(number(argument(1))),
        "exit-on-file" => exit_on_file(argument(1), number(argument(2))),
        "pause-resume" => pause_resume(argument(1), argument(2)),
        "idle-redraw" => idle_redraw(CLEARING_PROMPT, argument(1), argument(2)),
        "idle-redraw-in-place" => idle_redraw(IN_PLACE_PROMPT, argument(1), argument(2)),
        "question" => question(argument(1), argument(2), argument(3)),
        "counter" => counter(number(argument(1)), number(argument(2))),
        "counter-on-file" => {
            wait_for_file(argument(1));
            counter(number(argument(2)), number(argument(3)));
        }
        "reports" => reports(number(argument(1)), argument(2)),
        "paced-reports" => paced_reports(number(argument(1)), number(argument(2))),
        "report-after-quiet" => report_after_quiet(),
        "keys" => keys(),
        "lines" => lines(),
        "progress" => progress(),
        "altscreen" => altscreen(),
        "size" => size(),
        "box" => draw_box_twice(),
        "query" => query(),
        "query-split" => query_split(),
        "sleep" => sleep_forever(),
        _ => exit(USAGE_EXIT_CODE),
    }
}

fn number<T: std::str::FromStr>(text: &str) -> T {
    text.parse().unwrap_or_else(|_| exit(USAGE_EXIT_CODE))
}

fn announce(text: &str) {
    let mut output = stdout().lock();
    // A closed terminal means the test is over.
    let _ = output
        .write_all(text.as_bytes())
        .and_then(|()| output.flush());
}

fn sleep_forever() -> ! {
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}

/// Raw mode makes every key reach this program unchanged, Ctrl+C included.
/// On Unix `stty` does it; on Windows `console-control` clears the line input
/// modes, which a pseudoconsole console starts with.
fn enter_raw_mode() {
    if cfg!(unix) {
        let _ = Command::new("stty")
            .args(["raw", "-echo"])
            .stdin(Stdio::inherit())
            .status();
    } else if let Err(text) = console_control::disable_line_input() {
        announce(&format!("RAW-ERROR:{text}\r\n"));
    }
}

/// Writes one line, stays silent until the file at `path` exists, and exits
/// with `code`. The test creates the file, so the silence lasts as long as
/// the test needs, whatever the scheduling.
fn exit_on_file(path: &str, code: i32) {
    announce("HELLO\n");
    wait_for_file(path);
    exit(code);
}

/// Returns once the test has created the file at `path`: the test, not a
/// timer, decides when the child goes on.
fn wait_for_file(path: &str) {
    while !std::path::Path::new(path).exists() {
        thread::sleep(RELEASE_POLL);
    }
}

/// Writes, stays quiet until the first file exists, writes six lines a
/// little apart, like a working CLI, stays quiet until the second file exists, and exits with code 0.
fn pause_resume(first_release: &str, second_release: &str) {
    announce("ONE\n");
    wait_for_file(first_release);
    // Six lines, so a slow reader that takes two in one read still sees a
    // run of three separate outputs.
    for line in ["TWO\n", "THREE\n", "FOUR\n", "FIVE\n", "SIX\n", "SEVEN\n"] {
        announce(line);
        thread::sleep(WORK_LINE_GAP);
    }
    wait_for_file(second_release);
}

/// Draws `prompt`, stays quiet until the first file exists, then only draws
/// it again, the way an idle CLI answers focus changes and pointer moves:
/// modes, cursor moves, a title, and the same text. Then it changes one hint
/// once and exits when the second file exists.
fn idle_redraw(prompt: &str, first_release: &str, second_release: &str) {
    announce(prompt);
    wait_for_file(first_release);
    for _ in 0..REDRAWS {
        announce("\x1b[?2004h\x1b[?1004h\x1b[?25l\x1b]0;agent\x07");
        announce(prompt);
        announce("\x1b[?25h");
        thread::sleep(REDRAW_GAP);
    }
    announce("\x1b[2;1Hhint");
    wait_for_file(second_release);
}

/// Shows a question until the first file exists, with a sign that moves
/// beside it when `sign` is `moving`, clears it, and exits when the second
/// file exists.
fn question(sign: &str, answer: &str, exit_release: &str) {
    announce("\x1b[2J\x1b[HOverwrite a.txt? [y/N]");
    let mut signs = ["|", "/", "-"].iter().cycle();
    while !std::path::Path::new(answer).exists() {
        if let ("moving", Some(sign)) = (sign, signs.next()) {
            announce(&format!("\x1b[2;1H{sign}"));
        }
        thread::sleep(SIGN_GAP);
    }
    announce("\x1b[2J\x1b[Hdone");
    wait_for_file(exit_release);
}

/// Draws a box of 40 columns, and draws its middle again over itself.
fn draw_box_twice() {
    let rule = "-".repeat(40);
    print!("{rule}\r\n> \r\n{rule}\x1b[1A\r> hello\x1b[1B\r\n");
}

fn counter(count: u32, delay_milliseconds: u64) {
    for line in 0..count {
        announce(&format!("L{line:03}.\n"));
        thread::sleep(Duration::from_millis(delay_milliseconds));
    }
    announce("DONE\n");
}

/// Prints `count` program status reports (`ESC ] 7501`) of one state in one
/// write, then a marker line.
fn reports(count: usize, state: &str) {
    announce(&format!("\x1b]7501;state={state}:app=pi\x1b\\").repeat(count));
    announce("REPORTED\n");
}

/// Prints a line, then `count` `working` reports, one every
/// `gap_milliseconds` (a run at work that draws nothing new), then a second
/// line, and idles long enough for the quiet period after it.
fn paced_reports(count: usize, gap_milliseconds: u64) {
    announce("WORKING\n");
    for _ in 0..count {
        thread::sleep(Duration::from_millis(gap_milliseconds));
        announce("\x1b]7501;state=working:app=pi\x1b\\");
    }
    announce("DONE\n");
    thread::sleep(IDLE_AFTER_REPORTS);
}

/// Prints a line, stays quiet past the quiet period, sends one `working`
/// report, and idles again: a run that hangs after a report without drawing.
fn report_after_quiet() {
    announce("WORKING\n");
    thread::sleep(QUIET_BEFORE_REPORT);
    announce("\x1b]7501;state=working:app=pi\x1b\\");
    thread::sleep(IDLE_AFTER_REPORTS);
}

fn keys() {
    enter_raw_mode();
    announce("READY\r\n");
    let mut byte = [0_u8; 1];
    while stdin().read(&mut byte).is_ok_and(|count| count == 1) {
        announce(&format!("KEY:{:02x}\r\n", byte[0]));
        if byte[0] == b'q' {
            break;
        }
    }
}

fn altscreen() {
    announce("\x1b[?1049h\x1b[2J\x1b[5;10HFULLSCREEN-MARKER");
    sleep_forever();
}

/// Prints one line per command byte and rings the bell on `b`. Tests drive
/// it through `write_input`, so one run serves several assertions.
fn lines() {
    enter_raw_mode();
    let mut byte = [0_u8; 1];
    while stdin().read(&mut byte).is_ok_and(|count| count == 1) {
        match byte[0] {
            // The bell byte goes out on its own write, so a read that ends
            // between it and the line break cannot lose it.
            b'b' => {
                announce("BELLED");
                announce("\x07");
                announce("\n");
            }
            other => announce(&format!("LINE:{other}\r\n")),
        }
    }
}

/// Redraws one row nine times, about 30 ms apart, then stays on the last one.
/// On a fast machine every redraw lands inside one report window; tests must
/// not rely on that, because a slow runner can spread them over several.
fn progress() {
    announce("PROGRESS:0%");
    for percent in 1..=9 {
        thread::sleep(Duration::from_millis(30));
        announce(&format!("\rPROGRESS:{percent}%"));
    }
    sleep_forever();
}

fn size() {
    let mut last = String::new();
    loop {
        let output = Command::new("stty")
            .arg("size")
            .stdin(Stdio::inherit())
            .output();
        if let Ok(output) = output {
            let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if text != last {
                announce(&format!("SIZE:{text}\n"));
                last = text;
            }
        }
        thread::sleep(SIZE_POLL);
    }
}

/// Reads input bytes on a thread, so the caller can wait with a timeout.
fn input_bytes() -> mpsc::Receiver<u8> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for byte in BufReader::new(stdin()).bytes().map_while(Result::ok) {
            if sender.send(byte).is_err() {
                break;
            }
        }
    });
    receiver
}

fn query() {
    enter_raw_mode();
    announce("READY\r\n");
    let input = input_bytes();
    announce("\x1b[6n");
    let mut reply = String::new();
    loop {
        match input.recv_timeout(REPLY_TIMEOUT) {
            Ok(byte) => {
                let _ = write!(reply, "{byte:02x}");
                if byte == b'R' {
                    break;
                }
            }
            Err(_) => exit(TIMEOUT_EXIT_CODE),
        }
    }
    announce(&format!("GOT:{reply}\r\n"));
}

/// Sends one cursor query in two writes and counts the answers that come back.
fn query_split() {
    enter_raw_mode();
    announce("READY\r\n");
    let input = input_bytes();
    announce("\x1b[6");
    thread::sleep(SPLIT_QUERY_GAP);
    announce("n");
    // A device status query after it is answered with ESC [ 0 n, in order,
    // so every cursor reply (ending in R) arrives before that n: the count
    // needs no time window.
    announce("\x1b[5n");
    let mut replies = 0;
    loop {
        match input.recv_timeout(REPLY_TIMEOUT) {
            Ok(b'R') => replies += 1,
            Ok(b'n') => break,
            Ok(_) => {}
            // No end marker: the count proves nothing, so the run fails.
            Err(_) => exit(TIMEOUT_EXIT_CODE),
        }
    }
    announce(&format!("REPLIES:{replies}\r\n"));
}
