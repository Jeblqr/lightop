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
┌ Processes ────────────────────────────────────────────────────────┐
│  PID    NAME         CPU%   MEM%   MEM    TIME      USER   CMD    │
│ ▸ 1234  chrome       12.3   2.1    345M   02:13:45  luoqi  ...    │
└───────────────────────────────────────────────────────────────────┘
                    q quit  ↑k up  ↓j down
```

## 特性

- **CPU 监控**：总体占用率 + 60 秒历史折线图 + 每个核心实时数字
- **内存监控**：已用/总量（GB）+ 百分比 + 历史折线图
- **GPU 监控**：自动检测 NVIDIA GPU（全平台）与 macOS GPU，无 GPU 时自动隐藏
- **进程列表**：按 CPU 占用排序，显示 PID、名称、CPU%、MEM%、内存、运行时间、用户、命令行
- **轻量**：lightop 的 Release 二进制仅 ~750 KB，依赖精简
- **暗色主题**：CPU 青色、内存绿色、GPU 紫色、高负载红色高亮

## 安装

### 预编译二进制

```bash
# macOS / Linux
curl -L -o lightop https://github.com/YOURNAME/lightop/releases/latest/download/lightop
chmod +x lightop
mv lightop /usr/local/bin/
```

### 从源码编译

需要 Rust 工具链（≥ 1.70）：

```bash
git clone https://github.com/YOURNAME/lightop.git
cd lightop
cargo build --release
./target/release/lightop
```

## 使用

```bash
lightop
```

键位：

| 按键 | 作用 |
|------|------|
| `q` | 退出 |
| `↑` / `k` | 向上选中进程 |
| `↓` / `j` | 向下选中进程 |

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
    ├── app.rs       # 应用状态与进程列表导航
    ├── system.rs    # sysinfo 封装 + GPU 自动探测
    └── ui.rs        # 渲染逻辑（布局、配色、图表、表格）
```

## License

MIT

---

constructed with kimi-2.6
