//! vkd3d-shader in a process of its own: a source that crashes it, or that it never finishes,
//! costs that process and not this one. `mul(p == WVP)` crashes version 2.1, and an array of -1
//! elements takes memory without end.
//!
//! The two processes speak over the pipes of the child: a frame is its length and its bytes, a
//! request has one answer, and texts and lists inside a frame have their length first.

use crate::vkd3d::{CompileError, Descriptor, Element, Scan, Target, Vkd3d};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// How long one shader may take. The slowest one of ray-mmd takes a tenth of it.
const PATIENCE: Duration = Duration::from_secs(20);
/// How much memory the process may take. All of ray-mmd takes 256 MB.
const MEMORY: u64 = 4 << 30;
/// The exit status of one that wanted more.
const TOOK_ALL: i32 = 3;

/// The requests that broke a worker, by their hash, and how: every object with the effect and
/// every new device asks again.
static BROKEN: Mutex<Option<HashMap<u64, String>>> = Mutex::new(None);

fn broken<T>(f: impl FnOnce(&mut HashMap<u64, String>) -> T) -> T {
    let mut broken = BROKEN.lock().unwrap_or_else(PoisonError::into_inner);
    f(broken.get_or_insert_default())
}

/// Tries every shader again: a machine that was busy may have taken too long.
pub fn forget() {
    broken(HashMap::clear);
}

/// Makes the command of a process that calls [`serve`] with the library that it is given.
pub type Program = fn(&Path) -> Command;

pub(crate) struct Apart {
    program: Program,
    /// Started for the first shader, and again after one that broke it.
    worker: Mutex<Option<Worker>>,
}

struct Worker {
    child: Child,
    requests: ChildStdin,
    answers: Receiver<Vec<u8>>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Worker {
    fn start(mut command: Command) -> io::Result<Worker> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .env("VKD3D_SHADER_DEBUG", "none")
            .spawn()?;
        let (to, answers) = channel();
        let requests = child.stdin.take().expect("stdin is a pipe");
        let mut from = child.stdout.take().expect("stdout is a pipe");
        let worker = Worker {
            child,
            requests,
            answers,
        };
        // It ends with the child, whose end closes the pipe.
        std::thread::Builder::new().spawn(move || {
            while let Ok(Some(answer)) = read_frame(&mut from) {
                if to.send(answer).is_err() {
                    break;
                }
            }
        })?;
        Ok(worker)
    }
}

impl Apart {
    pub fn new(program: Program) -> Apart {
        Apart {
            program,
            worker: Mutex::default(),
        }
    }

    pub fn compile(
        &self,
        library: &Path,
        texts: [&str; 4],
        target: Target,
    ) -> Result<Vec<u8>, CompileError> {
        let answer = self.ask(library, target as u8, texts)?;
        answer_of(&answer, |r| Some(r.rest().to_vec()))
    }

    pub fn scan(&self, library: &Path, texts: [&str; 4]) -> Result<Scan, CompileError> {
        answer_of(&self.ask(library, SCAN, texts)?, scan_of)
    }

    fn ask(&self, library: &Path, what: u8, texts: [&str; 4]) -> Result<Vec<u8>, CompileError> {
        let mut request = vec![what];
        for text in texts {
            put_text(&mut request, text);
        }
        let failed = |messages: String| CompileError { code: -1, messages };
        let mut hasher = DefaultHasher::new();
        request.hash(&mut hasher);
        let key = hasher.finish();
        let mut worker = self.worker.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(how) = broken(|b| b.get(&key).cloned()) {
            return Err(failed(how));
        }
        let started = match worker.take() {
            Some(worker) => Ok(worker),
            None => Worker::start((self.program)(library)),
        };
        let mut running =
            started.map_err(|e| failed(format!("vkd3d-shader does not start: {e}")))?;
        // A child that is gone does not answer either.
        let _ = write_frame(&mut running.requests, &request);
        let answer = running.answers.recv_timeout(PATIENCE).map_err(|e| {
            let how = match e {
                RecvTimeoutError::Timeout => {
                    format!("vkd3d-shader did not finish in {} s", PATIENCE.as_secs())
                }
                RecvTimeoutError::Disconnected => match running.child.wait() {
                    Ok(status) if status.code() == Some(TOOK_ALL) => {
                        format!("vkd3d-shader took more than {} GB", MEMORY >> 30)
                    }
                    _ => "vkd3d-shader crashed".into(),
                },
            };
            broken(|b| b.insert(key, how.clone()));
            failed(how)
        })?;
        *worker = Some(running);
        Ok(answer)
    }
}

/// The request for [`Vkd3d::scan_hlsl`]; those for [`Vkd3d::compile_hlsl`] are the [`Target`].
const SCAN: u8 = 0;

