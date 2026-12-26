# CHIP-8 Emulator

A CHIP-8 emulator written in Rust, compiled to WebAssembly and played in the browser.

## Run it

You need [Git](https://git-scm.com/) and [Python 3](https://www.python.org/). The compiled WebAssembly is included, so you don't need Rust just to play.

```bash
git clone https://github.com/Samanyu-Madhavarao/chip8-emulator.git
cd chip8-emulator/chip8/web
python -m http.server 8000
```

On macOS or Linux, use `python3` if `python` isn't found.

Open <http://localhost:8000>, choose **Upload a Chip-8 game**, and pick a file from `chip8/ROMs` (try `PONG`). Press `Ctrl+C` in the terminal to stop the server.

Opening `index.html` directly won't work, because browsers block modules and WebAssembly loading over `file://`.

## Controls

CHIP-8 has a 16-button keypad, mapped to the keyboard like this:

```
Keyboard          CHIP-8
1 2 3 4           1 2 3 C
Q W E R     →     4 5 6 D
A S D F           7 8 9 E
Z X C V           A 0 B F
```

Buttons do different things in each game. In Pong, the left paddle uses `1` / `Q` and the right paddle uses `4` / `R`.

## Rebuild after changing the Rust code

Install [Rust](https://rustup.rs/) (on Windows, include the Visual Studio C++ build tools if asked), then install wasm-pack once:

```bash
cargo install wasm-pack
```

From the repository root:

```bash
cd chip8/wasm
wasm-pack build --target web
cp pkg/wasm.js pkg/wasm_bg.wasm ../web/
```

The `cp` command also works in PowerShell if you add a comma between the two source files: `cp pkg/wasm.js, pkg/wasm_bg.wasm ../web/`.

Restart the server and hard-refresh the page (`Ctrl+F5`).

## Project layout

| Path | Contents |
| --- | --- |
| `chip8/chip8_core` | Emulator core: CPU, memory, display, timers |
| `chip8/wasm` | WebAssembly wrapper: keyboard input and canvas drawing |
| `chip8/web` | Web page and compiled WebAssembly |
| `chip8/ROMs` | Games to load |

## Known limitations

- There is no sound.
- Some flicker is normal, because CHIP-8 games erase and redraw sprites to move them.
- An unsupported opcode or oversized ROM stops the emulator. Reload the page to recover.