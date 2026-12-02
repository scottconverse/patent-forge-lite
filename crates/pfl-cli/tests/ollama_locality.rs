//! Real CLI entry point, synthetic HTTP doubles on ephemeral loopback ports only.
use std::{
    io::{Read, Write},
    net::TcpListener,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

struct Mock {
    base: String,
    chats: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Drop for Mock {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let result = self.worker.take().unwrap().join();
        if !thread::panicking() {
            result.unwrap();
        }
    }
}
fn server(local: bool) -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    listener.set_nonblocking(true).unwrap();
    let chats = Arc::new(AtomicUsize::new(0));
    let calls = chats.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let done = stop.clone();
    let worker = thread::spawn(move || {
        while !done.load(Ordering::SeqCst) {
            let (mut socket, _) = match listener.accept() {
                Ok(pair) => pair,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }
                Err(error) => panic!("{error}"),
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut bytes = Vec::new();
            let header_end = loop {
                let mut chunk = [0; 4096];
                let count = socket.read(&mut chunk).unwrap();
                if count == 0 {
                    break 0;
                }
                bytes.extend_from_slice(&chunk[..count]);
                if let Some(index) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    break index + 4;
                }
            };
            let header = String::from_utf8_lossy(&bytes[..header_end]).to_string();
            let length = header
                .lines()
                .find_map(|line| {
                    line.to_lowercase()
                        .strip_prefix("content-length:")
                        .and_then(|s| s.trim().parse::<usize>().ok())
                })
                .unwrap_or(0);
            while bytes.len() < header_end + length {
                let mut chunk = [0; 4096];
                let count = socket.read(&mut chunk).unwrap();
                if count == 0 {
                    break;
                }
                bytes.extend_from_slice(&chunk[..count]);
            }
            let route = header.split_whitespace().nth(1).unwrap_or("");
            let body = match route {
                "/api/show" if local => {
                    r#"{"details":{"format":"gguf"},"model_info":{"general.architecture":"llama","general.parameter_count":1000}}"#
                }
                "/api/show" => {
                    r#"{"remote_model":"ordinary-alias","remote_host":"https://cloud.invalid?key=DO-NOT-LOG"}"#
                }
                "/api/chat" => {
                    calls.fetch_add(1, Ordering::SeqCst);
                    "{\"message\":{\"content\":\"SYNTHETIC output\"},\"done\":true,\"done_reason\":\"stop\"}\n"
                }
                _ => r#"{"models":[{"name":"ordinary-alias"}]}"#,
            };
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
        }
    });
    Mock {
        base,
        chats,
        stop,
        worker: Some(worker),
    }
}

#[test]
fn cli_live_refuses_cloud_alias_before_inference_or_workspace_creation() {
    let mock = server(false);
    let temporary = tempfile::tempdir().unwrap();
    let workspace = temporary.path().join("not-created");
    let result = Command::new(env!("CARGO_BIN_EXE_pfl-cli"))
        .args([
            "live",
            "--endpoint",
            &mock.base,
            "--model",
            "ordinary-alias",
            "--workspace",
        ])
        .arg(&workspace)
        .output()
        .unwrap();
    assert!(!result.status.success());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(error.contains("locality"), "{error}");
    assert!(!error.contains("DO-NOT-LOG"));
    assert!(!workspace.exists());
    assert_eq!(mock.chats.load(Ordering::SeqCst), 0);
}

#[test]
fn cli_live_keeps_local_gguf_usable_for_all_nineteen_stages() {
    let mock = server(true);
    let temporary = tempfile::tempdir().unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_pfl-cli"))
        .args([
            "live",
            "--endpoint",
            &mock.base,
            "--model",
            "ordinary-alias",
            "--workspace",
        ])
        .arg(temporary.path().join("local"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(mock.chats.load(Ordering::SeqCst), 19);
    assert!(String::from_utf8_lossy(&result.stderr).contains("on_machine=true"));
}
