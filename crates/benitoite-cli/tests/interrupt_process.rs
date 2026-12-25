//! 実際のシグナルから停止・出力・終了状態までを別プロセスで確かめる
//! （設計書 07-03「Interrupt request testing (first release)」）。
#![cfg(unix)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::io::Read;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LIMIT: Duration = Duration::from_secs(30);
const READY: &[u8] = b"ready\n";
const IMPORTS: &str = "import Benitoite.Unofficial.IO.Console\nimport Benitoite.Unofficial.IO.Clock\nimport Benitoite.Unofficial.IO.File\n";

// 読み手も書き手も非ブロッキングで親が保持する。FIFO の open や read で待つ
// スレッドを作らないので、途中で失敗しても Process の Drop と fd の破棄で片付く
// （設計書 07-03「Interrupt request testing (first release)」）。
struct Fifo {
    reader: File,
    filler: File,
}

impl Fifo {
    fn new(path: &std::path::Path) -> Self {
        use rustix::fs::{Mode, OFlags, open};
        assert!(Command::new("mkfifo").arg(path).status().unwrap().success());
        let reader = open(path, OFlags::RDONLY | OFlags::NONBLOCK, Mode::empty()).unwrap();
        let filler = open(path, OFlags::WRONLY | OFlags::NONBLOCK, Mode::empty()).unwrap();
        Self {
            reader: reader.into(),
            filler: filler.into(),
        }
    }

    fn available(&self) -> usize {
        usize::try_from(rustix::io::ioctl_fionread(&self.reader).unwrap()).unwrap()
    }

    fn fill(&self) -> usize {
        let started = Instant::now();
        let mut filled = 0_usize;
        loop {
            assert!(started.elapsed() < LIMIT, "FIFO did not fill");
            match rustix::io::write(&self.filler, &[b'f'; 512]) {
                Ok(count) => {
                    assert_ne!(count, 0);
                    filled = filled.checked_add(count).unwrap();
                }
                Err(rustix::io::Errno::AGAIN) => return filled,
                Err(rustix::io::Errno::INTR) => continue,
                Err(error) => panic!("cannot fill FIFO: {error}"),
            }
        }
    }

    fn read(&self, count: usize) -> Vec<u8> {
        let mut bytes = vec![0; count];
        (&self.reader).read_exact(&mut bytes).unwrap();
        bytes
    }
}

struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let mut attempt = 0_u64;
        loop {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../../target/r31-interrupt-{}-{stamp}-{attempt}",
                std::process::id()
            ));
            // 時刻の分解能で名前が重なっても、作成に成功したテストだけが使う。
            // create_dir_all では既存のディレクトリを共有してしまう。
            match fs::create_dir(&path) {
                Ok(()) => return Self(path.canonicalize().unwrap()),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    attempt = attempt.checked_add(1).unwrap();
                }
                Err(error) => panic!("cannot create test directory: {error}"),
            }
        }
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _removed = fs::remove_dir_all(&self.0);
    }
}

// 待ちの上限を超えたときも、アサーションが失敗したときも子を kill して回収する。
// パイプを読むスレッドは、子が閉じた後で完了の channel に結果を返す。
struct Process {
    child: Child,
    ready: Receiver<Vec<u8>>,
    stdout: Receiver<Vec<u8>>,
    stderr: Receiver<Vec<u8>>,
    resume_stdout: Sender<()>,
    readers: Vec<thread::JoinHandle<()>>,
    fifos: Vec<Fifo>,
    _directory: Directory,
}

impl Process {
    fn start(source: &str, mode: &str, hold_stdout: bool) -> Self {
        Self::start_with_files(source, mode, hold_stdout, &[])
    }
    fn start_with_files(
        source: &str,
        mode: &str,
        hold_stdout: bool,
        files: &[(&str, &[u8])],
    ) -> Self {
        Self::start_with_resources(source, mode, hold_stdout, files, &[], &[])
    }

