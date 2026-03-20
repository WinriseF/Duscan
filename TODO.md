# duscan v1 实施方案 / TODO

## 1. 目标

构建一个纯 CLI 的 Rust 磁盘占用扫描工具 `duscan`，满足以下 3 个优先级最高的目标：

1. 不伤硬盘：只读取目录项和元数据，不读取文件内容。
2. 速度优先：充分利用多核，但默认不过度抢占系统资源。
3. 输出对 AI 友好：默认导出结构化树形文本，同时支持结构化 JSON。

---

## 2. v1 范围

### 必做功能

- [ ] 支持扫描一个或多个路径
- [ ] 支持展示深度 `--depth`
- [ ] 支持实际扫描深度限制 `--scan-depth`
- [ ] 支持每层仅保留前 N 个目录 `--top`
- [ ] 支持最小输出大小阈值 `--min-size`
- [ ] 支持输出文件 `--output`
- [ ] 支持输出格式 `tree` / `json`
- [ ] 支持排除规则 `--exclude`
- [ ] 支持最大文件 Top N 列表 `--top-files`
- [ ] 支持线程数控制 `--threads`
- [ ] 支持目录级节流 `--throttle`
- [ ] 默认不跟随符号链接 / junction / reparse point
- [ ] 支持进度显示和 `--no-progress`
- [ ] 遇到权限错误不中断，记录错误并继续
- [ ] 支持 `Ctrl+C` 优雅停止
- [ ] 停止后可输出 partial 报告

### v1 明确不做

- [ ] 不做 GUI / TUI
- [ ] 不读取文件内容
- [ ] 不计算 hash
- [ ] 不做重复文件检测
- [ ] 不做增量扫描
- [ ] 不做 allocated size 的平台特化统计
- [ ] 不承诺平台专用极限优化 API 版本首发即上线

---

## 3. 核心设计原则

### 3.1 不伤硬盘

- 只调用目录遍历和元数据接口：`read_dir` / `file_type` / `symlink_metadata`
- 文件大小默认使用逻辑大小：`metadata.len()`
- 绝不 `open` 文件、绝不 `read` 文件内容、绝不 `mmap`
- 默认不跟随链接，避免循环和网络挂载
- 支持 `--throttle`，每处理完一个目录后休眠指定毫秒数

### 3.2 速度优先

- 并行粒度采用“任务级并行 + 子树内 DFS”
- 默认线程数为 `max(1, logical_cpus / 2)`
- 避免在扫描阶段做排序
- 只存目录节点，不存所有文件节点
- 大文件列表使用固定容量最小堆

### 3.3 AI 友好输出

- 默认 `tree` 文本报告，固定列宽
- 同时提供稳定 schema 的 `json`
- 输出中包含总览、树形层级、Top 目录、Top 文件、错误摘要
- 默认输出体积控制在可直接粘贴给 AI 的范围

---

## 4. CLI 设计

```text
duscan [OPTIONS] <PATH>...

参数：
  <PATH>...                 要扫描的路径，可多个

选项：
  -d, --depth <N>           报告展示深度，默认 4
      --scan-depth <N>      实际扫描深度上限，可选
  -t, --top <N>             每层保留前 N 个子目录，默认 15
      --top-files <N>       最大文件 Top N，默认 0
      --min-size <SIZE>     仅输出不小于该值的目录
      --threads <N>         并行线程数
      --throttle <MS>       每处理完一个目录后 sleep 毫秒数
      --exclude <GLOB>      排除规则，可多次指定
      --follow-links        跟随符号链接，默认关闭
      --include-hidden      是否包含隐藏目录/文件，默认开启
      --no-progress         关闭进度显示
  -f, --format <FMT>        tree | json，默认 tree
  -o, --output <FILE>       输出文件路径，默认 duscan_report.txt
      --stdout              输出到标准输出
  -h, --help
  -V, --version
```

### 关键约束

- `--depth` 只控制展示，不影响真实扫描范围
- `--scan-depth` 才真正减少扫描范围和 I/O
- `--min-size` 是输出过滤，不是扫描优化

---

## 5. 扫描引擎方案

### 5.1 总体方案

采用：

