# duscan

`duscan` 是一个纯 CLI 的磁盘占用扫描工具，使用 Rust 编写。它只读取目录项和文件元数据，不读取文件内容，适合快速扫描大目录并输出适合人工阅读或脚本处理的报告。

`duscan` is a Rust-based CLI disk usage scanner. It reads directory entries and file metadata only, without reading file contents, and produces reports suitable for both humans and scripts.

## 为什么做这个工具

- 不伤硬盘：不读取文件内容，不做 hash，不做 mmap
- 输出对 AI 友好：默认输出结构化 tree 文本，也支持稳定 schema 的 JSON
- 面向真实目录分析：支持排除规则、Top 文件、输出过滤、进度显示和中断后的 partial 报告

## 当前版本

- 版本：`0.1.0`
- 形态：纯 CLI
- 输出格式：`tree` / `json`
- 支持平台：当前已在 Windows 环境完成开发与验证，仓库内包含三平台 CI 配置

## 核心特性

- metadata-only 扫描，只读取目录项和元数据
- 支持扫描一个或多个路径
- 展示深度 `--depth` 与实际扫描深度 `--scan-depth` 分离
- 每层目录可按体积裁剪 `--top`
- 支持最小输出体积阈值 `--min-size`
- 支持最大文件列表 `--top-files`
- 支持最大文件列表最小体积阈值 `--min-file-size`
- 支持排除规则 `--exclude`
- 支持线程数控制 `--threads`
- 支持目录级节流 `--throttle`
- 默认不跟随符号链接
- 支持进度显示与 `--no-progress`
- 支持 `Ctrl+C` 优雅停止，并输出 partial 报告

## 安装与构建

### 直接使用已编译文件

仓库内 release 可执行文件位置：

- Windows: `target/release/duscan.exe`

### 本地构建

```bash
cargo build --release
```

生成文件：

```text
target/release/duscan.exe
```

## 帮助信息

```bash
duscan -h
```

当前帮助页为中英双语，参数名保持英文，说明文本为双语，便于命令行环境和文档引用保持一致。

## 基本用法

```bash
duscan [OPTIONS] <PATH>...
```

最简单的扫描：

```bash
duscan . --stdout --no-progress
```

扫描多个路径：

```bash
duscan C:\Users\Flynn\Desktop D:\Projects --stdout --no-progress
```

输出到文件：

```bash
duscan D:\Work --output D:\reports\duscan_report.txt
```

输出 JSON：

```bash
duscan D:\Work --format json --output D:\reports\duscan_report.json
```

只保留大于等于 10MB 的最大文件条目：

```bash
duscan D:\Work --top-files 100 --min-file-size 10mb --stdout
```

## 常用参数

- `--depth <N>`：只控制报告展示深度，不影响实际扫描范围
- `--scan-depth <N>`：控制真实扫描深度上限
- `--top <N>`：每层仅展示前 N 个最大子目录
- `--top-files <N>`：输出前 N 个最大文件
- `--min-file-size <SIZE>`：仅在最大文件列表中保留不小于该大小的文件
- `--min-size <SIZE>`：隐藏小于该大小的输出节点
- `--exclude <GLOB>`：排除 glob 规则，可多次指定
- `--threads <N>`：指定线程池大小
- `--throttle <MS>`：每处理完一个目录后休眠指定毫秒数
- `--follow-links`：跟随符号链接，默认关闭
- `--include-hidden false`：不包含隐藏文件和目录
- `--no-progress`：关闭进度显示
- `--stdout`：输出到标准输出，而不是写入文件

## 推荐命令

### 1. 快速看当前目录

```bash
duscan . --stdout --no-progress --top-files 20
```

### 2. 扫描整块盘并写到桌面

```powershell
E:\Project\PROJECT\Duscan\target\release\duscan.exe D:\ --output C:\Users\Flynn\Desktop\duscan_d_drive_report.txt --top-files 20
```

### 3. 扫描 Roaming 目录并尽量保留更多展示信息

```powershell
E:\Project\PROJECT\Duscan\target\release\duscan.exe C:\Users\Flynn\AppData\Roaming --output C:\Users\Flynn\Desktop\duscan_roaming_report.txt --top-files 50 --depth 6 --top 100 --min-size 1mb
```

### 4. 用 JSON 保留更完整的数据

```powershell
E:\Project\PROJECT\Duscan\target\release\duscan.exe C:\Users\Flynn\AppData\Roaming --format json --output C:\Users\Flynn\Desktop\duscan_roaming_report.json --top-files 100
```

### 5. 降低扫描对系统的影响

```powershell
E:\Project\PROJECT\Duscan\target\release\duscan.exe D:\ --output C:\Users\Flynn\Desktop\duscan_d_drive_report.txt --top-files 20 --threads 4 --throttle 10
```

## 输出说明

### tree 报告

tree 报告包含以下部分：

- `status`：`complete` 或 `partial`
- `generated_at`：报告生成时间
- `version`：工具版本
- `format`：输出格式
- `platform`：当前平台
- `parameters`：本次运行参数回显
- `roots`：每个输入路径的汇总
- 目录树表格
- `largest_directories`：最大目录排行
- `largest_files`：最大文件排行
- `errors`：错误摘要

目录树表格的列含义：

- `SIZE`：目录总大小
- `%PARENT`：占父目录大小比例
- `%TOTAL`：占整个扫描总量比例
- `FILES`：文件数
- `DIRS`：目录数
- `PATH`：路径

### JSON 报告

JSON 为稳定的顶层结构：

```json
{
  "meta": {},
  "roots": [],
  "largest_directories": [],
  "largest_files": [],
  "errors": {}
}
```

更适合：

- 后续脚本处理
- 给 AI 做二次分析
- 希望保留尽可能完整的数据

## 扫描行为说明

### 关于“全量扫描”

未显式设置 `--scan-depth` 时，`duscan` 会一直向下扫描到底，也就是全量扫描。

需要注意：

- `--depth` 只影响展示层数
- `--top` 只影响每层显示多少个子目录
- `--min-size` 只影响输出过滤

它们都不会减少实际扫描范围。

### 关于并发

当前版本已经使用 `rayon` 线程池，支持通过 `--threads` 控制线程数。默认线程数为：

```text
max(1, logical_cpus / 2)
```

当前版本的并发收益在“多路径扫描”场景更明显；单个 root 路径的内部并发仍有后续优化空间。

## 错误与中断

- 扫描过程中遇到权限错误不会直接中断
- 错误会被记录到报告的 `errors` 部分
- 第一次 `Ctrl+C` 会请求优雅停止，并输出 `partial` 报告
- 第二次 `Ctrl+C` 会立即退出

## 明确不做的事情

当前 v1 不包含以下能力：

- 不做 GUI / TUI
- 不读取文件内容
- 不计算 hash
- 不做重复文件检测
- 不做增量扫描
- 不做 allocated size 的平台特化统计

## 开发

格式化：

```bash
cargo fmt --all
```

测试：

```bash
cargo test
```

## License

当前仓库尚未添加 License 文件；如果准备公开发布，建议在首版发布前补齐。
