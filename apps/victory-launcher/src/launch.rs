//! Starts the locally built runtime directly for gameplay and shader translation.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

use crate::settings::{FrameGen, Settings, Upscaler};

/// No window for the game and helper processes: the launcher shows their output itself.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// What the background work tells the window.
pub enum Event {
    Line(String),
    GameEnded(Option<i32>),
    ToolDone,
}

/// Whether `dir` is a game folder (holds `game_scarlett_master.exe`).
pub fn is_game_dir(dir: &str) -> bool {
    !dir.trim().is_empty()
        && Path::new(dir.trim())
            .join("game_scarlett_master.exe")
            .is_file()
}

/// The game's variables for these settings: exactly the configuration (each name
/// once, the value that counts), then the game folder. Nothing hidden is added: the
/// paths and the F1 switch are set in [`runtime`].
pub fn environment(s: &Settings) -> Vec<(String, String)> {
    let mut env = crate::config::effective(&s.config);
    env.push(("VICTORY_GAME_DIR".into(), s.game_dir.trim().into()));
    env
}

/// Whether OptiScaler is needed (DLSS through it, or its frame generation). Not with DLSS
/// Frame Generation or native DLSS through Streamline: OptiScaler stands in for the system's
/// DXGI, which Streamline's proxies must not meet.
pub fn needs_optiscaler(s: &Settings) -> bool {
    s.framegen() != FrameGen::Dlss && s.upscaler() != Upscaler::DlssNative
        && (s.upscaler() == Upscaler::DlssOptiScaler || s.framegen() == FrameGen::OptiScaler)
}

/// Sets Streamline up (`tools\setup-streamline.ps1`: downloaded and checked on first use);
/// whether DLSS Frame Generation can be asked for.
fn streamline(root: &Path, out: &Sender<Event>) -> bool {
    let script = root.join("tools").join("setup-streamline.ps1");
    if !script.is_file() {
        let _ = out.send(Event::Line(
            "tools\\setup-streamline.ps1 is missing: starting without DLSS Frame Generation."
                .into(),
        ));
        return false;
    }
    let _ = out.send(Event::Line(
        "Checking NVIDIA Streamline (the first time it is downloaded, 276 MB)...".into(),
    ));
    let result = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script)
        .current_dir(root)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match result {
        Ok(o) => {
            for line in String::from_utf8_lossy(&o.stdout)
                .lines()
                .chain(String::from_utf8_lossy(&o.stderr).lines())
            {
                if !line.trim().is_empty() {
                    let _ = out.send(Event::Line(line.to_string()));
                }
            }
            o.status.success()
        }
        Err(e) => {
            let _ = out.send(Event::Line(format!(
                "Streamline setup could not run ({e}): starting without DLSS Frame Generation."
            )));
            false
        }
    }
}

