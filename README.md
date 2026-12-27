# SkyPilot
Voice/text দিয়ে Windows চালানোর AI assistant (Tauri 2 + React + Rust + Gemini).

## Setup
Node.js, Rust, Visual Studio C++ Build Tools লাগবে।
`npm install` → `npm run tauri dev` → Settings-এ নিজের Gemini API key দিন।
Installer: `npm run tauri build` (output: `src-tauri/target/release/bundle/nsis`).

## Safety ও privacy
- File delete, delete/remove button ও 18+ site-এ permission চায়। Call ও send permission ছাড়া হয়।
- Voice ও (আপনি পাঠালে) screenshot Google-এ যায়।
- History শুধু নিজের PC-তে থাকে; লেখা message রাখা হয় না।

## Limitations
Button খোঁজা app-এর উপর নির্ভর করে। শুধু primary screen capture হয়।