    fn start_with_resources(
        source: &str,
        mode: &str,
        hold_stdout: bool,
        files: &[(&str, &[u8])],
        fifo_names: &[&str],
        options: &[&str],
    ) -> Self {
        let directory = Directory::new();
        fs::write(directory.0.join("input.txt"), b"resource\n").unwrap();
        for (name, bytes) in files {
            fs::write(directory.0.join(name), bytes).unwrap();
        }
        let fifos = fifo_names
            .iter()
            .map(|name| Fifo::new(&directory.0.join(name)))
            .collect();
        let script = directory.0.join("main.bnt");
        fs::write(&script, format!("{IMPORTS}{source}")).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_benitoite"))
            .arg("run")
            .args(options)
            .arg(&script)
            .current_dir(&directory.0)
            .env("BENITOITE_DEV_IO_MODE", mode)
            .env_remove("BENITOITE_DEV_PANIC")
            .env_remove("BENITOITE_DEV_ALLOC_STATS")
            .env("NO_COLOR", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let (ready_send, ready) = mpsc::channel();
        let (out_send, stdout) = mpsc::channel();
        let (err_send, stderr) = mpsc::channel();
        let (resume_stdout, resume) = mpsc::channel();
        // spawn の直後からガードを持ち、準備の途中の失敗にも対応する。
        let mut process = Self {
            child,
            ready,
            stdout,
            stderr,
            resume_stdout,
            readers: Vec::new(),
            fifos,
            _directory: directory,
        };
        let mut out = process.child.stdout.take().unwrap();
        process.readers.push(thread::spawn(move || {
            // 二度目の要求のケースでは、準備行以外を先読みしてパイプを空けない。
            let mut line = Vec::new();
            let mut byte = [0u8; 1];
            while out.read(&mut byte).unwrap_or(0) != 0 {
                line.extend_from_slice(&byte);
                if byte.first() == Some(&b'\n') {
                    break;
                }
            }
            let _ready = ready_send.send(line.clone());
            if hold_stdout {
                let _resume = resume.recv_timeout(LIMIT);
            }
            let mut remaining = Vec::new();
            let _read = out.read_to_end(&mut remaining);
            line.extend(remaining);
            let _sent = out_send.send(line);
        }));
        let mut err = process.child.stderr.take().unwrap();
        process.readers.push(thread::spawn(move || {
            let mut bytes = Vec::new();
            let _read = err.read_to_end(&mut bytes);
            let _sent = err_send.send(bytes);
        }));
        process
    }

    fn await_ready(&mut self) {
        let line = self.ready.recv_timeout(LIMIT).unwrap_or_else(|error| {
            let status = self.child.try_wait().unwrap();
            let stderr = self.stderr.try_recv().ok();
            panic!("readiness did not arrive: {error}; status={status:?}; stderr={stderr:?}")
        });
        assert_eq!(
            line,
            READY,
            "unexpected readiness; stderr={:?}",
            self.stderr.try_recv().ok()
        );
    }

    fn signal(&self, signal: &str) {
        let sent = Command::new("kill")
            .args([signal, &self.child.id().to_string()])
            .output()
            .unwrap();
        assert!(sent.status.success(), "kill failed: {sent:?}");
    }

    fn fifo(&self, index: usize) -> &Fifo {
        self.fifos.get(index).expect("missing test FIFO")
    }

    fn await_fifo_bytes(&mut self, index: usize, condition: impl Fn(usize) -> bool) -> usize {
        let started = Instant::now();
        loop {
            let count = self.fifo(index).available();
            if condition(count) {
                return count;
            }
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "child exited before FIFO synchronization; stderr={:?}",
                self.stderr.try_recv().ok()
            );
            assert!(started.elapsed() < LIMIT, "FIFO synchronization timed out");
            // 時間は失敗の期限と再観測の間隔だけに使い、進行は実バイト数で確認する。
            thread::sleep(Duration::from_millis(2));
        }
    }

    fn wait(&mut self) -> ExitStatus {
        let started = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(
                started.elapsed() < LIMIT,
                "child did not exit after interrupt"
            );
            // 実時間は結果を決めず、終了の検出とテストの停止の検出にだけ使う。
            thread::sleep(Duration::from_millis(2));
        }
    }

    fn output(&self) -> (Vec<u8>, Vec<u8>) {
        (
            self.stdout
                .recv_timeout(LIMIT)
                .expect("stdout reader did not finish"),
            self.stderr
                .recv_timeout(LIMIT)
                .expect("stderr reader did not finish"),
        )
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // 正常に終えた場合も kill を試し、stdin の待ちを残さない。
        let _killed = self.child.kill();
        drop(self.child.stdin.take());
        let _waited = self.child.wait();
        let _resumed = self.resume_stdout.send(());
        for reader in self.readers.drain(..) {
            let _joined = reader.join();
        }
    }
}