/// Sets OptiScaler up (`tools\setup-dlss.ps1`: downloaded and checked on first use) and gives the
/// variables that start the game through it; `None` (and why, to `out`) if it cannot be: the game
/// then starts with FSR as before.
fn optiscaler(root: &Path, s: &Settings, out: &Sender<Event>) -> Option<Vec<(String, String)>> {
    let script = root.join("tools").join("setup-dlss.ps1");
    if !script.is_file() {
        let _ = out.send(Event::Line(
            "tools\\setup-dlss.ps1 is missing: starting with FSR.".into(),
        ));
        return None;
    }
    let upscaler = if s.upscaler() == Upscaler::DlssOptiScaler {
        "dlss"
    } else {
        "fsr31"
    };
    let mut args = [
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(script.display().to_string());
    args.extend(["-Upscaler".into(), upscaler.into()]);
    if s.framegen() == FrameGen::OptiScaler && s.framegen_at_start {
        args.push("-FrameGen".into());
    }
    let _ = out.send(Event::Line(format!(
        "Setting up OptiScaler ({upscaler})..."
    )));
    let result = Command::new("powershell")
        .args(&args)
        .current_dir(root)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let output = match result {
        Ok(o) => o,
        Err(e) => {
            let _ = out.send(Event::Line(format!(
                "OptiScaler setup could not run ({e}): starting with FSR."
            )));
            return None;
        }
    };
    for line in String::from_utf8_lossy(&output.stdout)
        .lines()
        .chain(String::from_utf8_lossy(&output.stderr).lines())
    {
        if !line.trim().is_empty() {
            let _ = out.send(Event::Line(line.to_string()));
        }
    }
    match output.status.code() {
        Some(0) => {}
        Some(3) => {
            let _ = out.send(Event::Line(
                "No DLSS library found on this PC: starting with FSR.".into(),
            ));
            return None;
        }
        code => {
            let _ = out.send(Event::Line(format!(
                "OptiScaler setup failed (code {code:?}): starting with FSR."
            )));
            return None;
        }
    }
    let dlss = root.join("dlss");
    Some(vec![
        (
            "VICTORY_RUNNER".into(),
            dlss.join("victory.exe").display().to_string(),
        ),
        (
            "VICTORY_FSR_DLL".into(),
            dlss.join("amd_fidelityfx_dx12.dll").display().to_string(),
        ),
        ("VICTORY_FG_CAPTION".into(), "1".into()),
    ])
}

/// The game's executable the launcher runs its own commands with.
fn runner(root: &Path) -> PathBuf {
    root.join("bin").join("victory.exe")
}

pub fn verify(root: &Path) -> io::Result<()> {
    for args in [["run", "--help"], ["shaders", "--help"]] {
        let result = Command::new(runner(root))
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()?;
        if !result.status.success() {
            return Err(io::Error::other(
                String::from_utf8_lossy(&result.stderr).into_owned(),
            ));
        }
        let stdout = String::from_utf8_lossy(&result.stdout);
        let option = if args[0] == "run" {
            "--execute"
        } else {
            "--jobs"
        };
        if !stdout.contains(option) {
            return Err(io::Error::other(format!(
                "Runtime is missing {} {option}",
                args[0]
            )));
        }
    }
    println!("Runtime verified in {}", root.display());
    Ok(())
}
/// Whether this install's victory.exe knows `smooth-motion` (builds from 2026-11-27 on).
pub fn smooth_motion_available(root: &Path) -> bool {
    Command::new(runner(root))
        .args(["smooth-motion", "status"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Smooth Motion on (as administrator: the driver takes its API setting only from one) or off.
fn smooth_motion(root: &Path, on: bool, out: &Sender<Event>) -> bool {
    let exe = runner(root);
    let status = if on {
        let _ = out.send(Event::Line(
            "Turning NVIDIA Smooth Motion on (Windows asks for administrator rights)...".into(),
        ));
        let command = format!(
            "try {{ $p = Start-Process -FilePath '{}' -ArgumentList 'smooth-motion','on' -Verb RunAs -Wait -PassThru -WindowStyle Hidden; exit $p.ExitCode }} catch {{ exit 1 }}",
            exe.display().to_string().replace('\'', "''")
        );
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &command])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
    } else {
        Command::new(&exe)
            .args(["smooth-motion", "off"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
    };
    let ok = status.is_ok_and(|s| s.success());
    let _ = out.send(Event::Line(match (on, ok) {
        (true, true) => "Smooth Motion is on for this session.".into(),
        (true, false) => {
            "Smooth Motion could not be turned on (the prompt was declined?): starting without it."
                .into()
        }
        (false, true) => "Smooth Motion is off again.".into(),
        (false, false) => {
            "Smooth Motion could not be turned off: run `bin\\victory.exe smooth-motion off`."
                .into()
        }
    }));
    ok
}

/// The game's command: the configuration exactly ([`environment`]), the launcher's
/// folders, and the tools' own variables (`overrides`: OptiScaler's DLL). Nothing
/// else reaches the game: `VICTORY_*` variables of the launcher's own environment are
/// removed, no hidden launch defaults are passed, and the game does not read the old
/// F1 menu's file (`VICTORY_SETTINGS_MENU=0`), so what the page shows is what runs.
fn runtime(
    root: &Path,
    settings: &Settings,
    runtime: &Path,
    overrides: &[(String, String)],
) -> Command {
    let mut cmd = Command::new(runtime);
    cmd.current_dir(root);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().to_ascii_uppercase().starts_with("VICTORY_") {
            cmd.env_remove(name);
        }
    }
    let env = environment(settings);
    // The PC FSR DLL: the configuration's, else the install's `fsr` folder's when it is
    // there (issue #3: an empty folder made every FidelityFX call fail).
    if !env.iter().any(|(name, _)| name == "VICTORY_FSR_DLL")
        && settings.upscaler() != Upscaler::Off
        && let Some(fsr) = installed_fsr_dll(root)
    {
        cmd.env("VICTORY_FSR_DLL", fsr);
    }
    cmd.envs(env)
        .envs(overrides.iter().cloned())
        .env("VICTORY_CACHE_DIR", root.join("cache"))
        .env("VICTORY_DATA_DIR", root.join("data"))
        .env("VICTORY_SETTINGS_MENU", "0");
    cmd
}

/// The install's PC FidelityFX DLL, if it has one.
fn installed_fsr_dll(root: &Path) -> Option<PathBuf> {
    Some(root.join("fsr").join("amd_fidelityfx_upscaler_dx12.dll")).filter(|p| p.is_file())
}

fn log_path(root: &Path, kind: &str) -> io::Result<PathBuf> {
    let log = root.join("logs");
    fs::create_dir_all(&log)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_millis();
    Ok(log.join(format!("{kind}-{stamp}-{}.log", std::process::id())))
}

/// Whether the variable `key` changes how shaders are translated: the switches
/// the runtime puts in its shader cache key (`crates/victory-gpu/src/shader_cache.rs`,
/// with `victory_shader::emit::group_sync` and `shader_opt`).
fn translation_switch(key: &std::ffi::OsStr) -> bool {
    const SWITCHES: &[&str] = &[
        "VICTORY_WAVE_WIDE", "VICTORY_WAVE_DEEP_SKIPS", "VICTORY_WAVE_OWN_BITS", "VICTORY_WAVE_LOCAL",
        "VICTORY_WAVE64_PAIRED", "VICTORY_THREAD_TICKET", "VICTORY_PAIRED_EXCLUDE", "VICTORY_BVH_MISS",
        "VICTORY_F16_NEAREST", "VICTORY_HELPER_OWN", "VICTORY_FIRSTLANE_OWN", "VICTORY_FIRST_HALF",
        "VICTORY_STRICT_JOINS", "VICTORY_MESH_OUTPUT_STRICT", "VICTORY_BVH_FENCES", "VICTORY_BVH_BOUNDS",
        "VICTORY_GROUP_SYNC", "VICTORY_SHADER_OPT", "VICTORY_BVH_BUILDER",
    ];
    let key = key.to_string_lossy();
    SWITCHES.iter().any(|s| key.eq_ignore_ascii_case(s))
}

fn shaders(root: &Path, settings: &Settings, force: bool, out: &Sender<Event>) -> io::Result<()> {
    let pack = Path::new(settings.game_dir.trim()).join("shaders.rpf");
    let meta = fs::metadata(&pack)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", pack.display())))?;
    if !meta.is_file() || meta.len() == 0 {
        return Err(io::Error::other(format!(
            "No shader archive at {}",
            pack.display()
        )));
    }
    let exe = runner(root);
    let mut cmd = runtime(root, settings, &exe, &[]);
    let mut stamp = format!(
        "{:?}|{}|{:?}|{:?}\n",
        pack,
        meta.len(),
        meta.modified()?,
        fs::metadata(&exe)?.modified()?
    );
    // Only the switches that change translated shaders (the runtime's own cache key,
    // `crates/victory-gpu/src/shader_cache.rs`) start a new warm-up: a change to any
    // other Game Option, such as VSync or a skipped effect, does not.
    for (key, value) in cmd.get_envs().filter(|(key, value)| value.is_some() && translation_switch(key)) {
        use std::fmt::Write as _;
        let _ = writeln!(stamp, "{key:?}={value:?}");
    }
    let marker = root.join("cache/shaders-ahead.txt");
    if !force
        && root.join("cache/shaders").is_dir()
        && fs::read_to_string(&marker).is_ok_and(|v| v == stamp)
    {
        return Ok(());
    }
    let log = log_path(root, "warm")?;
    let _ = out.send(Event::Line(format!(
        "Translating {} with 6 workers. Diagnostics: {}",
        pack.file_name().unwrap_or_default().to_string_lossy(),
        log.display()
    )));
    cmd.args(["shaders", "--jobs", "6"])
        .arg(&pack)
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(File::create(&log)?);
    let mut child = cmd.spawn()?;
    let stream = child.stdout.take().expect("shader output is piped");
    let mut cached_shader_count = None;
    for line in BufReader::new(stream).lines() {
        let line = line?;
        if line.contains("shaders in the cache") {
            cached_shader_count = line
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<usize>().ok());
        }
        let _ = out.send(Event::Line(line));
    }
    let status = child.wait()?;
    if !status.success() || cached_shader_count == Some(0) {
        return Err(io::Error::other(format!(
            "Shader warm-up ended with {status}, cached shader count {cached_shader_count:?}. See {}",
            log.display()
        )));
    }
    fs::create_dir_all(root.join("cache"))?;
    fs::write(marker, stamp)
}

fn windows_build() -> Option<u32> {
    let reg = PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/reg.exe");
    let value = Command::new(reg)
        .args([
            "query",
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "/v",
            "CurrentBuildNumber",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !value.status.success() {
        return None;
    }
    String::from_utf8_lossy(&value.stdout)
        .split_whitespace()
        .last()?
        .parse()
        .ok()
}

fn prepare_agility(root: &Path, settings: &Settings, exe: &Path, out: &Sender<Event>) {
    // VICTORY_AGILITY: 1 always, 0 never, not set: Windows 10 only.
    let agility = crate::config::get(&settings.config, "VICTORY_AGILITY").map(str::trim);
    if agility == Some("0") || (agility != Some("1") && windows_build().is_some_and(|build| build >= 22000)) {
        return;
    }
    let bin = exe.parent().unwrap_or(root);
    if bin.join("D3D12/D3D12Core.dll").is_file() {
        return;
    }
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
    ])
    .arg(root.join("tools/setup-agility.ps1"))
    .arg("-Bin")
    .arg(bin)
    .creation_flags(CREATE_NO_WINDOW);
    if agility == Some("1") {
        cmd.env("VICTORY_AGILITY", "1");
    } else {
        cmd.env_remove("VICTORY_AGILITY");
        // The embedded helper checks the Windows version before downloading.
        cmd.arg("-Quiet");
    }
    if let Ok(output) = cmd.output() {
        for line in String::from_utf8_lossy(&output.stdout)
            .lines()
            .chain(String::from_utf8_lossy(&output.stderr).lines())
        {
            if !line.trim().is_empty() {
                let _ = out.send(Event::Line(line.to_owned()));
            }
        }
    }
}

pub fn play(root: PathBuf, settings: Settings, out: Sender<Event>) {
    std::thread::spawn(move || {
        let result = play_inner(&root, &settings, &out);
        match result {
            Ok(code) => {
                let _ = out.send(Event::GameEnded(code));
            }
            Err(error) => {
                let _ = out.send(Event::Line(error.to_string()));
                let _ = out.send(Event::GameEnded(Some(1)));
            }
        }
    });
}

fn play_inner(root: &Path, s: &Settings, out: &Sender<Event>) -> io::Result<Option<i32>> {
    // The configuration must be valid: the game gets exactly what it says.
    let errors: Vec<String> = crate::config::check(&s.config)
        .into_iter()
        .filter(|i| i.severity == crate::config::Severity::Error)
        .map(|i| format!("line {}: {}", i.line, i.text))
        .collect();
    if !errors.is_empty() {
        return Err(io::Error::other(format!(
            "The game configuration has errors (Game Options): {}",
            errors.join("; ")
        )));
    }
    let _lock = lock_runtime(root)?;
    crate::payload::install(root)?;
    let game = Path::new(s.game_dir.trim()).join("game_scarlett_master.exe");
    if !game.is_file() {
        return Err(io::Error::other(format!(
            "Game executable missing: {}",
            game.display()
        )));
    }
    let mut exe = runner(root);
    prepare_agility(root, s, &exe, out);
    if let Err(error) = shaders(root, s, false, out) {
        let _ = out.send(Event::Line(format!(
            "{error} Starting with on-demand shader translation."
        )));
    }

    let mut overrides = Vec::new();
    if needs_optiscaler(s)
        && let Some(options) = optiscaler(root, s, out)
    {
        exe = root.join("dlss/victory.exe");
        overrides.extend(
            options
                .into_iter()
                .filter(|(name, _)| name != "VICTORY_RUNNER"),
        );
        prepare_agility(root, s, &exe, out);
    }
    // Native DLSS and DLSS Frame Generation come from the configuration itself
    // (its variables reach the game as they are); Streamline is set up for them.
    let native_fg = crate::settings::framegen_on(&s.config);
    let native_dlss = crate::settings::dlss_on(&s.config);
    if (native_fg || native_dlss)
        && (s.upscaler() == Upscaler::DlssOptiScaler || s.framegen() == FrameGen::OptiScaler)
    {
        return Err(io::Error::other("Choose either native Streamline or OptiScaler for this launch."));
    }
    if (native_fg || native_dlss) && streamline(root, out) {
        let _ = out.send(Event::Line("Requested native Streamline features. The runtime log reports what the driver enabled.".into()));
    }

    let log = log_path(root, "run")?;
    let file = File::create(&log)?;
    let _ = out.send(Event::Line(format!(
        "Starting the game. Log: {}",
        log.display()
    )));
    let mut cmd = runtime(root, s, &exe, &overrides);
    let console = cmd
        .get_envs()
        .find_map(|(name, value)| {
            name.eq_ignore_ascii_case("VICTORY_CONSOLE")
                .then_some(value)
                .flatten()
        })
        .and_then(|value| value.to_str())
        .unwrap_or("series-s")
        .to_owned();
    // No console window: the game writes its log to the file as before, and the
    // launcher shows the file's lines in Messages as they are written. (A file,
    // not a pipe: closing the launcher must not break the game's output.)
    cmd.arg("run")
        .arg(&game)
        .args(["--console", &console, "--execute"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stderr(file.try_clone()?)
        .stdout(file);
    let smooth = s.framegen() == FrameGen::SmoothMotion && smooth_motion(root, true, out);
    let result = cmd.spawn().and_then(|mut child| follow_log(&log, &mut child, out));
    if smooth {
        smooth_motion(root, false, out);
    }
    let status = result?;
    if !status.success() {
        let _ = out.send(Event::Line(format!(
            "Runtime exited with {status}. See {}",
            log.display()
        )));
    }
    Ok(status.code())
}

/// Sends each line `child` writes to `log` to the window until it exits; its status.
fn follow_log(
    log: &Path,
    child: &mut std::process::Child,
    out: &Sender<Event>,
) -> io::Result<std::process::ExitStatus> {
    use std::io::Read;
    let mut reader = File::open(log)?;
    let mut pending = Vec::new();
    let mut chunk = vec![0u8; 64 * 1024];
    let mut drain = |reader: &mut File, pending: &mut Vec<u8>| -> io::Result<()> {
        loop {
            let n = reader.read(&mut chunk)?;
            if n == 0 {
                return Ok(());
            }
            pending.extend_from_slice(&chunk[..n]);
            while let Some(end) = pending.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = pending.drain(..=end).collect();
                let text = plain(&String::from_utf8_lossy(&line));
                if !text.trim().is_empty() {
                    let _ = out.send(Event::Line(text));
                }
            }
        }
    };
    loop {
        drain(&mut reader, &mut pending)?;
        if let Some(status) = child.try_wait()? {
            drain(&mut reader, &mut pending)?;
            let rest = plain(&String::from_utf8_lossy(&pending));
            if !rest.trim().is_empty() {
                let _ = out.send(Event::Line(rest));
            }
            return Ok(status);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}

/// A log line without its terminal colour codes (`ESC [ ... letter`) and line end.
fn plain(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        if c != '\r' && c != '\n' {
            text.push(c);
        }
    }
    text
}

pub fn warm(root: PathBuf, s: Settings, out: Sender<Event>) {
    std::thread::spawn(move || {
        let result = (|| {
            let _lock = lock_runtime(&root)?;
            crate::payload::install(&root)?;
            prepare_agility(&root, &s, &runner(&root), &out);
            shaders(&root, &s, true, &out)
        })();
        let _ = out.send(Event::Line(match result {
            Ok(()) => "Shader cache ready.".into(),
            Err(error) => error.to_string(),
        }));
        let _ = out.send(Event::ToolDone);
    });
}

fn lock_runtime(root: &Path) -> io::Result<File> {
    fs::create_dir_all(root)?;
    let file = File::options()
        .read(true)
        .append(true)
        .create(true)
        .open(root.join("runtime.lock"))?;
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => io::Error::other(
            "Another standalone launcher task is active. Wait for it or close the game.",
        ),
        std::fs::TryLockError::Error(error) => error,
    })?;
    Ok(file)
}

// Also detect a game left open by an older launcher that does not hold the runtime lock.
fn require_game_closed(root: &Path) -> io::Result<()> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::{ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };

    let root = root.canonicalize()?;
    // SAFETY: Check handles before taking ownership and use initialized Win32 output buffers.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = OwnedHandle::from_raw_handle(snapshot);
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snapshot.as_raw_handle(), &mut entry);
        let mut image = vec![0; 32_768];
        while more != 0 {
            let name_len = entry
                .szExeFile
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..name_len])
                .eq_ignore_ascii_case("victory.exe")
            {
                let process =
                    OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, entry.th32ProcessID);
                if !process.is_null() {
                    let process = OwnedHandle::from_raw_handle(process);
                    let mut len = image.len() as u32;
                    if QueryFullProcessImageNameW(
                        process.as_raw_handle(),
                        0,
                        image.as_mut_ptr(),
                        &mut len,
                    ) != 0
                    {
                        let path = PathBuf::from(OsString::from_wide(&image[..len as usize]));
                        if path
                            .canonicalize()
                            .is_ok_and(|path| path.starts_with(&root))
                        {
                            return Err(io::Error::other(
                                "Close the standalone game before importing a save.",
                            ));
                        }
                    }
                }
            }
            more = Process32NextW(snapshot.as_raw_handle(), &mut entry);
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
            Ok(())
        } else {
            Err(error)
        }
    }
}

