//! Only Milan's verified portable llama.cpp child is supervised here.
use super::{ModelInstallation, ModelMemory, ModelMode};
use crate::scan_windows::{self, PinnedPath};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Read,
    net::{Ipv4Addr, TcpListener},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, OnceLock},
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{ERROR_INSUFFICIENT_BUFFER, HANDLE, WAIT_TIMEOUT},
        NetworkManagement::IpHelper::{
            GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
        },
        Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom},
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject, TerminateJobObject,
            },
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::{
                CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
                PROCESS_INFORMATION, ResumeThread, STARTUPINFOW, TerminateProcess,
                WaitForSingleObject,
            },
        },
    },
    core::{PCWSTR, PWSTR},
};

const ROOT: &str = r"D:\MilanTools\ai";
const RUNTIME: &str = r"D:\MilanTools\ai\runtime\llama-b13171-win-cpu-x64";
const RUNTIME_SHA256: &str = include_str!("llama-b13171.sha256");
pub(super) const MODEL_ALIAS: &str = "milan-qwen";
const IDLE: Duration = Duration::from_secs(40);
const MEMORY_RETRY: Duration = Duration::from_secs(120);
const MIB: u64 = 1024 * 1024;
const WARM_HEADROOM: u64 = 768 * MIB;
const CONTEXT_TOKENS: u16 = 3072;

struct ModelSpec {
    name: &'static str,
    path: &'static str,
    bytes: u64,
    sha: &'static str,
    startup_memory: u64,
}

const LIGHTWEIGHT: ModelSpec = ModelSpec {
    name: "Qwen2.5-1.5B-Instruct Q4_K_M",
    path: r"D:\MilanTools\ai\models\qwen2.5-1.5b-instruct-q4_k_m.gguf",
    bytes: 1_117_320_736,
    sha: "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e",
    startup_memory: 2_700 * MIB,
};
const BALANCED: ModelSpec = ModelSpec {
    name: "Qwen3-4B-Instruct-2507 Q3_K_M",
    path: r"D:\MilanTools\ai\models\Qwen_Qwen3-4B-Instruct-2507-Q3_K_M.gguf",
    bytes: 2_075_618_016,
    sha: "35295e9a0a42eff5ebc592412c754991c0b6cc36bf4f282b2a491b211476752d",
    startup_memory: 3_400 * MIB,
};
#[cfg(test)]
const QWEN_THREE_SMALL: ModelSpec = ModelSpec {
    name: "Qwen3-1.7B Q8_0",
    path: r"D:\MilanTools\ai\models\Qwen3-1.7B-Q8_0.gguf",
    bytes: 1_834_426_016,
    sha: "061b54daade076b5d3362dac252678d17da8c68f07560be70818cace6590cb1a",
    startup_memory: 3_400 * MIB,
};
#[cfg(test)]
const QWEN_THREE_POINT_FIVE_SMALL: ModelSpec = ModelSpec {
    name: "Qwen3.5-2B Q4_K_M",
    path: r"D:\MilanTools\ai\models\Qwen_Qwen3.5-2B-Q4_K_M.gguf",
    bytes: 1_396_198_496,
    sha: "57a1085840f497d764a7fc5d346922dbde961efb54cc792ea81d694fd846a1d8",
    startup_memory: 3_400 * MIB,
};
#[cfg(test)]
const SMOL_LM_3: ModelSpec = ModelSpec {
    name: "SmolLM3-3B Q4_K_M",
    path: r"D:\MilanTools\ai\models\HuggingFaceTB_SmolLM3-3B-Q4_K_M.gguf",
    bytes: 1_915_305_792,
    sha: "519732558d5fa7420ab058e1b776dcfe73da78013c2fe59c7ca43c325ef89132",
    startup_memory: 3_400 * MIB,
};

impl ModelSpec {
    fn installed(&self) -> bool {
        fs::metadata(self.path).is_ok_and(|entry| entry.is_file() && entry.len() == self.bytes)
    }
}