// hold_stdout が真なら、準備の行の後を読まずにシグナルを送り、送った後で読み始める。
// シグナルを送る時点で、準備の行の後の出力の転送が終わっていないことを、実時間に頼らず作る。
fn interrupted(source: &str, signal: &str, hold_stdout: bool, expected_stdout: &[u8]) {
    for mode in ["direct", "request"] {
        let mut process = Process::start(source, mode, hold_stdout);
        process.await_ready();
        process.signal(signal);
        if hold_stdout {
            process.resume_stdout.send(()).unwrap();
        }
        let status = process.wait();
        let (stdout, stderr) = process.output();
        assert_eq!(
            status.code(),
            Some(130),
            "{mode}: {status:?}; stderr={stderr:?}"
        );
        // 大きな出力の比較でも失敗の報告が読めるように、長さと先頭だけを示す。
        assert!(
            stdout == expected_stdout,
            "{mode}: stdout has {} bytes, expected {}; head={:?}",
            stdout.len(),
            expected_stdout.len(),
            String::from_utf8_lossy(stdout.get(..64).unwrap_or(&stdout))
        );
        assert!(
            stderr.is_empty(),
            "{mode}: {}",
            String::from_utf8_lossy(&stderr)
        );
    }
}

// 関門: API に印を渡すテストでは、実際のシグナル登録とイベントループの
// 起こしを通らない。五つの独立した停止の契約を CLI の境界で確かめる（設計書 07-03「Interrupt request testing (first release)」）。
#[test]
fn sigint_interrupts_stdin_and_preserves_output_after_the_ready_line() {
    interrupted(
        r#"
function main() -> Unit uses Console.Read,Console.Write
 Console.write("ready\nbuffered after ready")
 bind _ <- Console.readLine()
 Console.write("unreachable")
end function
"#,
        "-INT",
        false,
        b"ready\nbuffered after ready",
    );
    // 一回の書き込みに両方を含め、準備行を親が見た時点で後続の出力も受け付け済みにする。
    // 読み取り前の出力の転送は、別途 io_modes の筋書きで確かめる（設計書 02-09「Output buffering」）。
}

#[test]
fn sigterm_interrupts_timers_in_parent_and_child_tasks() {
    interrupted(
        r#"
function main() -> Unit uses State,Console.Write,Clock.Time
 with group = TaskGroup.open() do
  bind _ <- TaskGroup.spawn(group: group,action: lambda()
 Clock.sleep(3600000)
                            return () end lambda)
  Console.writeLine("ready")
  Clock.sleep(3600000)
 end with
end function
"#,
        "-TERM",
        false,
        READY,
    );
}

#[test]
fn sigint_interrupts_tail_recursive_computation() {
    // 一回の書き込みに準備の行と 2 MiB を含める。64 KiB 以上の書き込みで転送が依頼され、
    // 親が準備の行の後を読まない間は、パイプの容量を超えた転送が終わらない。
    // 書き込みの後は待ちを挟まずに計算を続けるので、シグナルが計算の前の待ちに当たらない
    // （FLNX。以前の Clock.sleep(1) の待ちに中断が当たると、後の出力が書かれずに揺れた）。
    let body = "x".repeat(2 * 1024 * 1024);
    let source = format!(
        r#"
function loop() -> Unit
 return loop()
end function
function main() -> Unit uses Console.Write
 Console.write("ready\n{body}")
 loop()
end function
"#
    );
    interrupted(&source, "-INT", true, format!("ready\n{body}").as_bytes());
    // 切り替えの位置で中断の印が調べられ、止める手順の終わりに転送の完了を待つ。
    // シグナルの時点で転送が終わっていないので、最後の転送の完了を待たずに終える退行は
    // 出力の欠けとして現れる（設計書 07-03「Interrupt request testing (first release)」、
    // 02-09「Output buffering」）。
}

