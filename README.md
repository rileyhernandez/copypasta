# Copypasta 🍝

A minimal, fast clipboard snippet manager built with **Rust** and **Relm4** (GTK4).

Copypasta allows you to maintain a list of frequently used text snippets (like links, email addresses, or templates) and quickly copy them to your clipboard via a simple GTK interface.

## Features

- 🚀 **Fast & Lightweight:** Built with Rust and native GTK4.
- 📋 **One-Click Copy:** Click any snippet button to copy it to your clipboard and exit.
- 📂 **TOML Configuration:** Easy-to-manage snippets in a simple configuration file.
- 📦 **Clipboard Archiving:** Automatically saves your previous clipboard content to an "archive" snippet whenever you select a new one, ensuring you don't lose your last copied text.
- ⌨️ **Keyboard Friendly:** Press `Escape` to close the application instantly.

## Installation

### Prerequisites

Ensure you have the GTK4 development libraries installed on your system.

**Fedora:**
```bash
sudo dnf install gtk4-devel
```

**Ubuntu/Debian:**
```bash
sudo apt install libgtk-4-dev
```

**Arch Linux:**
```bash
sudo pacman -S gtk4
```

### Build from Source

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/copypasta.git
   cd copypasta
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. The binary will be available at `target/release/copypasta`.

## Configuration

Copypasta looks for a configuration file at `~/.config/copypasta/config.toml`.

### Example `config.toml`

```toml
[[pastas]]
name = "GitHub"
content = "https://github.com/rileyhernandez"

[[pastas]]
name = "Email"
content = "hello@example.com"

[[pastas]]
name = "Work ID"
content = "EMP-123456"
```

## Usage

Simply run the executable:

```bash
./target/release/copypasta
```

A window will appear with your snippets. Click one to copy its content to the clipboard and close the window.

## Development

This project uses [Relm4](https://relm4.org/), an idiomatic GUI framework for Rust based on GTK4.

## License

GPLv3