fn mode_for(mode: ModelMode, state: &State) -> ModelMode {
    if mode != ModelMode::Auto {
        return mode;
    }
    if let Some(child) = state.child.as_ref().filter(|child| child.alive()) {
        return child.mode;
    }
    let can_retry = state
        .balanced_retry_at
        .is_none_or(|at| Instant::now() >= at);
    if BALANCED.installed()
        && ((can_retry && enough_memory(BALANCED.startup_memory)) || !LIGHTWEIGHT.installed())
    {
        ModelMode::Balanced
    } else {
        ModelMode::Lightweight
    }
}

fn spec(mode: ModelMode) -> &'static ModelSpec {
    match mode {
        ModelMode::Auto | ModelMode::Lightweight => &LIGHTWEIGHT,
        ModelMode::Balanced => &BALANCED,
        #[cfg(test)]
        ModelMode::QwenThreeSmall => &QWEN_THREE_SMALL,
        #[cfg(test)]
        ModelMode::QwenThreePointFiveSmall => &QWEN_THREE_POINT_FIVE_SMALL,
        #[cfg(test)]
        ModelMode::SmolLm3 => &SMOL_LM_3,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StartError {
    Unavailable,
    LowMemory,
    Cancelled,
}

#[derive(Default)]
struct State {
    child: Option<Arc<Child>>,
    leased: bool,
    idle_at: Option<Instant>,
    balanced_retry_at: Option<Instant>,
}

static STATE: Mutex<State> = Mutex::new(State {
    child: None,
    leased: false,
    idle_at: None,
    balanced_retry_at: None,
});
static CHANGED: Condvar = Condvar::new();
static WATCHDOG: OnceLock<bool> = OnceLock::new();

pub(super) struct Lease(Arc<Child>);

pub(super) struct Child {
    job: OwnedHandle,
    process: OwnedHandle,
    pid: u32,
    mode: ModelMode,
    pub(super) port: u16,
    pub(super) key: String,
    _assets: Assets,
}

impl Lease {
    pub(super) fn child(&self) -> &Child {
        &self.0
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Ok(mut state) = STATE.lock()
            && state
                .child
                .as_ref()
                .is_some_and(|child| Arc::ptr_eq(child, &self.0))
        {
            state.leased = false;
            state.idle_at = Some(Instant::now() + IDLE);
            CHANGED.notify_one();
        }
    }
}

impl Child {
    pub(super) fn alive(&self) -> bool {
        // SAFETY: the handle refers to the child retained by this instance.
        unsafe { WaitForSingleObject(raw(&self.process), 0) == WAIT_TIMEOUT }
    }

    pub(super) fn stop(&self) -> bool {
        // SAFETY: the unnamed job contains only the child we created suspended.
        let _ = unsafe { TerminateJobObject(raw(&self.job), 1) };
        // Wait for the old process before admitting a new model.
        unsafe {
            WaitForSingleObject(raw(&self.process), 800)
                == windows::Win32::Foundation::WAIT_OBJECT_0
        }
    }

    pub(super) fn model_name(&self) -> &'static str {
        spec(self.mode).name
    }

    pub(super) fn model_mode(&self) -> ModelMode {
        self.mode
    }

    pub(super) fn owns_listener(&self) -> bool {
        self.alive() && listener_owner(self.port) == Some(self.pid)
    }

    #[cfg(test)]
    pub(super) fn fixture_usage(&self) -> Option<(u64, usize)> {
        use windows::Win32::{
            Foundation::FILETIME,
            System::{JobObjects::QueryInformationJobObject, Threading::GetProcessTimes},
        };

        let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
        let mut usage = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        unsafe {
            GetProcessTimes(
                raw(&self.process),
                &mut created,
                &mut exited,
                &mut kernel,
                &mut user,
            )
            .ok()?;
            QueryInformationJobObject(
                Some(raw(&self.job)),
                JobObjectExtendedLimitInformation,
                (&raw mut usage).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                None,
            )
            .ok()?;
        }
        let ticks =
            |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
        Some((
            (ticks(kernel) + ticks(user)) / 10_000,
            usage.PeakProcessMemoryUsed,
        ))
    }
}

