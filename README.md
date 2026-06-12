# Chip-8-Emulator
# CHIP-8 Virtual CPU Emulator

A modular, hardware-accurate CHIP-8 virtual machine interpreter built from scratch in Rust. This project implements a textbook systems architecture layout, separating the system's core components into distinct, highly synchronized layers to emulate real physical hardware processing.

---

## Architecture Overview

The system is designed with strict modular encapsulation, separating the clock cycle execution from memory management and structural registers.

### Component Design
* **Memory (`memory`):** A dedicated 4096-byte RAM container. It features safe offset allocations, keeping the first 512 bytes (`0x000` to `0x1FF`) securely isolated for interpreter data, while loading execution ROMs exactly at address boundary `0x200`.
* **Registers (`registers`):** Contains 16 general-purpose 8-bit data registers ($V_0$ to $V_F$), a 16-bit index register ($I$), a Program Counter ($PC$), a Stack Pointer ($SP$), and specialized audio/delay hardware timers.
* **Stack (`stack`):** A dedicated 16-element array of 16-bit values used to track return memory addresses during subroutine jumps.
* **Central Processing Unit (`cpu`):** The master orchestrator unifying the memory, registers, and stack into a singular, highly performant hardware execution loop.

---

## 🛠️ Prerequisites (Linux / Fedora)

Since the audio system hooks deeply into low-level operating system audio interfaces, you need the Advanced Linux Sound Architecture (ALSA) development headers installed on your host system before compiling.

On Fedora, install them by running:
```bash
sudo dnf install alsa-lib-devel

## Core Execution Pipeline

The interpreter perfectly mirrors a real processor's physical lifecycle through a continuous loop split into structured phases:

### 1. Fetch Phase
Because CHIP-8 instructions are **2 bytes (16-bit)** long but memory is indexed by single bytes, the CPU automatically fetches two consecutive memory blocks starting at the current Program Counter pointer. It merges them into a single executable opcode using bitwise shifting and OR operations:
$$\text{Opcode} = (\text{High Byte} \ll 8) \mid \text{Low Byte}$$

The Program Counter is **immediately advanced by 2** right after the fetch, ensuring safe subroutine navigation and preventing pointer drift before execution begins.

### 2. Decode & Execute Phase
Opcodes are routed into an exhaustive bitmask interpreter that breaks the 16-bit instruction down into specific variable nibbles ($0x\mathbf{T}\mathbf{X}\mathbf{Y}\mathbf{N}$). 

* **Robust ALU Math:** Arithmetic logic operations handle 8-bit unsigned integer limits safely using `.wrapping_sub()` and custom 16-bit widening casting handlers to prevent runtime panics, tracking overflow (Carry) and underflow (Borrow) states precisely inside the $V_F$ flag register.
* **Hardware Branching:** Conditional skip instructions check data states dynamically and seamlessly advance the Program Counter forward to bypass specific code tracks based on game conditions.

---

## How to Run

Ensure you have the Rust toolchain installed on your machine. 

1. Place your desired `.ch8` game ROMs inside a local directory (e.g., `roms/`).
2. Run the project from your terminal:
   ```bash
   cargo run