// List.sort の後に呼び出しも待ちも置かないため、VM の切り替えの位置だけでは印を読めない。
// 最後の転送が終わる前の SIGINT を終了状態に反映する契約を、実際のシグナルで確かめる
// （設計書 02-09「Interrupt requests」、07-03「Interrupt request testing (first release)」）。
fn interrupt_after_sort(return_type: &str, return_value: &str) {
    // 印を読むのは最後の転送の後なので、結果はソートの長さによらない。回収の強制（機能
    // `gc-stress`）では確保ごとにヒープ全体を辿り、リストを作る時間が長さの 2 乗で延びて
    // 準備の行が待ちの上限に間に合わないので、短くする。
    let count = if cfg!(feature = "gc-stress") {
        100
    } else {
        200_000
    };
    let body = "x".repeat(2 * 1024 * 1024);
    let source = format!(
        r#"
function main() -> {return_type} uses Console.Write
 bind xs <- List.map(xs: List.range(start: 0, stop: {count}), f: lambda(value) return (value * 7919) mod 1000003 end lambda)
 Console.write("ready\n{body}")
 bind _ <- List.sort(xs)
 return {return_value}
end function
"#
    );
    interrupted(&source, "-INT", true, format!("ready\n{body}").as_bytes());
}

#[test]
fn sigint_at_sort_end_overrides_a_unit_return() {
    interrupt_after_sort("Unit", "()");
}

#[test]
fn sigint_at_sort_end_overrides_a_result_error_return() {
    interrupt_after_sort("Result[Unit, String]", "Result.Error(\"x\")");
}

#[test]
fn sigint_interrupts_with_an_open_reader() {
    interrupted(
        r#"
function main() -> Result[Unit,String] uses File.Read,State,Console.Write,Console.Read
 with reader = try File.openReader("input.txt") |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda) do
  bind _ <- try File.readLine(reader) |> Result.mapError(r: _,f: lambda(error) return IOError.message(error) end lambda)
  Console.writeLine("ready")
  bind _ <- Console.readLine()
  return Result.Ok(())
 end with
end function
"#,
        "-INT",
        false,
        READY,
    );
}

#[test]
fn second_sigint_terminates_without_waiting_for_blocked_stdout() {
    // 一つの write に準備行と 2 MiB を含める。準備行を受け取る時点で大きな出力の
    // 転送が始まっており、親は行の後を読まないので転送が完了しない。
    let source = format!(
        r#"
function main() -> Unit uses Console.Write,Clock.Time
 Console.write("ready\n{}")
 Clock.sleep(3600000)
end function
"#,
        "x".repeat(2 * 1024 * 1024)
    );
    for mode in ["direct", "request"] {
        let mut process = Process::start(&source, mode, true);
        process.await_ready();
        // CLI は一度目の受信を外へ通知せず、標準出力も塞いでいるので、受信を確認してから
        // 二度目を送る手段がない。kill の成功は受信の確認ではなく、保留中の同じシグナルが
        // まとまる環境ではこのテストが揺れる制約が残る。時間待ちで受信済みと仮定しない。
        // 一度目の停止手順と終了コード 130 は、上の四件が両 IO 方式で別途確かめる。
        process.signal("-INT");
        process.signal("-INT");
        let status = process.wait();
        assert_eq!(
            status.signal(),
            Some(signal_hook::consts::SIGINT),
            "{mode}: {status:?}"
        );
        // 子が終わるまでパイプを空けない。終わった後で読み手を解放し、失敗時も Drop が解放する。
        process.resume_stdout.send(()).unwrap();
        let (_, stderr) = process.output();
        assert!(stderr.is_empty(), "{}", String::from_utf8_lossy(&stderr));
    }
}

// 関門: Reader や stdout の検査では、未解放の Writer の Drop がバッファを捨てる
// 退行を捕まえられない。実 CLI の with の解放だけが短文を全て書き出すことを確かめる
// （設計書 07-03「Interrupt request testing (first release)」）。
#[test]
fn first_signal_releases_buffered_file_writer() {
    let source = r#"
function main() -> Result[Unit, String] uses File.Write,State,Console.Write,Console.Read
 with writer = try File.openWriter(path: "output.txt", mode: File.WriteMode.Replace) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return do
  bind _ <- try File.write(writer: writer, text: "marker\nall buffered content\n") |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return
  Console.writeLine("ready")
  bind _ <- Console.readLine()
  return Result.Ok(())
 end with
end function
"#;
    for mode in ["direct", "request"] {
        for signal in ["-INT", "-TERM"] {
            let mut process = Process::start(source, mode, false);
            process.await_ready();
            let path = process._directory.0.join("output.txt");
            assert_eq!(
                fs::read(&path).unwrap(),
                b"",
                "{mode}/{signal}: flushed early"
            );
            process.signal(signal);
            let status = process.wait();
            let (stdout, stderr) = process.output();
            assert_eq!(status.code(), Some(130), "{mode}/{signal}: {stderr:?}");
            assert_eq!(stdout, READY, "{mode}/{signal}");
            assert!(stderr.is_empty(), "{mode}/{signal}: {stderr:?}");
            assert_eq!(
                fs::read(path).unwrap(),
                b"marker\nall buffered content\n",
                "{mode}/{signal}: release did not flush the entire buffer"
            );
        }
    }
}

