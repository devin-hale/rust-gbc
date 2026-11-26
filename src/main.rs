#![allow(dead_code)]

use std::{fs, time::Instant};

use crate::{
    cpu::{CPU, T_CYCLE_PRD_NS},
    memory::Memory,
};

mod cpu;
mod io;
mod memory;
mod ppu;
mod utils;

const BG_TILE_WIDTH: u32 = 32 * 8;
const BG_TILE_HEIGHT: u32 = 32 * 8;

const WINDOW_W: u32 = 320;
const WINDOW_H: u32 = 288;

const GB_LCD_W: u32 = 160;
const GB_LCD_H: u32 = 144;

const PIXEL_W: u32 = WINDOW_W / GB_LCD_W;
const PIXEL_H: u32 = WINDOW_H / GB_LCD_H;

fn main() {
    let rom = fs::read("pkm_red.gb").unwrap();

    let mut mem = Memory::new();
    mem.init();
    mem.load_rom(&rom);
    let mut cpu = CPU::new(&mem);

    let running = true;
    while running {
        let now = Instant::now();
        let cycles_to_adv = now.elapsed().as_nanos() / T_CYCLE_PRD_NS as u128;
        let cycles = 0;
        while cycles < cycles_to_adv {
            cpu.tick().unwrap();
        }
    }
}