fn raw(handle: &OwnedHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

fn stop(only_leased: bool) -> bool {
    let Ok(mut state) = STATE.lock() else {
        return false;
    };
    if only_leased && !state.leased {
        return false;
    }
    let Some(child) = &state.child else {
        return false;
    };
    let stopped = child.stop();
    state.leased = false;
    state.idle_at = (!stopped).then(|| Instant::now() + IDLE);
    if stopped {
        state.child = None;
    }
    CHANGED.notify_one();
    stopped
}

pub(super) fn stop_active() {
    stop(true);
}
pub(super) fn stop_all() -> bool {
    stop(false)
}

fn installed_runtime() -> bool {
    supported_cpu() && Path::new(RUNTIME).join("llama-server.exe").is_file()
}

pub(super) fn status(mode: ModelMode) -> &'static str {
    status_with_memory(mode, memory())
}

fn status_with_memory(mode: ModelMode, sample: Option<MemorySample>) -> &'static str {
    let Ok(state) = STATE.lock() else {
        return "missingRuntime";
    };
    let mode = mode_for(mode, &state);
    if !installed_runtime() {
        "missingRuntime"
    } else if !spec(mode).installed() {
        "missingModel"
    } else if state
        .child
        .as_ref()
        .is_some_and(|child| child.mode == mode && child.alive())
    {
        "running"
    } else if !sample.is_some_and(|sample| sample.covers(spec(mode).startup_memory)) {
        "lowMemory"
    } else {
        "available"
    }
}

pub(super) fn model_installation(mode: ModelMode) -> Option<ModelInstallation> {
    let model = spec(mode);
    let sample = memory();
    model.installed().then(|| ModelInstallation {
        mode,
        model: model.name,
        model_path: model.path,
        model_bytes: model.bytes,
        expected_runtime: installed_runtime().then_some("llama.cpp b13171"),
        status: status_with_memory(mode, sample),
        context_tokens: CONTEXT_TOKENS,
        memory: sample.map(|sample| ModelMemory {
            physical_mib: sample.physical / MIB,
            commit_mib: sample.commit / MIB,
            startup_mib: model.startup_memory / MIB,
            warm_mib: WARM_HEADROOM / MIB,
        }),
    })
}

fn supported_cpu() -> bool {
    #[cfg(target_arch = "x86_64")]
    return std::is_x86_feature_detected!("avx2");
    #[cfg(not(target_arch = "x86_64"))]
    false
}

#[derive(Clone, Copy)]
struct MemorySample {
    physical: u64,
    commit: u64,
}

impl MemorySample {
    fn covers(self, required: u64) -> bool {
        self.physical >= required && self.commit >= required
    }
}

fn memory() -> Option<MemorySample> {
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: a writable, correctly sized MEMORYSTATUSEX out parameter.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    Some(MemorySample {
        physical: status.ullAvailPhys,
        commit: status.ullAvailPageFile,
    })
}

fn enough_memory(required: u64) -> bool {
    memory().is_some_and(|sample| sample.covers(required))
}

fn watchdog() {
    let Ok(mut state) = STATE.lock() else { return };
    loop {
        match state.idle_at {
            Some(due) if Instant::now() >= due && !state.leased => {
                let stopped = state.child.as_ref().is_none_or(|child| child.stop());
                state.idle_at = (!stopped).then(|| Instant::now() + IDLE);
                if stopped {
                    state.child = None;
                }
            }
            Some(due) => {
                let Ok((next, _)) =
                    CHANGED.wait_timeout(state, due.saturating_duration_since(Instant::now()))
                else {
                    return;
                };
                state = next;
            }
            None => {
                let Ok(next) = CHANGED.wait(state) else {
                    return;
                };
                state = next;
            }
        }
    }
}