// 関門: stdout の停止は File.Writer の解放を通らない。二つの実 Writer の FIFO で
// 一度目の受信と解放の開始、外側の flush の未完了を独立に観測する。本番の差し込み口は
// 加えない（設計書 07-03「Interrupt request testing (first release)」）。
#[test]
fn second_sigint_terminates_during_file_writer_release() {
    const PAYLOAD_LEN: usize = 8191;
    const DRAIN: usize = 4096;
    const INNER: &[u8] = b"inner released";
    // BufWriter に残る量を用い、大きな通常 write による出力と区別する。
    // 将来バッファの扱いが変わった場合も、中断前に FIFO が空という観測を必須とする。
    let source = format!(
        r#"
function main() -> Result[Unit, String] uses File.Write,State,Console.Write,Console.Read
 with outer = try File.openWriter(path: "outer.fifo", mode: File.WriteMode.Replace) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return do
  bind _ <- try File.write(writer: outer, text: "{}") |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return
  with inner = try File.openWriter(path: "inner.fifo", mode: File.WriteMode.Replace) |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return do
   bind _ <- try File.write(writer: inner, text: "inner released") |> Result.mapError(r: _, f: lambda(error) return IOError.message(error) end lambda) or return
   Console.writeLine("ready")
   bind _ <- Console.readLine()
   return Result.Ok(())
  end with
 end with
end function
"#,
        "o".repeat(PAYLOAD_LEN)
    );
    for mode in ["direct", "request"] {
        let mut process = Process::start_with_resources(
            &source,
            mode,
            false,
            &[],
            &["outer.fifo", "inner.fifo"],
            &[],
        );
        process.await_ready();
        assert_eq!(
            process.fifo(0).available(),
            0,
            "{mode}: ordinary outer write"
        );
        assert_eq!(
            process.fifo(1).available(),
            0,
            "{mode}: ordinary inner write"
        );
        let filled = process.fifo(0).fill();
        assert_eq!(process.fifo(0).available(), filled);
        process.signal("-INT");

        // 内側の短文は release で初めて FIFO に届く。一度目の受信をこの印で確認する。
        assert_eq!(process.await_fifo_bytes(1, |count| count > 0), INNER.len());
        assert_eq!(process.fifo(1).read(INNER.len()), INNER);
        assert_eq!(process.fifo(0).available(), filled);

        // 満杯の FIFO を一部だけ空ける。残る詰め物は読まず、FIONREAD の増加だけを
        // 観測するため、flush が始めた部分書き込みで空いた容量を使い切る条件を保てる。
        assert!(filled >= DRAIN);
        assert_eq!(process.fifo(0).read(DRAIN), vec![b'f'; DRAIN]);
        let remaining_filler = filled.checked_sub(DRAIN).unwrap();
        let queued = process.await_fifo_bytes(0, |count| count > remaining_filler);
        let written = queued.checked_sub(remaining_filler).unwrap();
        assert!(written > 0 && written < PAYLOAD_LEN, "{mode}: {written}");
        process.signal("-INT");
        let status = process.wait();
        assert_eq!(
            status.signal(),
            Some(signal_hook::consts::SIGINT),
            "{mode}: {status:?}"
        );

        // 終了まで読み手を止めたままにする。最終内容でも部分書き込みを確認し、観測後に
        // flush が全量を書き終えたケースを成功にしない。先頭の詰め物と実 Writer の内容も照合する。
        let queued = process.fifo(0).available();
        let written = queued.checked_sub(remaining_filler).unwrap();
        assert!(written > 0 && written < PAYLOAD_LEN, "{mode}: {written}");
        let expected = [vec![b'f'; remaining_filler], vec![b'o'; written]].concat();
        assert_eq!(process.fifo(0).read(queued), expected);
        let (stdout, stderr) = process.output();
        assert_eq!(stdout, READY, "{mode}");
        assert!(stderr.is_empty(), "{mode}: {stderr:?}");
    }
}