/// Answers the requests on stdin with the library at `library`, and ends the process with them,
/// even in the middle of a shader: whoever asked is gone.
pub fn serve(library: &Path) -> Result<(), String> {
    limit_memory();
    let vk = Vkd3d::open(library)?;
    let (to, requests) = channel();
    let read = move || {
        let mut from = io::stdin().lock();
        while let Ok(Some(request)) = read_frame(&mut from) {
            if to.send(request).is_err() {
                return;
            }
        }
        std::process::exit(0);
    };
    for thread in [Box::new(read) as Box<dyn FnOnce() + Send>, Box::new(watch)] {
        let started = std::thread::Builder::new().spawn(thread);
        started.map_err(|e| e.to_string())?;
    }
    let mut answers = io::stdout().lock();
    for request in requests {
        let answer = answer(&vk, &request).ok_or("a broken request")?;
        write_frame(&mut answers, &answer).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The library goes on for ever when it gets no more memory, so this looks whether there is some.
fn watch() {
    loop {
        #[cfg(target_os = "macos")]
        if used() > MEMORY {
            std::process::exit(TOOK_ALL);
        }
        let mut some = Vec::<u8>::new();
        if some.try_reserve_exact(64 << 20).is_err() {
            std::process::exit(TOOK_ALL);
        }
        std::hint::black_box(some);
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The memory of this process, compressed or not, which macOS gives no limit to: it refuses one
/// for the addresses that is below the several hundred GB it has reserved at start.
#[cfg(target_os = "macos")]
fn used() -> u64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v0>::zeroed();
    // SAFETY: `usage` is what this flavor writes, and all of its bits may be zero.
    unsafe {
        libc::proc_pid_rusage(
            libc::getpid(),
            libc::RUSAGE_INFO_V0,
            usage.as_mut_ptr().cast(),
        );
        usage.assume_init().ri_phys_footprint
    }
}

#[cfg(target_os = "macos")]
fn limit_memory() {}

/// Without the limit, which not every system has, only [`PATIENCE`] ends one that takes more.
#[cfg(all(unix, not(target_os = "macos")))]
fn limit_memory() {
    use rustix::process::{getrlimit, setrlimit, Resource};
    let mut limit = getrlimit(Resource::As);
    if limit.current.is_none_or(|now| now > MEMORY) {
        limit.current = Some(MEMORY);
        let _ = setrlimit(Resource::As, limit);
    }
}

#[cfg(windows)]
fn limit_memory() {
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut limit = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limit.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
    limit.ProcessMemoryLimit = MEMORY as usize;
    // SAFETY: `limit` is what this kind of information is read from, and outlives the call. The
    // job stays open, so it lasts as long as the process.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const limit).cast(),
            size_of_val(&limit) as u32,
        );
        AssignProcessToJobObject(job, GetCurrentProcess());
    }
}

fn answer(vk: &Vkd3d, request: &[u8]) -> Option<Vec<u8>> {
    let mut r = Reader(request);
    let what = r.byte()?;
    let [source, name, profile, entry] = [r.text()?, r.text()?, r.text()?, r.text()?];
    let target = [Target::SpirvBinary, Target::D3dAsm, Target::D3dBytecode];
    let done = match target.into_iter().find(|t| *t as u8 == what) {
        Some(target) => vk.compile_hlsl(&source, &name, &profile, &entry, target),
        None => vk
            .scan_hlsl(&source, &name, &profile, &entry)
            .map(|scan| scan_bytes(&scan)),
    };
    Some(match done {
        Ok(bytes) => [vec![1], bytes].concat(),
        Err(e) => {
            let mut out = vec![0];
            out.extend(e.code.to_le_bytes());
            put_text(&mut out, &e.messages);
            out
        }
    })
}

fn answer_of<T>(
    answer: &[u8],
    read: impl FnOnce(&mut Reader) -> Option<T>,
) -> Result<T, CompileError> {
    let mut r = Reader(answer);
    let done = match r.byte() {
        Some(1) => read(&mut r).map(Ok),
        _ => (|| {
            Some(Err(CompileError {
                code: r.number()? as i32,
                messages: r.text()?,
            }))
        })(),
    };
    done.unwrap_or_else(|| {
        Err(CompileError {
            code: -1,
            messages: "vkd3d-shader gave a broken answer".into(),
        })
    })
}

fn scan_bytes(scan: &Scan) -> Vec<u8> {
    let mut out = Vec::new();
    for elements in [&scan.inputs, &scan.outputs] {
        put(&mut out, elements.len() as u32);
        for e in elements {
            put_text(&mut out, &e.semantic);
            for number in [e.index, e.register, e.sysval, e.mask] {
                put(&mut out, number);
            }
        }
    }
    put(&mut out, scan.descriptors.len() as u32);
    for d in &scan.descriptors {
        for number in [d.kind, d.register, d.resource] {
            put(&mut out, number);
        }
    }
    out
}

fn scan_of(r: &mut Reader) -> Option<Scan> {
    let elements = |r: &mut Reader| -> Option<Vec<Element>> {
        let element = |r: &mut Reader| {
            Some(Element {
                semantic: r.text()?,
                index: r.number()?,
                register: r.number()?,
                sysval: r.number()?,
                mask: r.number()?,
            })
        };
        (0..r.number()?).map(|_| element(r)).collect()
    };
    let descriptor = |r: &mut Reader| {
        Some(Descriptor {
            kind: r.number()?,
            register: r.number()?,
            resource: r.number()?,
        })
    };
    Some(Scan {
        inputs: elements(r)?,
        outputs: elements(r)?,
        descriptors: (0..r.number()?)
            .map(|_| descriptor(r))
            .collect::<Option<_>>()?,
    })
}

fn put(out: &mut Vec<u8>, number: u32) {
    out.extend(number.to_le_bytes());
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    put(out, text.len() as u32);
    out.extend(text.as_bytes());
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(taken)
    }

    fn rest(&mut self) -> &'a [u8] {
        std::mem::take(&mut self.0)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn number(&mut self) -> Option<u32> {
        let bytes = self.take(4)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes))
    }

    fn text(&mut self) -> Option<String> {
        let n = self.number()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
}

fn write_frame(to: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    to.write_all(&(bytes.len() as u32).to_le_bytes())?;
    to.write_all(bytes)?;
    to.flush()
}

/// `None` at the end of the pipe.
fn read_frame(from: &mut impl Read) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0; 4];
    match from.read_exact(&mut length) {
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        done => done?,
    }
    let mut bytes = Vec::new();
    let length = u32::from_le_bytes(length);
    let read = from.take(length.into()).read_to_end(&mut bytes)?;
    if read < length as usize {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(Some(bytes))
}
