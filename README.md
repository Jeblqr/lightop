# lightop

一个轻量、简洁、美观的 Rust TUI 系统监控工具。

```
                          lightop
┌ CPU ─ 34.2% ──────────────────────────────────────────────────────┐
│      CPU                              ▂▄▆█                        │
│     34.2%                             ████                        │
│                                       ████                        │
└───────────────────────────────────────────────────────────────────┘
   0: 12.3% │  1: 45.6% │  2:  8.2% │  3: 67.1% │  4: 90.2% ...
┌ Memory ───────────────────────────────────────────────────────────┐
│   8.2 / 16.0 GB                    ▂▄▆                            │
│     51.3%                          ███                            │
└───────────────────────────────────────────────────────────────────┘
┌ Network ──────────────────────────────────────────────────────────┐
│ ▼ 1.23 MB/s              ▲ 45.60 KB/s                             │
│ ████████                 ██                                       │
└───────────────────────────────────────────────────────────────────┘
┌ Processes ────────────────────────────────────────────────────────┐
│  PID    NAME         CPU%   MEM%   MEM    TIME      USER   CMD    │
│ ▸ 1234  chrome       12.3   2.1    345M   02:13:45  luoqi  ...    │
└───────────────────────────────────────────────────────────────────┘
              q quit  ↑k up  ↓j down  Enter detail
```

## 特性

- **CPU 监控**：总体占用率 + 60 秒历史折线图 + 每个核心实时数字
- **内存监控**：已用/总量（GB）+ 百分比 + 历史折线图
- **网络监控**：实时上下行速率 + 双曲线图，宽屏左右排列、窄屏自动上下堆叠
- **GPU 监控**：自动检测 NVIDIA GPU（全平台）与 macOS GPU，无 GPU 时自动隐藏
- **进程列表**：按 CPU 占用排序，高负载红色/黄色高亮，选中不改变警示色
- **进程详情**：回车查看选中进程的详细信息 + **自适应比例**的 CPU%/MEM% 独立曲线图（多核进程 >100% 也能正常显示，低内存进程不再是一条直线）
- **轻量**：lightop 的 Release 二进制仅 ~750 KB，依赖精简
- **暗色主题**：CPU 青色、内存绿色、GPU 紫色、网络蓝/黄、高负载红色高亮

## 安装

### 从源码编译

需要 Rust 工具链（≥ 1.70）：

```bash
cd lightop
cargo build --release
```

编译后的二进制在 `./target/release/lightop`。

### 添加到 PATH（终端直接输入 `lightop`）

把编译好的二进制复制到系统 PATH 中的某个目录即可：

**macOS / Linux：**

```bash
# 方式一：复制到 /usr/local/bin（推荐，系统级）
sudo cp target/release/lightop /usr/local/bin/

# 方式二：复制到 ~/.local/bin（用户级，无需 sudo）
mkdir -p ~/.local/bin
cp target/release/lightop ~/.local/bin/
# 确保 ~/.local/bin 在 PATH 中（通常现代发行版已默认包含）
```

**验证：**

```bash
lightop --help
which lightop
```

如果 `~/.local/bin` 不在 PATH 中，添加到 shell 配置文件（如 `~/.zshrc` 或 `~/.bashrc`）：

```bash
export PATH="$HOME/.local/bin:$PATH"
```

然后 `source ~/.zshrc`（或重启终端）即可。

## 使用

```bash
lightop
```

### 键位

| 按键 | 作用 |
|------|------|
| `q` | 退出程序 |
| `↑` / `k` | 向上选中进程（到顶后停住，不再循环到底部）|
| `↓` / `j` | 向下选中进程 |
| `Enter` | 打开/关闭选中进程的详情弹窗 |
| `q`（在弹窗内）| 关闭详情弹窗 |

进程列表中，CPU > 50% 的进程显示**红色**、> 20% 显示**黄色**，选中时仅加深背景并加粗，**保留原始文字颜色**，高负载进程依然醒目。

### 详情弹窗

按 `Enter` 后弹出居中面板，显示：
- 进程基础信息：PID、用户、运行时间、CPU%、MEM%、内存占用
- 完整命令行（自动换行）
- **CPU% 历史曲线图** + **MEM% 历史曲线图**
  - 曲线比例**动态自适应**：多核进程 CPU 可超过 100% 也能正常起伏；内存占用率极低的进程也能看清曲线变化
  - 宽屏左右排列、窄屏上下堆叠

若进程在查看期间退出，弹窗提示 "Process has exited"。

```bash
lightop --help
```

## 技术栈

- [ratatui](https://github.com/ratatui/ratatui) — TUI 框架
- [crossterm](https://github.com/crossterm-rs/crossterm) — 跨平台终端控制
- [sysinfo](https://github.com/GuillaumeGomez/sysinfo) — 系统信息采集

## 项目结构

```
lightop/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs      # 终端初始化与主事件循环
    ├── app.rs       # 应用状态、进程列表导航、详情弹窗状态
    ├── system.rs    # sysinfo 封装 + GPU 自动探测 + 网络速率采集
    └── ui.rs        # 渲染逻辑（布局、配色、图表、表格、弹窗）
```

## License

MIT

---

constructed with kimi-2.6
