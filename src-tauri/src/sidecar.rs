use rand::RngCore;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct SidecarManager {
    socket_path: PathBuf,
    token: String,
    child: Mutex<Option<Child>>,
}

impl SidecarManager {
    pub fn new(socket_path: PathBuf) -> Self {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let token = bytes.iter().map(|b| format!("{b:02x}")).collect();
        Self {
            socket_path,
            token,
            child: Mutex::new(None),
        }
    }

    pub fn spawn(&self, sidecar_dir: &Path, ollama_host: &str) -> Result<(), String> {
        if self.socket_path.exists() {
            let _ = fs::remove_file(&self.socket_path);
        }

        let python_bin = if Path::new("/opt/homebrew/bin/python3.12").exists() {
            "/opt/homebrew/bin/python3.12"
        } else {
            "python3"
        };

        let child = Command::new(python_bin)
            .arg("-m")
            .arg("luna_sidecar.main")
            .current_dir(sidecar_dir)
            .env("LUNA_IPC_SOCKET", &self.socket_path)
            .env("LUNA_IPC_TOKEN", &self.token)
            .env("LUNA_OLLAMA_HOST", ollama_host)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn Python sidecar: {e}"))?;

        if let Ok(mut guard) = self.child.lock() {
            *guard = Some(child);
        }

        // Wait up to 4s for UDS socket readiness
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(4) {
            if self.socket_path.exists() {
                if self.request("GET", "/health", None).is_ok() {
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(80));
        }

        Err("Python sidecar did not become ready on UDS within timeout".into())
    }

    pub fn request(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .map_err(|e| format!("UDS connect error: {e}"))?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(120)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

        let body_str = body.map(|v| v.to_string()).unwrap_or_default();
        let req = if body.is_some() {
            format!(
                "{method} {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                self.token,
                body_str.len(),
                body_str
            )
        } else {
            format!(
                "{method} {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
                self.token
            )
        };

        stream
            .write_all(req.as_bytes())
            .map_err(|e| format!("UDS write error: {e}"))?;

        let mut raw = String::new();
        stream
            .read_to_string(&mut raw)
            .map_err(|e| format!("UDS read error: {e}"))?;

        let (_, json_part) = raw
            .split_once("\r\n\r\n")
            .ok_or_else(|| "Malformed HTTP response from sidecar".to_string())?;

        serde_json::from_str::<Value>(json_part.trim())
            .map_err(|e| format!("Invalid JSON from sidecar: {e}"))
    }

    pub fn shutdown(&self) {
        let _ = self.request("POST", "/shutdown", Some(&serde_json::json!({})));
        std::thread::sleep(Duration::from_millis(150));
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        if self.socket_path.exists() {
            let _ = fs::remove_file(&self.socket_path);
        }
    }
}

impl Drop for SidecarManager {
    fn drop(&mut self) {
        self.shutdown();
    }
}
