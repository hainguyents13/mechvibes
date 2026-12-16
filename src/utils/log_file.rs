//! A copy of the log on disk, one file per run, for when the window cannot
//! show the Debug section.
//!
//! # Why this exists
//!
//! The in-RAM buffer (`log_buffer`) is only readable from Settings > Debug.
//! When the window opens white, which is exactly when a log is needed, there
//! is no Settings to open. So every line the buffer receives is also written
//! to `logs/last-run.log` in the app's data folder, and the previous runs are
//! kept next to it as `last-run.1.log`, `last-run.2.log`.
//!
//! # Rules this module keeps
//!
//! - **The logging path never waits on the disk.** [`send`] only hands the
//!   line to a channel; a writer thread does the I/O and flushes after each
//!   burst, so a line is on disk even if the app is killed right after.
//! - **Size-capped.** A run writes at most [`MAX_BYTES`]; past that the file
//!   says so once and stops growing. Verbose logging can produce a line per
//!   keystroke, and a week-long session must not fill the disk.
//! - **The account name is masked** the same way an export masks it, because
//!   this file is meant to be attached to a bug report as is.
//! - **Only the copy that owns the window writes.** `main` starts this after
//!   the single-instance lock is held, so a second launch that only raises the
//!   running window does not rotate away the log of the copy still running.

use std::fs::File;
use std::io::{ self, Write };
use std::path::{ Path, PathBuf };
use std::sync::mpsc::{ self, Receiver, Sender };
use std::sync::OnceLock;

/// The file the current run writes.
pub const FILE_NAME: &str = "last-run.log";

/// How many runs are kept, the current one included.
pub const KEPT_RUNS: usize = 3;

/// The most one run writes. About 15,000 lines at a typical line length, far
/// more than a startup and a reproduction need.
pub const MAX_BYTES: u64 = 2 * 1024 * 1024;

/// Where the writer thread receives lines. Set once, by [`start`].
static SENDER: OnceLock<Sender<String>> = OnceLock::new();

/// The folder the files are written to, once [`start`] succeeded.
static DIR: OnceLock<PathBuf> = OnceLock::new();

/// The file of the run `age` runs ago: 0 is the current run.
pub fn run_file(dir: &Path, age: usize) -> PathBuf {
    if age == 0 {
        dir.join(FILE_NAME)
    } else {
        dir.join(format!("last-run.{age}.log"))
    }
}

/// Shifts every kept run one place older and drops the oldest, so the current
/// run starts with a fresh file. Missing files are skipped: the first runs
/// after an install have fewer than `keep` files.
pub fn rotate(dir: &Path, keep: usize) -> io::Result<()> {
    if keep == 0 {
        return Ok(());
    }
    let oldest = run_file(dir, keep - 1);
    if oldest.exists() {
        std::fs::remove_file(&oldest)?;
    }
    for age in (0..keep - 1).rev() {
        let from = run_file(dir, age);
        if from.exists() {
            std::fs::rename(&from, run_file(dir, age + 1))?;
        }
    }
    Ok(())
}

/// Writes lines until the cap, then a single note saying the rest was left
/// out.
pub struct CappedWriter<W: Write> {
    inner: W,
    written: u64,
    cap: u64,
    full: bool,
}

impl<W: Write> CappedWriter<W> {
    pub fn new(inner: W, cap: u64) -> Self {
        Self { inner, written: 0, cap, full: false }
    }

    /// Writes one line and its newline, unless the cap is reached.
    pub fn write_line(&mut self, line: &str) -> io::Result<()> {
        if self.full {
            return Ok(());
        }
        let size = (line.len() as u64) + 1;
        if self.written + size > self.cap {
            self.full = true;
            return writeln!(
                self.inner,
                "[log file reached {} KB, later lines are only in Settings > Debug]",
                self.cap / 1024
            );
        }
        self.written += size;
        writeln!(self.inner, "{line}")
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }

    #[cfg(test)]
    fn into_inner(self) -> W {
        self.inner
    }
}

/// The folder the log files are in, once the file log is running.
pub fn dir() -> Option<&'static Path> {
    DIR.get().map(PathBuf::as_path)
}

