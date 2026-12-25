//! 時間の標本のスレッドと、`time` の形の中断の読み口（設計書 02-09「Profiler measurements」「Interrupt requests」、
//! 02-08「Profiler sampling」）。
//!
//! 標本のスレッドは、間隔ごとに刻みの数に一つ足してから標本の要求の印を立てる。ほかには何も読み書きしない。
//! 読み口は、振り分けのループが読む印としてだけ標本の要求の印を返し、要求の問い合わせ・外部の関数の見張りに
//! 分け合う印・シグナルの登録は本当の中断の読み口に任せる。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::runtime::io::event::{InterruptGuard, Wakeup};
use crate::runtime::io::services::InterruptSource;
use crate::vm::profile::TimeSampling;

/// `time` の形の読み口。`flag` だけを標本の要求の印に差し替える。
#[derive(Debug)]
pub(super) struct SampledInterrupt {
    inner: Box<dyn InterruptSource>,
    request: Arc<AtomicBool>,
}

impl InterruptSource for SampledInterrupt {
    fn requested(&self) -> bool {
        self.inner.requested()
    }

    fn attach(&self, wakeup: &Wakeup) -> std::io::Result<Option<InterruptGuard>> {
        self.inner.attach(wakeup)
    }

    fn shared_flag(&self) -> Option<Arc<AtomicBool>> {
        self.inner.shared_flag()
    }

    fn flag(&self) -> Option<&AtomicBool> {
        Some(&self.request)
    }
}

/// 動いている標本のスレッド。`stop` で止めて join する。
pub(super) struct Sampler {
    stop: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
}

impl Sampler {
    /// 読み口を差し替え、標本のスレッドを起動する。VM の状態に置く印と刻みを返す。
    /// スレッドを起動できなければ、読み口を戻して誤りを返す。
    pub(super) fn start(
        interrupt: &mut Box<dyn InterruptSource>,
        interval_us: u32,
    ) -> std::io::Result<(Sampler, TimeSampling)> {
        let request = Arc::new(AtomicBool::new(false));
        let ticks = Arc::new(AtomicU64::new(0));
        let (stop, stopped) = mpsc::channel::<()>();
        // 0 を渡されても休まずに回らないよう、1 µs より短くしない。
        let interval = Duration::from_micros(u64::from(interval_us.max(1)));
        let thread_request = Arc::clone(&request);
        let thread_ticks = Arc::clone(&ticks);
        let handle = std::thread::Builder::new()
            .name("benitoite-profiler".into())
            .spawn(move || {
                // 止める知らせを待つ間を眠りに使う。知らせか送り手の消失で終わる。起きる時刻を間隔の倍数に
                // 固定し、起きるのが遅れたら過ぎた間隔の数だけ刻みを足す。眠るたびに間隔を測り直すと、
                // OS の時計の遅れが積み重なり、刻みの数と間隔の積が実行の時間より小さくなる。
                let after = |at: Instant, intervals: u32| {
                    at.checked_add(interval.saturating_mul(intervals))
                        .unwrap_or(at)
                };
                let mut next = after(Instant::now(), 1);
                loop {
                    let wait = next.saturating_duration_since(Instant::now());
                    match stopped.recv_timeout(wait) {
                        Err(RecvTimeoutError::Timeout) => {}
                        Ok(()) | Err(RecvTimeoutError::Disconnected) => return,
                    }
                    let now = Instant::now();
                    let late = now.saturating_duration_since(next);
                    let passed = late
                        .as_nanos()
                        .checked_div(interval.as_nanos())
                        .and_then(|n| u32::try_from(n).ok())
                        .unwrap_or(u32::MAX)
                        .saturating_add(1);
                    next = after(next, passed);
                    thread_ticks.fetch_add(u64::from(passed), Ordering::AcqRel);
                    thread_request.store(true, Ordering::Release);
                }
            })?;
        let inner = std::mem::replace(interrupt, Box::new(super::NoInterrupt));
        let real = inner.shared_flag();
        *interrupt = Box::new(SampledInterrupt {
            inner,
            request: Arc::clone(&request),
        });
        Ok((
            Sampler {
                stop: Some(stop),
                handle: Some(handle),
            },
            TimeSampling {
                request,
                ticks,
                interrupt: real,
            },
        ))
    }

    /// スレッドを止めて join する。止めた後に足された刻みは無い。
    pub(super) fn stop(&mut self) {
        drop(self.stop.take());
        if let Some(handle) = self.handle.take() {
            let _joined = handle.join();
        }
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        self.stop();
    }
}
