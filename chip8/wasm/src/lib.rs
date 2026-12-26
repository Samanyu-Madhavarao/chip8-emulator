use chip8_core::*;
use js_sys::Uint8Array;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

#[wasm_bindgen]
pub struct EmuWasm {
    chip8: Emu,
    ctx: CanvasRenderingContext2d,
}

#[wasm_bindgen]
impl EmuWasm {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<EmuWasm, JsValue> {
        let document = web_sys::window().unwrap().document().unwrap();
        let canvas: HtmlCanvasElement = document
            .get_element_by_id("canvas")
            .ok_or("no element with id 'canvas'")?
            .dyn_into()
            .map_err(|_| "'canvas' is not a canvas")?;
        let ctx = canvas
            .get_context("2d")?
            .ok_or("no 2d context")?
            .dyn_into::<CanvasRenderingContext2d>()
            .map_err(|_| "not a 2d context")?;

        Ok(EmuWasm { chip8: Emu::new(), ctx })
    }

    pub fn tick(&mut self) {
        self.chip8.tick();
    }

    pub fn tick_timers(&mut self) {
        self.chip8.tick_timers();
    }

    pub fn reset(&mut self) {
        self.chip8.reset();
    }

    pub fn keypress(&mut self, evt: KeyboardEvent, pressed: bool) {
        if let Some(button) = key_to_button(&evt.key()) {
            self.chip8.keypress(button, pressed);
        }
    }

    pub fn is_beeping(&self) -> bool {
        self.chip8.is_beeping()
    }

    pub fn load_game(&mut self, data: Uint8Array) {
        self.chip8.load(&data.to_vec());
    }

    // Draws lit pixels using the fill color set by index.js
    pub fn draw_screen(&mut self, scale: usize) {
        for (i, &on) in self.chip8.get_display().iter().enumerate() {
            if on {
                let x = i % SCREEN_WIDTH;
                let y = i / SCREEN_WIDTH;
                self.ctx.fill_rect(
                    (x * scale) as f64,
                    (y * scale) as f64,
                    scale as f64,
                    scale as f64,
                );
            }
        }
    }
}

// Keyboard 1234/qwer/asdf/zxcv -> CHIP-8 123C/456D/789E/A0BF
fn key_to_button(key: &str) -> Option<usize> {
    let button = match key.to_ascii_lowercase().as_str() {
        "1" => 0x1, "2" => 0x2, "3" => 0x3, "4" => 0xC,
        "q" => 0x4, "w" => 0x5, "e" => 0x6, "r" => 0xD,
        "a" => 0x7, "s" => 0x8, "d" => 0x9, "f" => 0xE,
        "z" => 0xA, "x" => 0x0, "c" => 0xB, "v" => 0xF,
        _ => return None,
    };
    Some(button)
}
