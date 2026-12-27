# ✈️ SkyPilot

**An AI desktop assistant for Windows 11 that you control by voice or text, in Bangla, English or Banglish.**

Open apps, message people, make calls, manage files and carry out multi-step tasks on your own PC, powered by Google Gemini.

![Platform](https://img.shields.io/badge/Platform-Windows%2011-0078D6?style=flat-square)
![Framework](https://img.shields.io/badge/Tauri%202-React%20%2B%20Rust-24C8DB?style=flat-square)
![AI](https://img.shields.io/badge/AI-Google%20Gemini-8E75B2?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)

## 📖 Overview

Say or type what you want. Simple commands run directly. Larger tasks run step by step: SkyPilot looks at the screen, performs one action, then looks again, for up to 20 steps.

## ✨ Features

- **🎤 Voice and text.** Click the mic to start and click again to send, or just type.
- **🚀 Apps and web.** Open VS Code, Notepad, Calculator, Explorer and WhatsApp, open websites and search.
- **💬 Messages and calls.** Type into any app, send, and start, answer or end calls.
- **🤖 Multi-step tasks.** Find a contact, click, right-click, hover, type and scroll.
- **📁 Files.** Create text files, or move files to the Recycle Bin.
- **🧮 Calculator.** Types the calculation into Windows Calculator.
- **👁️ Screen explain.** Preview a screenshot, then ask Gemini about it.
- **🕘 History.** Stored locally in SQLite. Typed messages are not saved.

## ⚙️ How it works

```mermaid
flowchart TD
    A[Voice or text command] --> B{Simple command?}
    B -- Yes --> E[Safety check]
    B -- No --> C[Google Gemini]
    C --> E
    E -- Risky --> F[Ask for approval]
    E -- Safe --> G[Windows action]
    F -- Approved --> G
    G -- Multi-step: screenshot again --> C
```

## 📋 Requirements

| Component | Requirement |
|---|---|
| OS | Windows 11 |
| Tools | Node.js LTS, Rust (MSVC), Visual Studio C++ Build Tools |
| AI | Your own API key from [Google AI Studio](https://aistudio.google.com/) |
| Input | Microphone (for voice) and internet |

## 🚀 Quick start

```powershell
git clone https://github.com/mdsabbirlabs/Skypilot.git
cd Skypilot
npm install
npm run tauri dev
```

Open **Settings**, paste your Gemini API key and click **Save key**. It is kept in Windows Credential Manager, not in the code.

To build an installer, run `npm run tauri build`. The output is in `src-tauri/target/release/bundle/nsis`.

## 🗣️ Example commands

| Task | Try saying |
|---|---|
| Open | "Open YouTube" |
| Calculate | "Calculate 100+100" |
| Type | "likho, ami ashtesi" |
| Message | "WhatsApp-e nijer chat-e hello pathao" |
| Call | "call receive koro" |
| Files | "Desktop-e demo name-e file banao" |

## 🛡️ Safety and privacy

- **Approval** is requested for file deletion and for delete/remove buttons and 18+ sites. In multi-step tasks, spotting these (and payments) depends partly on the AI, so it is not guaranteed. One approval covers the rest of that task.
- **Messages and calls run without approval.** A misheard command can reach the wrong person.
- **Emergency stop:** move the mouse to the top-left corner to stop a multi-step task.
- **Data sent to Google:** commands, voice recordings and screenshots. Multi-step tasks capture the screen at every step, so close private windows first. Free-tier data may be used by Google to improve its products.

## ⚠️ Known limitations

- Multi-step tasks are slow and can click the wrong place.
- Button actions depend on how each app is built.
- Only the primary screen is captured.
- There is no offline mode or wake word yet.

## 📂 Project structure

```text
src/              React interface
src-tauri/src/
├── gemini.rs     Gemini requests and tools
├── tools.rs      Actions and permission rules
├── agent.rs      Step-by-step screen control
├── extra.rs      Screenshot analysis and history
└── *.ps1         Windows automation scripts
```

## 🧪 Tests

```powershell
cd src-tauri
cargo test
```

## 📄 License

MIT © 2026 Md. Sabbir Ahmed. See [LICENSE](LICENSE).

