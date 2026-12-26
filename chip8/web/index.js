import init, * as wasm from "./wasm.js"

//constants and basic setup
const WIDTH = 64
const HEIGHT = 32
const SCALE = 15
const TICKS_PER_FRAME = 10
let anim_frame = 0

const canvas = document.getElementById("canvas")
canvas.width = WIDTH * SCALE
canvas.height = HEIGHT * SCALE

const ctx = canvas.getContext("2d");
ctx.fillStyle = "black"
ctx.fillRect(0, 0, WIDTH * SCALE, HEIGHT * SCALE)

const audio = new AudioContext()
const beep = audio.createOscillator()
const volume = audio.createGain()
beep.type = "square"
beep.frequency.value = 440
volume.gain.value = 0
beep.connect(volume).connect(audio.destination)
beep.start()

const input = document.getElementById("fileinput")

//load EmuWasm and handle main emulation
async function run() {
    await init()
    const chip8 = new wasm.EmuWasm()

    document.addEventListener("keydown", evt => chip8.keypress(evt, true))
    document.addEventListener("keyup", evt => chip8.keypress(evt, false))

    input.addEventListener("change", function(evt) {
        const file = evt.target.files[0]
        if (!file) return

        audio.resume()
        const fr = new FileReader()
        fr.onload = function() {
            window.cancelAnimationFrame(anim_frame)
            chip8.reset()
            chip8.load_game(new Uint8Array(fr.result))
            mainloop(chip8)
        }
        fr.readAsArrayBuffer(file)
    })
}

run().catch(console.error)

//main emulation loop
function mainloop(chip8) {
    for(let i = 0; i < TICKS_PER_FRAME; i++) {
        chip8.tick()
    }
    volume.gain.value = chip8.is_beeping() ? 0.05 : 0
    chip8.tick_timers()

    //Clear canvas
    ctx.fillStyle = "rgba(0, 0, 0, 0.4)"
    ctx.fillRect(0, 0, WIDTH * SCALE, HEIGHT * SCALE)
    ctx.fillStyle = "white"
    chip8.draw_screen(SCALE)

    anim_frame = window.requestAnimationFrame(() => {
        mainloop(chip8)
    })
}