/// Import Story Mode slots from a folder or ZIP without running a script.
pub fn import_save(root: PathBuf, source: PathBuf, out: Sender<Event>) {
    std::thread::spawn(move || {
        let result = (|| {
            let _lock = lock_runtime(&root)?;
            require_game_closed(&root)?;
            crate::saves::import(&root, &source)
        })();
        match result {
            Ok(imported) => {
                if imported.player_added {
                    let _ = out.send(Event::Line(
                        "Installed the supplied Player container for this new profile.".into(),
                    ));
                }
                if let Some(backup) = imported.backup {
                    let _ = out.send(Event::Line(format!(
                        "Backed up existing saves to {}",
                        backup.display()
                    )));
                }
                let _ = out.send(Event::Line(format!(
                    "Imported Story Mode slots: {}",
                    imported.slots.join(", ")
                )));
            }
            Err(error) => {
                let _ = out.send(Event::Line(format!("Save import failed: {error}")));
            }
        }
        let _ = out.send(Event::ToolDone);
    });
}

/// Whether Resizable BAR is on: nvidia-smi's BAR1 total (256 MiB: off).
pub fn check_rebar(out: Sender<Event>) {
    std::thread::spawn(move || {
        let smi = std::env::var("SystemRoot")
            .map(|r| PathBuf::from(r).join("System32").join("nvidia-smi.exe"))
            .unwrap_or_default();
        let text = Command::new(smi)
            .args(["-q", "-d", "MEMORY"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let mut in_bar = false;
        let mut total = None;
        for line in text.lines() {
            if line.contains("BAR1") {
                in_bar = true;
            } else if in_bar && line.trim_start().starts_with("Total") {
                total = line.split(':').nth(1).map(|v| v.trim().to_string());
                break;
            }
        }
        let _ = out.send(Event::Line(match total {
            Some(t) if t.starts_with("256 ") => format!(
                "Resizable BAR looks OFF (BAR1 {t}). Turn it on in your BIOS for a big speed-up."
            ),
            Some(t) => format!("Resizable BAR is ON (BAR1 {t})."),
            None => {
                "Could not read the BAR size (nvidia-smi not found: not an NVIDIA card?).".into()
            }
        }));
        let _ = out.send(Event::ToolDone);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Preset;

    #[test]
    fn standalone_import_reports_completion_and_uses_the_native_save_path() {
        let root = tempfile::tempdir().unwrap();
        let source = tempfile::tempdir().unwrap();
        let slot = source.path().join("SARC0002~abc");
        fs::create_dir(&slot).unwrap();
        fs::write(slot.join("slot.bin"), b"test save").unwrap();

        let (send, receive) = std::sync::mpsc::channel();
        import_save(root.path().to_path_buf(), source.path().to_path_buf(), send);
        let timeout = std::time::Duration::from_secs(10);
        assert!(matches!(
            receive.recv_timeout(timeout).unwrap(),
            Event::Line(message) if message == "Imported Story Mode slots: SARC0002~abc"
        ));
        assert!(matches!(
            receive.recv_timeout(timeout).unwrap(),
            Event::ToolDone
        ));
    }

    #[test]
    fn runtime_lock_excludes_other_launcher_tasks() {
        let root = tempfile::tempdir().unwrap();
        let lock = lock_runtime(root.path()).unwrap();
        assert!(lock_runtime(root.path()).is_err());
        drop(lock);
        assert!(lock_runtime(root.path()).is_ok());
    }

    #[test]
    fn upscaling_off_renders_at_full_size_without_fsr() {
        let mut s = Settings { game_dir: r"D:\game".into(), ..Settings::default() };
        s.set_upscaler(Upscaler::Off);
        let root = Path::new("C:/isolated");
        let cmd = runtime(root, &s, &runner(root), &[]);
        let vars = cmd.get_envs().collect::<std::collections::HashMap<_, _>>();
        let get = |name: &str| vars.get(std::ffi::OsStr::new(name)).copied().flatten();
        assert_eq!(get("VICTORY_OWN_UPSCALER"), Some(std::ffi::OsStr::new("1")));
        assert_eq!(get("VICTORY_RENDER_SCALE"), Some(std::ffi::OsStr::new("1.0")));
        assert_eq!(get("VICTORY_FSR_DLL"), None);
        s.set_upscaler(Upscaler::Fsr);
        let cmd = runtime(root, &s, &runner(root), &[]);
        assert!(cmd.get_envs().any(|(k, v)| k == "VICTORY_RENDER_SCALE" && v == Some(std::ffi::OsStr::new("0.5"))));
        assert!(!cmd.get_envs().any(|(k, v)| k == "VICTORY_OWN_UPSCALER" && v.is_some()));
    }

    #[test]
    fn only_translation_switches_start_a_new_shader_warm_up() {
        use std::ffi::OsStr;
        assert!(translation_switch(OsStr::new("VICTORY_F16_NEAREST")));
        assert!(translation_switch(OsStr::new("victory_wave64_paired")));
        for other in ["VICTORY_VSYNC", "VICTORY_SKIP_SHADOWS", "VICTORY_RENDER_SCALE", "VICTORY_TEXTURE_DROP_LEVELS"] {
            assert!(!translation_switch(OsStr::new(other)), "{other}");
        }
    }

    #[test]
    fn log_lines_lose_their_colour_codes() {
        assert_eq!(
            plain("\u{1b}[2m2026-11-28T21:46:55Z\u{1b}[0m \u{1b}[33m WARN\u{1b}[0m victory_gpu: no host texture\r\n"),
            "2026-11-28T21:46:55Z  WARN victory_gpu: no host texture"
        );
        assert_eq!(plain("plain line\n"), "plain line");
    }

    #[test]
    fn the_game_log_reaches_the_window_as_it_is_written() {
        let dir = std::env::temp_dir().join(format!("vu-follow-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let log = dir.join("run.log");
        let file = File::create(&log).unwrap();
        let (send, receive) = std::sync::mpsc::channel();
        let mut child = Command::new("cmd")
            .args(["/C", "echo first& echo \u{1b}[33msecond\u{1b}[0m"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(file)
            .spawn()
            .unwrap();
        let status = follow_log(&log, &mut child, &send).unwrap();
        assert!(status.success());
        let lines: Vec<String> = receive.try_iter().filter_map(|e| match e { Event::Line(l) => Some(l), _ => None }).collect();
        assert_eq!(lines, ["first", "second"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_game_gets_exactly_the_configuration() {
        let mut s = Settings { game_dir: r"D:\game".into(), ..Settings::default() };
        s.config = "VICTORY_RELAY=1\nVICTORY_THIN=0\nVICTORY_KEYS=0:Enter\nVICTORY_CACHE_DIR=D:\\game\nVICTORY_THIN=1\nMY_TOOL=on\n".into();
        let root = Path::new("C:/isolated");
        let exe = runner(root);
        // SAFETY: a test of our own; nothing else here reads this variable.
        unsafe { std::env::set_var("VICTORY_AMBIENT", "9") };
        let cmd = runtime(root, &s, &exe, &[]);
        unsafe { std::env::remove_var("VICTORY_AMBIENT") };
        let vars = cmd.get_envs().collect::<std::collections::HashMap<_, _>>();
        let get = |name: &str| vars.get(std::ffi::OsStr::new(name)).copied().flatten().map(|v| v.to_string_lossy().into_owned());
        assert_eq!(cmd.get_program(), exe.as_os_str());
        assert_eq!(get("VICTORY_RELAY").as_deref(), Some("1"));
        assert_eq!(get("VICTORY_THIN").as_deref(), Some("1"));
        assert_eq!(get("MY_TOOL").as_deref(), Some("on"));
        assert_eq!(get("VICTORY_CACHE_DIR"), Some(root.join("cache").display().to_string()));
        assert_eq!(get("VICTORY_SETTINGS_MENU").as_deref(), Some("0"));
        assert_eq!(get("VICTORY_KEYS"), None);
        assert_eq!(get("VICTORY_LAUNCH_DEFAULTS"), None);
        // Inherited from the launcher's environment: removed, not passed.
        assert!(vars.get(std::ffi::OsStr::new("VICTORY_AMBIENT")).is_some_and(|v| v.is_none()));
    }

    #[test]
    fn presets_reach_the_game() {
        let mut s = Settings { game_dir: r"D:\game".into(), ..Settings::default() };
        s.apply(Preset::MaxPerformance);
        let env = environment(&s);
        assert!(env.contains(&("VICTORY_SYNC_IN_PLACE".into(), "1".into())));
        assert!(env.contains(&("VICTORY_SYNC_FINE".into(), "1".into())));
        assert!(env.contains(&("VICTORY_GAME_DIR".into(), r"D:\game".into())));
        s.apply(Preset::Quality);
        let env = environment(&s);
        assert!(!env.iter().any(|(k, _)| k == "VICTORY_RENDER_SCALE" || k == "VICTORY_QUALITY"));
        assert!(env.contains(&("VICTORY_FRAME_INTERVAL_MS".into(), "16.667".into())));
    }
}
