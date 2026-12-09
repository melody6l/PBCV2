use std::{
    env,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use tauri::{Manager, RunEvent};
use url::Url;

#[derive(Default)]
struct BackendProcess(Mutex<Option<Child>>);

fn reserve_local_port() -> Result<u16, String> {
    TcpListener::bind(("127.0.0.1", 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|error| format!("无法分配本地端口：{error}"))
}

#[cfg(debug_assertions)]
fn backend_command(port: u16) -> Result<Command, String> {
    let project_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| "无法定位项目目录".to_string())?
        .to_path_buf();
    let python = env::var("PBC_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let mut command = Command::new(python);
    command
        .current_dir(&project_root)
        .arg(project_root.join("app.py"))
        .args(["--desktop", "--host", "127.0.0.1", "--port"])
        .arg(port.to_string());
    Ok(command)
}

#[cfg(not(debug_assertions))]
fn backend_command(port: u16, app: &tauri::App) -> Result<Command, String> {
    let executable_name = if cfg!(target_os = "windows") {
        "pbc-backend.exe"
    } else {
        "pbc-backend"
    };
    let executable = app
        .path()
        .resource_dir()
        .map_err(|error| format!("无法定位应用资源目录：{error}"))?
        .join("backend")
        .join(executable_name);
    if !executable.is_file() {
        return Err(format!("未找到 Python 后端：{}", executable.display()));
    }
    let mut command = Command::new(executable);
    command.args(["--desktop", "--host", "127.0.0.1", "--port"]);
    command.arg(port.to_string());
    Ok(command)
}

fn health_check(port: u16) -> bool {
    let Ok(mut stream) = TcpStream::connect_timeout(
        &format!("127.0.0.1:{port}").parse().expect("valid local address"),
        Duration::from_millis(300),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let request = format!(
        "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut response = String::new();
    stream.read_to_string(&mut response).is_ok()
        && response.starts_with("HTTP/1.1 200")
        && response.contains("\"status\":\"ok\"")
}

fn show_startup_error(window: &tauri::WebviewWindow, message: &str) {
    let encoded = serde_json::to_string(message).unwrap_or_else(|_| "\"后端启动失败\"".into());
    let script = format!(
        "document.querySelector('p').textContent={encoded};document.querySelector('.spinner').style.display='none';"
    );
    let _ = window.eval(&script);
}

pub fn run() {
    let app = tauri::Builder::default()
        .manage(BackendProcess::default())
        .setup(|app| {
            let port = reserve_local_port()?;

            #[cfg(debug_assertions)]
            let mut command = backend_command(port)?;
            #[cfg(not(debug_assertions))]
            let mut command = backend_command(port, app)?;

            command
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .env("PYTHONUNBUFFERED", "1");
            let child = command
                .spawn()
                .map_err(|error| format!("无法启动 Python 后端：{error}"))?;
            *app.state::<BackendProcess>().0.lock().unwrap() = Some(child);

            let window = app
                .get_webview_window("main")
                .ok_or_else(|| "无法取得主窗口".to_string())?;
            thread::spawn(move || {
                let deadline = Instant::now() + Duration::from_secs(30);
                while Instant::now() < deadline {
                    if health_check(port) {
                        let target = Url::parse(&format!("http://127.0.0.1:{port}/"))
                            .expect("valid backend URL");
                        if let Err(error) = window.navigate(target) {
                            show_startup_error(&window, &format!("无法打开应用页面：{error}"));
                        }
                        return;
                    }
                    thread::sleep(Duration::from_millis(200));
                }
                show_startup_error(&window, "Python 后端未能在 30 秒内启动，请查看终端日志。");
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");

    app.run(|app_handle, event| {
        if matches!(event, RunEvent::Exit) {
            if let Some(mut child) = app_handle
                .state::<BackendProcess>()
                .0
                .lock()
                .unwrap()
                .take()
            {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    });
}
