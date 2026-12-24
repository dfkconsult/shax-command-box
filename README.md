# Shax Command Box (`SCB`)

**Fixing well known issues without complex commandos, without the complex standard terminal**

`SCB` is a friendly, plain-English command-line tool for people who are new to Linux, switching from Windows or common endusers. Instead of forcing you to memorize cryptic flags, man-pages, or complex pipelines, `scb` gives you simple **Verb + Noun** commands for everyday tasks and common system problems. Currently it's optimized for Debian based systems. 

---

## Why `scb`?

* **Plain-English Commands:** Type `install app firefox`, `check drives`, or `fix time` instead of hunting for complex terminal syntax.
* **Built-In Safety Guardrails:** Protects critical system directories (`/` or `/etc`) from accidental navigation, warns before destructive actions, and prevents accidentally closing desktop core services.
* **Smart Helpers for Switchers:** Includes one-command fixes for common dual-boot and desktop headaches—like fixing Windows/Linux clock offsets, unlocking Windows Fast Startup on NTFS drives, or restarting frozen audio.
* **Interactive & Forgiving:** Press `Tab` for live command and drive auto-completion, use `history` to repeat past commands by number, and get helpful suggestions if you mistype a command.

---

## Command Overview

### Apps & System Maintenance

| Command | What It Does |
| :--- | :--- |
| `install app <name>` | Search and install an app (APT, Flatpak, Snap) or a local `.deb` file |
| `install drivers` | Detect and install recommended GPU & Wi-Fi drivers |
| `remove app <name>` | Completely remove an app including leftover configuration files |
| `update system` | Update your operating system and all installed apps |
| `repair system` | Guided step-by-step repair for broken packages and stuck updates |
| `clean system` | Free up disk space by cleaning old caches, logs, and unused packages |
| `memwaste` | Show the top 3 memory-hungry apps and close one safely |

### Quick Fixes & Network

| Command | What It Does |
| :--- | :--- |
| `reset audio` | Restart sound and Bluetooth audio services |
| `reset network` | Restart Wi-Fi and NetworkManager |
| `reset dns` | Flush the local DNS cache |
| `fix time` | Fix clock differences in Windows/Linux dual-boot setups |
| `show wifi` | Show your active Wi-Fi network name and saved password |
| `show ip` | Show your local and public IPv4 addresses |
| `history` | View recent commands and re-run any of them by number |

### Diagnostics & Drives

| Command | What It Does |
| :--- | :--- |
| `check disk` | Check free space on mounted drives and largest folders in `~/` |
| `check drives` | List all connected internal and external drives with simple numbers |
| `check drive <nr>` | Inspect details and free space of a specific drive |
| `mount drive <nr>` | Safely mount a drive or USB stick |
| `unmount drive <nr>` | Safely unmount a drive (and show blocking apps if busy) |
| `fix drive <nr>` | Repair write permissions on a drive |
| `unlock drive <nr>` | Clear a Windows Fast Startup / Hibernation lock on an NTFS drive |
| `check hardware` | View CPU, GPU, RAM, motherboard, storage, and readable temperatures |
| `check battery` | Check laptop battery charge, estimated runtime, and health |
| `check errors` | Show recent system errors since boot |
| `check blocked` | Find frozen or unresponsive processes |

### Files & Permissions

| Command | What It Does |
| :--- | :--- |
| `list [folder]` | List folders and files clearly with human-readable sizes |
| `cd [folder]` | Switch folders inside your home directory (`~/`) and mounted drives |
| `find file <name>` | Search for files inside your home directory |
| `extract <file>` | Extract `.zip`, `.tar.gz`, `.tar.xz`, `.7z`, or `.rar` archives |
| `pause <file>` | Read a text file comfortably page by page |
| `allow app <app> drive <nr>` | Grant a Flatpak app read/write access to a mounted drive |

---

## Installation (Build from Source)

Make sure you have [Rust and Cargo](https://rustup.rs) installed on your Linux system:

```bash
git clone https://github.com/dfkconsult/shax-command-box.git
cd scb
cargo install --path .
```

After installation, simply type `scb` in any terminal to launch the shell.

---

## Note for Power Users

`scb` is intentionally designed to remove clutter and focus on everyday desktop administration. Whenever you need full POSIX scripting, pipes, or low-level system administration, your regular `bash` or `zsh` shell is always right there—just type `exit` to return to it.

---

## License

This project is licensed under the **MIT License** – see the [LICENSE](LICENSE) file for details. Software is provided *"as is"*, without warranty of any kind.
