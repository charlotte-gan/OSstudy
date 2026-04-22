# 定义变量
TARGET_DIR = target/riscv64gc-unknown-none-elf/release
OS_ELF = $(TARGET_DIR)/os
OS_BIN = $(TARGET_DIR)/os.bin
BOOTLOADER = ../bootloader/rustsbi-qemu.bin

# 声明哪些目标不是真实文件
.PHONY: build run clean

# 目标：编译Rust代码
SOURCES = $(wildcard src/*.rs) Cargo.toml
build: $(SOURCES)
	cargo build --release

# 目标：生成二进制镜像
$(OS_BIN): build
	rust-objcopy --strip-all $(OS_ELF) -O binary $(OS_BIN)

# 目标：运行QEMU
run: $(OS_BIN)
	qemu-system-riscv64 \
		-machine virt \
		-nographic \
		-bios $(BOOTLOADER) \
		-device loader,file=$(OS_BIN),addr=0x80200000

# 清理编译产物
clean:
	cargo clean