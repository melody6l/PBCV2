# Tauri 试验版

当前方案用 Tauri 作为桌面窗口，继续复用 Flask 页面和全部 Python 业务逻辑。

## macOS 开发启动

需要 Node.js、Rust stable 和现有 Python 虚拟环境。安装前端依赖后执行：

```bash
PBC_PYTHON="$PWD/venv/bin/python" npm run tauri:dev
```

Tauri 会自动选择一个空闲本地端口，以 `--desktop` 模式启动 `app.py`，等待
`/api/health` 返回成功后再将主窗口导航到 Flask 页面。退出 Tauri 后，Python
子进程会一并关闭。

## 当前浏览器版本

原来的启动方式保持不变：

```bash
venv/bin/python app.py
```

## 正式打包前的后端资源

正式构建需要先用 PyInstaller 为目标平台生成后端程序，并复制到：

```text
src-tauri/resources/backend/pbc-backend       # macOS/Linux
src-tauri/resources/backend/pbc-backend.exe   # Windows
```

再执行：

```bash
npm run tauri:build
```

PyInstaller 后端必须在目标操作系统上构建。Windows 安装包仍应在 Windows
环境或 Windows CI 中构建和回归测试。
