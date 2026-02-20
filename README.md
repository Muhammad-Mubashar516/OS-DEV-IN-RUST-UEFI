# 🦀 Rust UEFI Operating System (Kernel)

A custom **64-bit Operating System** written in **Rust** from scratch, utilizing **UEFI** (Unified Extensible Firmware Interface) for booting. This project demonstrates low-level system programming, memory management, and a custom Graphical User Interface (GUI).

> ⚠️ **Status:** The project development is currently **PAUSED**.
> I have laid the core foundation (Graphics, Inputs, Memory), and I am open-sourcing it for the community. **Contributions are highly welcome!** If you love OS dev, feel free to fork and continue the legacy. 🚀

## ✨ Features Implemented

- **🔌 UEFI Bootloader:** Boots on modern hardware/QEMU using UEFI (no legacy BIOS).
- **🎨 Custom GUI:**
  - Full Graphics Output Protocol (GOP) support.
  - Custom Desktop Background rendering.
  - Interactive **Search Bar** & UI elements.
- **🖱️ Input Drivers:**
  - **Mouse Support:** Click events, movement, and cursor rendering.
  - **Keyboard Support:** Scancode processing and text input.
- **💾 Memory Management:** Custom Paging and Heap Allocation.
- **⚡ Rust Core:** Written in `no_std` Rust for pure bare-metal performance.

## 🛠️ Tech Stack

- **Language:** Rust (Nightly)
- **Boot Protocol:** UEFI
- **Virtualization:** QEMU (Tested with OVMF firmware)
- **Architecture:** x86_64

## 📸 Preview

Here is a glimpse of the OS running in QEMU:

cargo build --target x86_64-unknown-uefi,

uefi-run target\x86_64-unknown-uefi\debug\mubashar_uefi.efi -- -drive if=pflash,format=raw,readonly=on,file=.\OVMF.fd -m 512M -vga std -device usb-ehci -device usb-tablet -display default,show-cursor=on,


## 🚀 How to Run (QEMU)

To run this kernel locally, you need **Rust Nightly**, **QEMU**, and **OVMF** (for UEFI).

1. **Clone the Repo:**
   ```bash
   git clone https://github.com/Muhammad-Mubashar516/OS-DEV-IN-RUST-UEFI
   cd YOUR-REPO-NAME


   =================================
   🤝 Contributing (Help Needed!)
Since I am moving to other projects, this OS needs a new maintainer or contributors!
Things you can add:
File System (FAT32/Ext4)
Multitasking / Scheduler
Networking Stack
How to contribute:
Fork this repository.
Create your feature branch.
Submit a Pull Request (PR)!
📄 License
This project is licensed under the MIT License.