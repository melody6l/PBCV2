# PBC 文件核对工具

专为**审计场景**设计的资料核对工具，帮助审计团队高效完成「被审计单位提供资料（PBC）」与「客户实际提交文件」之间的核对工作。一个中型审计项目的 PBC 核对环节，可从传统 Excel 手工方式的 4–6 小时压缩到 1 小时以内。

## 核心功能

- **PBC 需求清单生成**：勾选审计科目一键生成多公司交叉的需求清单 Excel（含空白模板下载）
- **文件夹扫描 + 自动匹配**：扫描客户提交目录，基于关键词提取 + 分层模糊匹配，秒级完成文件与清单项的对应
- **AI 辅助语义匹配**：规则匹配不中时，用 LLM（OpenAI 兼容接口 / Ollama 本地模型）做语义匹配兜底，支持按文件内容分类
- **OCR 识别**：支持阿里云 OCR 识别图片/PDF 扫描件
- **云端资料同步**：支持 Microsoft 云端（OneDrive/SharePoint）文件夹镜像扫描、压缩包解包核对
- **状态管理与项目保存**：点击/右键一键切换核对状态，项目文件 JSON 存储，随时加载恢复、方便交接
- **一键归档**：按科目/公司层级自动整理归档文件
- **三视图 Excel 导出**：核对总览 + 需求列表 + 文件浏览
- **桌面版**：基于 Tauri 的桌面应用外壳，自动拉起 Flask 后端（见 [TAURI_README.md](TAURI_README.md)）

详细功能说明见 [PBC文件核对工具_功能介绍.md](PBC文件核对工具_功能介绍.md)。

## 技术栈

- **后端**：Python + Flask
- **前端**：原生 HTML/JS（templates/ + static/）
- **桌面外壳**：Tauri 2（Rust），托管 Flask 后端
- **匹配引擎**：关键词分层模糊匹配 + LLM 语义匹配（可接入 OpenAI 兼容 API 或本地 Ollama）

## 快速开始

### Web 版（开发运行）

```bash
pip install -r requirements.txt
python app.py
```

### 桌面版（Tauri）

```bash
npm install
npm run tauri:dev     # 开发调试
npm run tauri:build   # 打包安装包
```

## 项目结构

| 路径 | 说明 |
|------|------|
| `app.py` | Flask 主应用（路由与业务入口） |
| `matcher.py` | 规则匹配引擎（关键词分层模糊匹配） |
| `llm_matcher.py` | LLM 语义匹配 |
| `content_reader.py` | 文件内容提取（含 OCR） |
| `template_handler.py` | PBC 清单模板读写与生成 |
| `microsoft_cloud.py` | Microsoft 云端文件夹对接 |
| `templates/` `static/` | 前端页面与脚本 |
| `src-tauri/` | Tauri 桌面外壳 |
| `tests/` | 测试 |

## 其他文档

- [功能全景介绍](PBC文件核对工具_功能介绍.md)
- [Tauri 桌面版说明](TAURI_README.md)
- [Microsoft 云端配置](MICROSOFT_CLOUD_SETUP.md)
- [持续资料核对工作流](CONTINUOUS_DOCUMENT_WORKFLOW.md)
- [功能测试计划](功能测试计划.md)
