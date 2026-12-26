//! Test mode measures the program itself, once a minute into `kedi_test.log`: nothing leaves the computer.
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

const EVERY: Duration = Duration::from_secs(60);

pub struct Meter {
    since: Instant,
    busy: Duration,
    turns: Vec<Duration>,
    /// From the press of the button to the picture on the screen.
    answers: Vec<Duration>,
}

/// Time on the processor so far.
fn processor() -> Duration {
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut a, mut b, mut kernel, mut user) = (zero, zero, zero, zero);
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut kernel, &mut user) };
    let units = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    Duration::from_nanos((units(kernel) + units(user)) * 100)
}

fn memory_mb() -> f64 {
    unsafe {
        let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        m.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        GetProcessMemoryInfo(GetCurrentProcess(), &mut m, m.cb);
        m.WorkingSetSize as f64 / 1048576.0
    }
}

/// (the middle one, the longest) in ms.
fn sum_up(v: &mut [Duration]) -> (f64, f64) {
    v.sort();
    let ms = |d: Option<&Duration>| d.map_or(0.0, |d| d.as_secs_f64() * 1000.0);
    (ms(v.get(v.len() / 2)), ms(v.last()))
}

impl Meter {
    pub fn new() -> Meter {
        Meter { since: Instant::now(), busy: processor(), turns: Vec::new(), answers: Vec::new() }
    }

    /// After every turn of the loop. A line for the log when a minute is over.
    pub fn turn(&mut self, took: Duration, answer: Option<Duration>) -> Option<String> {
        self.turns.push(took);
        self.answers.extend(answer);
        let time = self.since.elapsed();
        if time < EVERY {
            return None;
        }
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let share = (processor().saturating_sub(self.busy)).as_secs_f64() / time.as_secs_f64() * 100.0;
        let (turn, longest) = sum_up(&mut self.turns);
        let clicks = self.answers.len();
        let (answer, slowest) = sum_up(&mut self.answers);
        let line = format!(
            "MEASURE cpu {share:.1}% of one core ({:.1}% of all {cores}) memory {:.0} MB, {:.0} turns/s, turn {turn:.1} ms (longest {longest:.1}), {clicks} presses answered in {answer:.0} ms (slowest {slowest:.0})",
            share / cores,
            memory_mb(),
            self.turns.len() as f64 / time.as_secs_f64(),
        );
        *self = Meter::new();
        Some(line)
    }
}