// 64 KiB 以上を一度に書いて転送を始め、その直後の照合の間にシグナルを送る。
// 待ちを挟まないので、照合の前の待ちだけで通らない（設計書 03-08「Regex」）。
#[test]
fn sigint_interrupts_regex_find_all_between_matches() {
    let body = "x".repeat(2 * 1024 * 1024);
    let source = format!(
        r#"
import Benitoite.Unofficial.Regex
function main() -> Result[Unit, String] uses Console.Write
  bind pattern <- try Regex.compile(".*[^A-Z]|[A-Z]")
  bind input <- String.repeat(s: "A", n: 1048576)
  Console.write("ready\n{body}")
  bind _ <- Regex.findAll(pattern: pattern, text: input)
  return Result.Ok(())
end function
"#
    );
    interrupted(&source, "-INT", true, format!("ready\n{body}").as_bytes());
}

// 関門: CLI の Wasm 実行中の中断は、トラップの報告を出さず終了状態 130 になる。
#[test]
fn sigint_interrupts_external_wasm_without_a_trap_report() {
    let bytes = wat::parse_str(
        r#"(component
        (core module $m (func (export "spin") (loop br 0)))
        (core instance $i (instantiate $m))
        (func (export "spin") (canon lift (core func $i "spin"))))"#,
    )
    .unwrap();
    for mode in ["direct", "request"] {
        let mut process = Process::start_with_files(
            r#"
@external("wasm", "spin.wasm", "spin")
function spin() -> Unit
function main() -> Unit uses Console.Write,Clock.Time
  Console.writeLine("ready")
  Clock.sleep(1)
  spin()
end function
"#,
            mode,
            false,
            &[("spin.wasm", &bytes)],
        );
        process.await_ready();
        thread::sleep(Duration::from_millis(200));
        process.signal("-INT");
        let status = process.wait();
        let (stdout, stderr) = process.output();
        assert_eq!(status.code(), Some(130), "{mode}: {stderr:?}");
        assert_eq!(stdout, READY);
        assert!(stderr.is_empty(), "{mode}: {stderr:?}");
    }
}

// 関門: 中断の要求で終わった `run` も、終了状態 130 のままプロファイルを書く。`time` の形では標本のスレッドが
// 印を立てても中断の要求を見落とさず、`calls` の形では標本のスレッド無しに中断の印が届く
// （設計書 06-01「Profiler options」「Run profile」、02-08「Profiler sampling」、07-03「Profiler testing」）。
// 時間に依る数は確かめない。
#[test]
fn interrupt_requests_end_a_profiled_run_with_the_profile_written() {
    let source = r#"
function loop() -> Unit
 return loop()
end function
function main() -> Unit uses Console.Write
 Console.writeLine("ready")
 loop()
end function
"#;
    let cases: [(&str, &[&str]); 3] = [
        (
            "-INT",
            &["--profiler-output=p.json", "--profiler-time-interval=100us"],
        ),
        ("-TERM", &["--profiler-output=p.json"]),
        (
            "-INT",
            &[
                "--profiler-output=p.json",
                "--profiler-sampling=calls",
                "--profiler-calls-interval=1",
            ],
        ),
    ];
    for (signal, options) in cases {
        let mut process = Process::start_with_resources(source, "direct", false, &[], &[], options);
        process.await_ready();
        process.signal(signal);
        let status = process.wait();
        let (stdout, stderr) = process.output();
        assert_eq!(status.code(), Some(130), "{signal} {options:?}: {stderr:?}");
        assert_eq!(stdout, READY);
        assert!(stderr.is_empty(), "{signal} {options:?}: {stderr:?}");
        let profile: serde_json::Value =
            serde_json::from_slice(&fs::read(process._directory.0.join("p.json")).unwrap())
                .unwrap();
        assert_eq!(
            profile.pointer("/end").unwrap(),
            &serde_json::json!({"kind": "interrupted", "exitStatus": 130}),
            "{signal} {options:?}"
        );
        // 実行の前の検査と脱糖とコード生成の段に、中断までの `execute` が続く。
        let stages: Vec<&str> = profile
            .pointer("/stages")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|stage| stage["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            stages,
            [
                "load",
                "resolve",
                "typecheckDeclarations",
                "typecheckBodies",
                "scopeAcceptance",
                "intervalAnalysis",
                "desugar",
                "codegen",
                "execute"
            ],
            "{signal} {options:?}"
        );
        if options.contains(&"--profiler-sampling=calls") {
            assert_eq!(profile.pointer("/sampling/mode").unwrap(), "calls");
            assert!(profile.pointer("/sampling/seed").unwrap().is_u64());
            // 間隔 1 では呼出しの全てが標本になる。`main` の末尾の `loop()` は `main` の枠を置き換えるので、
            // その呼出しの列は `main` だけで重みは 1、後の呼出しの列は `loop` だけである。
            let names: Vec<&str> = profile
                .pointer("/frames")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .map(|frame| frame["name"].as_str().unwrap())
                .collect();
            let count = profile.pointer("/samples/count").unwrap().as_u64().unwrap();
            let stacks: Vec<(Vec<&str>, u64)> = profile
                .pointer("/samples/stacks")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .map(|stack| {
                    let frames = stack["frames"].as_array().unwrap();
                    let frames = frames
                        .iter()
                        .map(|frame| {
                            *names
                                .get(usize::try_from(frame.as_u64().unwrap()).unwrap())
                                .unwrap()
                        })
                        .collect();
                    (frames, stack["weight"].as_u64().unwrap())
                })
                .collect();
            assert!(count > 1);
            assert_eq!(stacks, [(vec!["loop"], count - 1), (vec!["main"], 1)]);
        } else {
            assert_eq!(profile.pointer("/sampling/mode").unwrap(), "time");
            assert_eq!(
                profile.pointer("/sampling/seed").unwrap(),
                &serde_json::Value::Null
            );
        }
    }
}