pub(super) fn checkout(
    mode: ModelMode,
    cancelled: &impl Fn() -> bool,
) -> Result<Lease, StartError> {
    if cancelled() {
        return Err(StartError::Cancelled);
    }
    if !*WATCHDOG.get_or_init(|| {
        thread::Builder::new()
            .name("milan-ai-idle".into())
            .spawn(watchdog)
            .is_ok()
    }) {
        return Err(StartError::Unavailable);
    }
    let auto = mode == ModelMode::Auto;
    let mode = {
        let mut state = STATE.lock().map_err(|_| StartError::Unavailable)?;
        if state.leased {
            return Err(StartError::Unavailable);
        }
        let mut mode = mode_for(mode, &state);
        if let Some(child) = state.child.clone() {
            let reusable = child.mode == mode && child.owns_listener();
            if reusable && enough_memory(WARM_HEADROOM) {
                state.leased = true;
                state.idle_at = None;
                CHANGED.notify_one();
                return Ok(Lease(child));
            }
            if !child.stop() {
                return Err(StartError::Unavailable);
            }
            state.child = None;
            state.idle_at = None;
            // The previous process has exited. Recheck against the unchanged
            // cold-start threshold now that its memory has been released.
            if reusable && !enough_memory(spec(mode).startup_memory) {
                if mode == ModelMode::Balanced {
                    state.balanced_retry_at = Some(Instant::now() + MEMORY_RETRY);
                }
                if auto && mode == ModelMode::Balanced && LIGHTWEIGHT.installed() {
                    mode = ModelMode::Lightweight;
                } else {
                    return Err(StartError::LowMemory);
                }
            }
        }
        mode
    };
    let result = start_child(mode, cancelled);
    if auto && mode == ModelMode::Balanced && matches!(result, Err(StartError::LowMemory)) {
        if let Ok(mut state) = STATE.lock() {
            state.balanced_retry_at = Some(Instant::now() + MEMORY_RETRY);
        }
        return start_child(ModelMode::Lightweight, cancelled);
    }
    result
}

fn start_child(mode: ModelMode, cancelled: &impl Fn() -> bool) -> Result<Lease, StartError> {
    if cancelled() {
        return Err(StartError::Cancelled);
    }
    let model = spec(mode);
    if !installed_runtime() || !model.installed() {
        return Err(StartError::Unavailable);
    }
    if !enough_memory(model.startup_memory) {
        return Err(StartError::LowMemory);
    }
    let assets = Assets::check(model, cancelled)?;
    let mut state = STATE.lock().map_err(|_| StartError::Unavailable)?;
    if cancelled() {
        return Err(StartError::Cancelled);
    }
    if state.child.is_some() || state.leased {
        return Err(StartError::Unavailable);
    }
    if !enough_memory(model.startup_memory) {
        return Err(StartError::LowMemory);
    }
    let child = Arc::new(spawn(mode, assets)?);
    state.child = Some(child.clone());
    state.leased = true;
    CHANGED.notify_one();
    Ok(Lease(child))
}

struct Assets {
    _dirs: Vec<PinnedPath>,
    _files: Vec<File>,
}

impl Assets {
    fn check(model: &ModelSpec, cancelled: &impl Fn() -> bool) -> Result<Self, StartError> {
        let fail = |_| StartError::Unavailable;
        let mut dirs = Vec::new();
        for dir in [
            "runtime/llama-b13171-win-cpu-x64",
            "models",
            "temp",
            "cache",
        ] {
            dirs.push(
                scan_windows::pin(&Path::new(ROOT).join(dir))
                    .map_err(|_| StartError::Unavailable)?,
            );
        }
        let runtime = &dirs[0].path;
        let expected: Vec<_> = RUNTIME_SHA256
            .lines()
            .filter_map(|line| line.split_once(' '))
            .collect();
        for entry in fs::read_dir(runtime).map_err(fail)? {
            let entry = entry.map_err(fail)?;
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.ends_with(".dll")
                && !expected
                    .iter()
                    .any(|(_, file)| file.eq_ignore_ascii_case(&name))
            {
                return Err(StartError::Unavailable);
            }
        }
        let mut files = Vec::new();
        for (sha, name) in expected {
            files.push(check_hash(&runtime.join(name), None, sha, cancelled)?);
        }
        let model_name = Path::new(model.path)
            .file_name()
            .ok_or(StartError::Unavailable)?;
        files.push(check_hash(
            &dirs[1].path.join(model_name),
            Some(model.bytes),
            model.sha,
            cancelled,
        )?);
        Ok(Self {
            _dirs: dirs,
            _files: files,
        })
    }
}

