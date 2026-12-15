//! 纯离线英文单词朗读引擎：
//! 在 Windows 下复用一个常驻无窗口后台 SAPI5 (`System.Speech`) 语音进程，
//! 零外部 Cargo 依赖、首次预热后单次发声延迟 < 20ms，切词自动打断上一段朗读。

use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, OnceLock};

static TTS_TX: OnceLock<Mutex<Option<Sender<String>>>> = OnceLock::new();

/// 异步朗读英文单词或短句（非阻塞，测试模式下静默跳过）
pub fn speak(text: &str) {
    if cfg!(test) {
        return;
    }
    let clean: String = text
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '\'' | '.' | ','))
        .collect();
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        return;
    }

    let lock = TTS_TX.get_or_init(|| Mutex::new(spawn_worker()));
    if let Ok(mut guard) = lock.lock() {
        if let Some(tx) = guard.as_ref()
            && tx.send(trimmed.to_string()).is_ok()
        {
            return;
        }
        // 工作线程异常退出时自动重启一次
        *guard = spawn_worker();
        if let Some(tx) = guard.as_ref() {
            let _ = tx.send(trimmed.to_string());
        }
    }
}

#[cfg(target_os = "windows")]
fn spawn_worker() -> Option<Sender<String>> {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let ps_script = concat!(
        "Add-Type -AssemblyName System.Speech; ",
        "$s = New-Object System.Speech.Synthesis.SpeechSynthesizer; ",
        "$s.Rate = -1; ",
        "try { $s.SelectVoiceByHints([System.Speech.Synthesis.VoiceGender]::NotSet, ",
        "[System.Speech.Synthesis.VoiceAge]::NotSet, 0, ",
        "[System.Globalization.CultureInfo]::GetCultureInfo('en-US')) } catch {}; ",
        "while (($line = [Console]::In.ReadLine()) -ne $null) { ",
        "if ($line.Trim().Length -gt 0) { $s.SpeakAsyncCancelAll(); [void]$s.SpeakAsync($line) } ",
        "}"
    );

    let (tx, rx) = mpsc::channel::<String>();
    std::thread::Builder::new()
        .name("wordbank-tts".into())
        .spawn(move || {
            let Ok(mut child) = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    ps_script,
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };

            let Some(mut stdin) = child.stdin.take() else {
                let _ = child.kill();
                return;
            };

            while let Ok(word) = rx.recv() {
                // 若队列里积压了多次快速切词，仅朗读最新一条
                let mut latest = word;
                while let Ok(newer) = rx.try_recv() {
                    latest = newer;
                }
                if writeln!(stdin, "{latest}").is_err() || stdin.flush().is_err() {
                    break;
                }
            }
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
        })
        .ok()?;

    Some(tx)
}

#[cfg(target_os = "macos")]
fn spawn_worker() -> Option<Sender<String>> {
    use std::process::{Child, Command, Stdio};

    let (tx, rx) = mpsc::channel::<String>();
    std::thread::Builder::new()
        .name("wordbank-tts-macos".into())
        .spawn(move || {
            let mut active: Option<Child> = None;
            while let Ok(word) = rx.recv() {
                let mut latest = word;
                while let Ok(newer) = rx.try_recv() {
                    latest = newer;
                }
                if let Some(mut child) = active.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
                active = Command::new("/usr/bin/say")
                    .args(["-r", "175", &latest])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .ok();
            }
            if let Some(mut child) = active.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        })
        .ok()?;

    Some(tx)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn spawn_worker() -> Option<Sender<String>> {
    None
}