// 関門: 中断の要求で終わった外部の関数の呼出しも `externals` に数え、待ちの記録も中断の停止の手順で終わった
// ところまでを数える（設計書 06-01「Run profile」の `externals`・`waits`、02-09「Profiler measurements」）。
// 時間の大きさは確かめない。
#[test]
fn an_interrupted_external_call_is_counted_in_the_profile() {
    let bytes = wat::parse_str(
        r#"(component
        (core module $m (func (export "spin") (loop br 0)))
        (core instance $i (instantiate $m))
        (func (export "spin") (canon lift (core func $i "spin"))))"#,
    )
    .unwrap();
    for mode in ["direct", "request"] {
        let mut process = Process::start_with_resources(
            r#"
@external("wasm", "spin.wasm", "spin")
function spin() -> Unit
function main() -> Unit uses Console.Write,Clock.Time
  Console.writeLine("ready")
  Clock.sleep(1)
  spin()
end function
"#,
            mode,
            false,
            &[("spin.wasm", &bytes)],
            &[],
            &["--profiler-output=p.json", "--profiler-time-interval=100us"],
        );
        process.await_ready();
        thread::sleep(Duration::from_millis(200));
        process.signal("-INT");
        let status = process.wait();
        let (_, stderr) = process.output();
        assert_eq!(status.code(), Some(130), "{mode}: {stderr:?}");
        let profile: serde_json::Value =
            serde_json::from_slice(&fs::read(process._directory.0.join("p.json")).unwrap())
                .unwrap();
        assert_eq!(
            profile.pointer("/end").unwrap(),
            &serde_json::json!({"kind": "interrupted", "exitStatus": 130}),
            "{mode}"
        );
        let externals = profile.pointer("/externals").unwrap().as_array().unwrap();
        assert_eq!(externals.len(), 1, "{mode}: {externals:?}");
        let field = |name: &str| profile.pointer(&format!("/externals/0/{name}")).unwrap();
        assert_eq!(field("name"), "spin", "{mode}");
        assert_eq!(field("calls"), 1, "{mode}");
        assert!(
            field("guestTime").as_u64().unwrap() <= field("time").as_u64().unwrap(),
            "{mode}"
        );
        let waits = profile.pointer("/waits").unwrap();
        let timers = waits
            .as_array()
            .unwrap()
            .iter()
            .filter(|wait| wait.get("reason").is_some_and(|reason| reason == "timer"))
            .count();
        assert_eq!(timers, 1, "{mode}: {waits}");
    }
}