fn check_hash(
    path: &Path,
    bytes: Option<u64>,
    sha: &str,
    cancelled: &impl Fn() -> bool,
) -> Result<File, StartError> {
    let mut file = scan_windows::open_metadata(path).map_err(|_| StartError::Unavailable)?;
    let metadata = file.metadata().map_err(|_| StartError::Unavailable)?;
    if !metadata.is_file() || bytes.is_some_and(|bytes| bytes != metadata.len()) {
        return Err(StartError::Unavailable);
    }
    let mut digest = Sha256::new();
    let mut buffer = [0; 128 * 1024];
    loop {
        if cancelled() {
            return Err(StartError::Cancelled);
        }
        let count = file
            .read(&mut buffer)
            .map_err(|_| StartError::Unavailable)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    if hex(&digest.finalize()) != sha {
        return Err(StartError::Unavailable);
    }
    Ok(file)
}

fn wide(value: impl AsRef<Path>) -> Vec<u16> {
    value
        .as_ref()
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(result, "{byte:02x}");
    }
    result
}

fn spawn(mode: ModelMode, assets: Assets) -> Result<Child, StartError> {
    let fail = |_| StartError::Unavailable;
    let reserved =
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| StartError::Unavailable)?;
    let port = reserved
        .local_addr()
        .map_err(|_| StartError::Unavailable)?
        .port();
    let mut random = [0; 32];
    // SAFETY: the system RNG writes into the supplied byte slice.
    unsafe { BCryptGenRandom(None, &mut random, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }
        .ok()
        .map_err(fail)?;
    let key = hex(&random);
    let system = std::env::var("SystemRoot").map_err(|_| StartError::Unavailable)?;
    let vars = BTreeMap::from([
        ("LLAMA_API_KEY", key.clone()),
        ("LLAMA_CACHE", format!(r"{ROOT}\cache")),
        ("PATH", format!(r"{RUNTIME};{system}\System32")),
        ("SYSTEMROOT", system.clone()),
        ("TEMP", format!(r"{ROOT}\temp")),
        ("TMP", format!(r"{ROOT}\temp")),
        ("WINDIR", system),
    ]);
    let mut environment: Vec<u16> = vars
        .into_iter()
        .flat_map(|(name, value)| {
            format!("{name}={value}\0")
                .encode_utf16()
                .collect::<Vec<_>>()
        })
        .collect();
    environment.push(0);

    let executable = PathBuf::from(RUNTIME).join("llama-server.exe");
    let application = wide(&executable);
    let directory = wide(RUNTIME);
    // The only interpolated values are static paths, the fixed alias and a local u16 port.
    let mut command = wide(format!(
        "\"{}\" --offline --host 127.0.0.1 --port {port} --model \"{}\" --alias {MODEL_ALIAS} \
         --ctx-size {CONTEXT_TOKENS} --threads 4 --threads-batch 4 --batch-size 128 --ubatch-size 128 --parallel 1 \
         --threads-http 2 --n-gpu-layers 0 --no-agent --no-webui --log-disable",
        executable.display(),
        spec(mode).path,
    ));
    // SAFETY: an unnamed job does not expose a reusable process-control handle to IPC.
    let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(fail)?;
    let job = unsafe { OwnedHandle::from_raw_handle(job.0) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.ProcessMemoryLimit = (3 * 1024 * MIB) as usize;
    unsafe {
        SetInformationJobObject(
            raw(&job),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    }
    .map_err(fail)?;

    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut info = PROCESS_INFORMATION::default();
    // SAFETY: buffers live for CreateProcessW. The child starts suspended, without inherited
    // handles, and only resumes once the job accepts it.
    unsafe {
        CreateProcessW(
            PCWSTR(application.as_ptr()),
            Some(PWSTR(command.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_SUSPENDED | CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
            Some(environment.as_ptr().cast()),
            PCWSTR(directory.as_ptr()),
            &startup,
            &mut info,
        )
    }
    .map_err(fail)?;
    let process = unsafe { OwnedHandle::from_raw_handle(info.hProcess.0) };
    let primary = unsafe { OwnedHandle::from_raw_handle(info.hThread.0) };
    if unsafe { AssignProcessToJobObject(raw(&job), raw(&process)) }.is_err() {
        // This particular handle was just returned by CreateProcessW and has never run.
        let _ = unsafe { TerminateProcess(raw(&process), 1) };
        return Err(StartError::Unavailable);
    }
    drop(reserved);
    if unsafe { ResumeThread(raw(&primary)) } == u32::MAX {
        return Err(StartError::Unavailable);
    }
    Ok(Child {
        job,
        process,
        pid: info.dwProcessId,
        mode,
        port,
        key,
        _assets: assets,
    })
}

pub(super) fn listener_owner(port: u16) -> Option<u32> {
    let mut len = 0u32;
    // SAFETY: AF_INET is 2; the first call only queries the number of bytes.
    let outcome =
        unsafe { GetExtendedTcpTable(None, &mut len, false, 2, TCP_TABLE_OWNER_PID_LISTENER, 0) };
    if outcome != ERROR_INSUFFICIENT_BUFFER.0 || !(4..=1024 * 1024).contains(&len) {
        return None;
    }
    let mut data = vec![0u8; len as usize];
    let outcome = unsafe {
        GetExtendedTcpTable(
            Some(data.as_mut_ptr().cast()),
            &mut len,
            false,
            2,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    if outcome != 0 || len as usize > data.len() {
        return None;
    }
    parse_listener_rows(&data[..len as usize], port)
}

fn parse_listener_rows(data: &[u8], port: u16) -> Option<u32> {
    let (header, rows) = data.split_at_checked(4)?;
    let count = u32::from_ne_bytes(header.try_into().ok()?) as usize;
    let row_size = size_of::<MIB_TCPROW_OWNER_PID>();
    let rows = rows.get(..count.checked_mul(row_size)?)?;
    let mut owner = None;
    for bytes in rows.chunks_exact(row_size) {
        // SAFETY: a complete C row of integer fields; the byte buffer need not be aligned.
        let row = unsafe {
            bytes
                .as_ptr()
                .cast::<MIB_TCPROW_OWNER_PID>()
                .read_unaligned()
        };
        if u16::from_be(row.dwLocalPort as u16) != port {
            continue;
        }
        if row.dwLocalAddr.to_ne_bytes() != Ipv4Addr::LOCALHOST.octets() || owner.is_some() {
            return None;
        }
        owner = Some(row.dwOwningPid);
    }
    owner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admission_checks_both_physical_and_commit_headroom() {
        let required = LIGHTWEIGHT.startup_memory;
        assert!(
            MemorySample {
                physical: required,
                commit: required
            }
            .covers(required)
        );
        assert!(
            !MemorySample {
                physical: required - 1,
                commit: required
            }
            .covers(required)
        );
        assert!(
            !MemorySample {
                physical: required,
                commit: required - 1
            }
            .covers(required)
        );
        assert!(BALANCED.startup_memory > required);
    }

    #[test]
    fn listener_identity_requires_one_exact_ipv4_loopback_owner() {
        let row = |address: [u8; 4], pid: u32| {
            [
                2,
                u32::from_ne_bytes(address),
                u32::from(9931u16.to_be()),
                0,
                0,
                pid,
            ]
            .into_iter()
            .flat_map(u32::to_ne_bytes)
            .collect::<Vec<_>>()
        };
        let mut table = 1u32.to_ne_bytes().to_vec();
        table.extend(row([127, 0, 0, 1], 42));
        assert_eq!(parse_listener_rows(&table, 9931), Some(42));
        assert_eq!(parse_listener_rows(&table, 9932), None);
        assert_eq!(parse_listener_rows(&table[..table.len() - 1], 9931), None);
        let mut table = 2u32.to_ne_bytes().to_vec();
        table.extend(row([127, 0, 0, 1], 42));
        table.extend(row([0, 0, 0, 0], 43));
        assert_eq!(parse_listener_rows(&table, 9931), None);
    }

    #[test]
    fn runtime_pins_complete_hashes_for_portable_executable_and_libraries() {
        let lines: Vec<_> = RUNTIME_SHA256.lines().collect();
        assert!(lines.iter().any(|line| line.ends_with(" llama-server.exe")));
        assert!(
            lines
                .iter()
                .any(|line| line.ends_with(" llama-server-impl.dll"))
        );
        assert!(lines.iter().all(|line| {
            line.split_once(' ')
                .is_some_and(|(digest, _)| digest.len() == 64)
        }));
    }
}
