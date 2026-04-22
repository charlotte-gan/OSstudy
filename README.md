# rCore-Tutorial Chapter 1: LibOS on RISC-V

这是我从零开始跟随 rCore-Tutorial 学习并实现的第一个阶段：**构建一个在 RISC-V 裸机平台上运行的最小执行环境 (LibOS)**。

## 🎯 项目目标
脱离现有的操作系统（如 Linux），直接在 Qemu 模拟的 RISC-V 硬件上运行 Rust 代码，并实现基本的字符输出和关机功能。

---

## 🧠 核心知识复习 (Revision Notes)

在实现过程中，我重点掌握了以下五个递进的逻辑环节：

### 1. 目标平台切换 (Target Triple)
* **挑战**：默认编译目标是 `x86_64-unknown-linux-gnu`，它依赖标准库和 Linux 系统调用。
* **解决**：切换到 `riscv64gc-unknown-none-elf` 裸机平台。
* **要点**：`none` 表示没有操作系统支持。

### 2. 移除标准库依赖 (No Standard Library)
* **关键指令**：`#[no_std]`。
* **必须手动实现**：
    * `#[panic_handler]`：定义程序崩溃时的行为。
    * 禁用默认入口点：使用 `#![no_main]`，因为裸机环境没有 C 语言的 `main` 启动流程。

### 3. 接管启动流程与内存布局
* **硬件跳转**：Qemu 启动后跳转到 `0x80200000`（OpenSBI 之后）。
* **第一条指令**：通过汇编代码 `entry.asm` 定义 `_start` 段，并使用 `linker.ld` 链接脚本将该段精确放置在内存地址 `0x80200000`。
* **栈初始化**：在汇编中分配堆栈空间，并设置 `sp` 指针，从而支持 Rust 中的函数调用。

### 4. 封装 SBI 调用 (Supervisor Binary Interface)
* **原理**：利用 `ecall` 指令，让处于 Supervisor 特权级的内核调用处于 Machine 特权级的 RustSBI 服务。
* **实现功能**：
    * `console_putchar`：实现单个字符输出，进而封装出 `print!` 宏。
    * `sbi_shutdown`：实现合法的关机操作。

### 5. 清理 BSS 段
* **要点**：全局未初始化变量存放在 BSS 段。由于没有操作系统预先清理内存，我们必须在 `rust_main` 启动前手动将其清零，否则会导致未定义行为。

---

## 🚀 如何运行

1. **环境准备**：
   * 安装 Rust 目标平台：`rustup target add riscv64gc-unknown-none-elf`
   * 安装 Qemu 8.0+

2. **配置文件**：
   * 检查 `.cargo/config.toml` 中的 `runner` 配置，确保指向正确的 Qemu 路径及固件路径。

3. **执行**：
   ```bash
   cd os
   make run