- 顶层任务并行：根路径或一级子目录切分任务
- 任务内部 DFS：每个子树使用深度优先递归或显式栈遍历
- 后序聚合：先扫子目录，再回溯累加到父目录

不采用首版主引擎：

- 不把 `jwalk` 作为 v1 核心依赖

原因：

- v1 需要同时支持树构建、错误归档、Top 文件、节流、可取消、partial 报告
- 自研 DFS 聚合更容易保证行为正确和可维护
- 后续可在 benchmark 分支中验证 `jwalk` 是否值得替换

### 5.2 并行模型

- 使用 `rayon::ThreadPoolBuilder` 自定义线程数
- 扫描入口按 root 拆任务
- 当 root 下一级子目录较多时，可继续将一级子目录拆成独立任务
- 每个任务返回一棵局部目录树和局部统计
- 最终在主线程汇总成完整报告

### 5.3 中断模型

- 使用 `ctrlc` 安装信号处理
- 第一次 `Ctrl+C`：
  - 设置全局取消标志
  - 停止进入新目录
  - 已在执行中的任务尽快收尾
  - 输出 partial 报告
- 第二次 `Ctrl+C`：
  - 立即退出进程

---

## 6. 数据结构

### 6.1 目录节点

建议使用 arena + 索引，而不是递归嵌套对象：

```rust
struct DirNode {
    name: OsString,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    self_size: u64,
    total_size: u64,
    file_count: u64,
    dir_count: u64,
    error_count: u32,
    flags: NodeFlags,
}
```

原因：

- 更省内存
- 更容易在并发任务结束后拼接
- 更方便输出阶段排序和裁剪

### 6.2 大文件堆

```rust
struct TopFileEntry {
    path: PathBuf,
    size: u64,
}
```

- 使用固定容量最小堆，仅保留前 N 个最大文件

### 6.3 错误记录

```rust
struct ScanErrorEntry {
    path: PathBuf,
    kind: ScanErrorKind,
    message: String,
}
```

- 仅保留前若干条样本
- 同时维护错误计数摘要

---

## 7. 平台策略

### 通用策略

- 默认不跟随符号链接
- 默认不跨文件系统边界可作为后续开关
- 所有路径处理统一使用 `Path` / `PathBuf`
- 输出时保留平台原生路径格式

### 默认排除

#### Windows

- `$Recycle.Bin`
- `System Volume Information`
- `pagefile.sys`
- `hiberfil.sys`
- `swapfile.sys`

#### Linux

- `/proc`
- `/sys`
- `/dev`
- `/run`

#### macOS

- `/System/Volumes/Data`
- `.Spotlight-V100`
- `.fseventsd`

### v1 平台实现策略

- 首版统一基于标准库实现
- 排除规则和特殊链接识别按平台做条件编译
- 平台专用极限优化 API 放到 v1.1+ 再评估

---

## 8. 输出格式

### 8.1 tree 文本

报告必须包含：

- 扫描状态：`complete` / `partial` / `cancelled`
- 生成时间
- 工具版本
- 平台信息
- 参数回显
- 每个 root 的汇总
- 目录树
- 最大目录排行
- 最大文件排行
- 错误摘要

建议固定列：

```text
SIZE | %PARENT | %TOTAL | FILES | DIRS | PATH
```

输出规则：

- 每层按 `total_size desc, path asc` 排序
- 超出 `--top` 的项折叠为 `[N more...]`
- 小于 `--min-size` 的节点不输出
- `partial` 报告必须明确标识

### 8.2 json

JSON 作为一等输出格式，保持稳定 schema：

```json
{
  "meta": {},
  "roots": [],
  "largest_directories": [],
  "largest_files": [],
  "errors": {}
}
```

要求：

- 所有大小字段保留原始 `bytes`
- 所有百分比字段显式输出
- 字段命名稳定，便于 AI 和脚本消费

---

## 9. 进度显示

进度条不追求“准确百分比”，因为扫描前不知道总文件数。

推荐显示：

- 已扫描目录数
- 已扫描文件数
- 已累计逻辑大小
- 当前路径
- 已耗时
- 扫描速率

实现要求：