/// Rotates the old runs, opens this run's file and starts the writer thread.
///
/// Lines logged before this call are already in the in-RAM buffer, so they
/// are copied in first and the file covers the whole run. A failure here is
/// reported in the buffer and the app carries on without a file: a log is
/// never a reason not to start.
pub fn start(dir: &Path) {
    if SENDER.get().is_some() {
        return;
    }
    let file = std::fs
        ::create_dir_all(dir)
        .and_then(|()| rotate(dir, KEPT_RUNS))
        .and_then(|()| File::create(run_file(dir, 0)));
    let file = match file {
        Ok(file) => file,
        Err(e) => {
            crate::utils::log_buffer::push(
                &format!("⚠️ Could not write the log file in {}: {}", dir.display(), e)
            );
            return;
        }
    };

    let mut writer = CappedWriter::new(io::BufWriter::new(file), MAX_BYTES);
    let earlier = crate::utils::log_buffer::snapshot();
    let (tx, rx) = mpsc::channel();
    if SENDER.set(tx).is_err() {
        return;
    }
    let _ = DIR.set(dir.to_path_buf());

    let spawned = std::thread::Builder::new().name("log-file".into()).spawn(move || {
        let header = crate::utils::log_buffer::export_header();
        for line in header.lines().chain(earlier.iter().map(String::as_str)) {
            let _ = writer.write_line(&crate::utils::log_buffer::mask_user_paths(line));
        }
        let _ = writer.flush();
        write_until_closed(&mut writer, rx);
    });
    if let Err(e) = spawned {
        crate::utils::log_buffer::push(&format!("⚠️ Could not start the log file writer: {}", e));
    }
}

/// Writes every line that arrives, flushing whenever the channel runs dry, so
/// a burst costs one flush and a quiet app has everything on disk.
fn write_until_closed<W: Write>(writer: &mut CappedWriter<W>, rx: Receiver<String>) {
    while let Ok(line) = rx.recv() {
        let _ = writer.write_line(&crate::utils::log_buffer::mask_user_paths(&line));
        while let Ok(more) = rx.try_recv() {
            let _ = writer.write_line(&crate::utils::log_buffer::mask_user_paths(&more));
        }
        let _ = writer.flush();
    }
}

/// Hands a finished, timestamped line to the writer. Does nothing before
/// [`start`] or when the file could not be opened.
pub fn send(line: &str) {
    if let Some(tx) = SENDER.get() {
        let _ = tx.send(line.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty folder under the temp dir for one test.
    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env
            ::temp_dir()
            .join(format!("mechvibes-log-file-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn rotation_keeps_the_newest_runs_and_drops_the_oldest() {
        let dir = scratch_dir("rotate");
        for run in 1..=5 {
            rotate(&dir, KEPT_RUNS).unwrap();
            std::fs::write(run_file(&dir, 0), format!("run {run}")).unwrap();
        }

        assert_eq!(read(&run_file(&dir, 0)), "run 5");
        assert_eq!(read(&run_file(&dir, 1)), "run 4");
        assert_eq!(read(&run_file(&dir, 2)), "run 3");
        assert!(!run_file(&dir, 3).exists(), "only {KEPT_RUNS} runs are kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rotation_with_no_earlier_runs_does_nothing() {
        let dir = scratch_dir("rotate-empty");
        rotate(&dir, KEPT_RUNS).unwrap();
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_current_run_is_last_run_log() {
        let dir = Path::new("logs");
        assert_eq!(run_file(dir, 0), dir.join("last-run.log"));
        assert_eq!(run_file(dir, 2), dir.join("last-run.2.log"));
    }

    #[test]
    fn the_writer_stops_at_the_cap_and_says_so_once() {
        let mut writer = CappedWriter::new(Vec::new(), 20);
        writer.write_line("0123456789").unwrap(); // 11 bytes
        writer.write_line("0123456789").unwrap(); // would make 22: capped
        writer.write_line("never written").unwrap();
        let text = String::from_utf8(writer.into_inner()).unwrap();

        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "one line, then the note: {text:?}");
        assert_eq!(lines[0], "0123456789");
        assert!(lines[1].contains("later lines are only in Settings > Debug"));
    }

    #[test]
    fn the_writer_writes_every_line_under_the_cap() {
        let mut writer = CappedWriter::new(Vec::new(), MAX_BYTES);
        for i in 0..100 {
            writer.write_line(&format!("line {i}")).unwrap();
        }
        let text = String::from_utf8(writer.into_inner()).unwrap();
        assert_eq!(text.lines().count(), 100);
    }

    #[test]
    fn lines_sent_to_the_writer_are_masked() {
        // The same account lookup `mask_user_paths` does, so the line carries
        // the name that is actually masked on this machine.
        let user = ["USERNAME", "USER", "LOGNAME"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
            .map(|u| u.trim().to_string())
            .find(|u| u.len() >= 3);
        let line = match &user {
            Some(user) => format!(r"opened C:\Users\{user}\AppData\Roaming\Mechvibes"),
            None => "opened a folder".to_string(),
        };
        let (tx, rx) = mpsc::channel();
        tx.send(line).unwrap();
        drop(tx);

        let mut writer = CappedWriter::new(Vec::new(), MAX_BYTES);
        write_until_closed(&mut writer, rx);
        let text = String::from_utf8(writer.into_inner()).unwrap();

        assert!(text.starts_with("opened"), "the line is written: {text:?}");
        if let Some(user) = user {
            assert!(text.contains("[username]"), "the account name is masked: {text:?}");
            assert!(!text.contains(&format!(r"\{user}\")));
        }
    }
}