- 默认启用
- `--no-progress` 可关闭
- 更新节流，避免高频终端输出反向拖慢扫描

---

## 10. 推荐依赖

```toml
[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
ctrlc = "3"
globset = "0.4"
humansize = "2"
indicatif = "0.18"
num_cpus = "1"
rayon = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
time = { version = "0.3", features = ["formatting", "local-offset", "macros", "serde"] }
```

说明：

- 时间建议优先用 `time`，比 `chrono` 更轻
- `serde_json` 直接纳入 v1，而不是放到 feature 后面
- 首版不强依赖 `jwalk`

---

## 11. 建议目录结构

```text
duscan/
├── Cargo.toml
├── README.md
├── TODO.md
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── config.rs
│   ├── app.rs
│   ├── cancel.rs
│   ├── error.rs
│   ├── progress.rs
│   ├── size.rs
│   ├── scanner/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   ├── node.rs
│   │   ├── filters.rs
│   │   ├── topk.rs
│   │   └── platform.rs
│   └── report/
│       ├── mod.rs
│       ├── model.rs
│       ├── tree.rs
│       └── json.rs
├── tests/
│   ├── cli.rs
│   ├── integration_scan.rs
│   └── fixtures/
└── .github/
    └── workflows/
        └── ci.yml
```

---

## 12. 实施顺序

### Phase 1: 项目骨架

- [ ] 初始化 Cargo 项目
- [ ] 配置 edition = `2024`
- [ ] 搭建模块目录
- [ ] 接入 `clap`
- [ ] 定义 `Config`

### Phase 2: 扫描核心

- [ ] 实现单路径 DFS 扫描
- [ ] 实现目录树聚合
- [ ] 实现错误捕获和错误摘要
- [ ] 实现默认排除规则
- [ ] 实现 `--exclude`
- [ ] 实现 `--scan-depth`
- [ ] 实现 `--follow-links`

### Phase 3: 并行与可取消

- [ ] 接入 `rayon`
- [ ] 实现 root/一级子目录并行
- [ ] 实现全局取消标志
- [ ] 接入 `ctrlc`
- [ ] 实现 partial 报告
- [ ] 实现 `--threads`
- [ ] 实现 `--throttle`

### Phase 4: 报告输出

- [ ] 定义报告模型
- [ ] 实现 tree formatter
- [ ] 实现 json formatter
- [ ] 实现 `--depth`
- [ ] 实现 `--top`
- [ ] 实现 `--min-size`
- [ ] 实现 `--top-files`

### Phase 5: 体验与验证

- [ ] 接入进度显示
- [ ] 实现 `--no-progress`
- [ ] 补充 README 示例
- [ ] 补充集成测试
- [ ] 补充三平台 CI

---

## 13. 验收标准

### 正确性

- [ ] 空目录扫描正确
- [ ] 深层目录聚合正确
- [ ] 权限错误不会导致 panic
- [ ] 中断后可正常输出 partial 报告
- [ ] 排除规则行为符合预期

### 性能

- [ ] 扫描过程中无文件内容读取
- [ ] 默认线程数下 CPU 使用可控
- [ ] SSD 环境对常见开发目录扫描速度明显快于串行实现
- [ ] `--no-progress` 下无明显终端开销

### 输出质量

- [ ] 默认 `tree` 报告可直接粘贴给 AI 分析
- [ ] JSON 字段稳定，便于程序消费
- [ ] 输出中明确标记 complete / partial 状态

---

## 14. 后续增强

- [ ] 基准测试：串行 vs 并行
- [ ] 评估 `jwalk` 分支性能
- [ ] 评估 Windows 特化 API
- [ ] 增加 allocated size 支持
- [ ] 增加 CSV 或 NDJSON 导出
- [ ] 增加 TUI 模式

---

## 15. 最终决策

v1 采用以下路线：

- 纯 CLI
- metadata-only
- 自研 DFS 聚合扫描器
- `rayon` 控制任务级并行
- 默认不跟随链接
- 支持节流和优雅中断
- 默认输出 AI 友好的 tree 报告
- 同时提供 JSON

这是当前兼顾正确性、可维护性、性能和交付速度的最佳实践方案。
