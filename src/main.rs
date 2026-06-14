use actually_beep::beep_with_hz_and_millis;
use minifb::{Key, KeyRepeat, Window, Scale, WindowOptions};
use std::fs;
use std::thread;

const WIDTH: usize = 64;
const HEIGHT: usize = 32;

const HZ: u32 = 459;
const AUDIO_TIME: u32 = 17;

fn main() -> std::io::Result<()> {
    // Allocate RAM
    let mut RAM: [u8; 0x1000] = [0; 0x1000];
    
    // Define all sprites
    let sprites: [u8; 0x50]= [0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
                            0x20, 0x60, 0x20, 0x20, 0x70, // 1
                            0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
                            0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
                            0x90, 0x90, 0xF0, 0x10, 0x10, // 4
                            0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
                            0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
                            0xF0, 0x10, 0x20, 0x40, 0x40, // 7
                            0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
                            0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
                            0xF0, 0x90, 0xF0, 0x90, 0x90, // A
                            0xE0, 0x90, 0xF0, 0x90, 0xE0, // B
                            0xF0, 0x80, 0x80, 0x80, 0xF0, // C
                            0xE0, 0x90, 0x90, 0x90, 0xE0, // D
                            0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
                            0xF0, 0x80, 0xF0, 0x80, 0x80]; // F
    
    // Read in game from folder
    let path = fs::read_dir("./game")?.filter_map(|e| e.ok()).find(|e| e.path().is_file()).unwrap().path();
    let game = fs::read(path)?;
    
    // Copy game and sprites to RAM
    RAM[0x200..0x200 + game.len()].copy_from_slice(&game);
    RAM[0..sprites.len()].copy_from_slice(&sprites);

    // Set up vbuffer and draw window
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
    let mut options = WindowOptions::default();
    options.scale = Scale::X16;
    let mut window = Window::new(
        "Test - ESC to exit",
        WIDTH,
        HEIGHT,
        options,
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    // Limit to max ~60 fps update rate
    window.set_target_fps(60);

    // Register instantiation
    let mut V: [u8; 16] = [0; 16];
    let mut I: u16 = 0;

    // Timer instantition
    let mut delay: u8 = 0;
    let mut sound: u8 = 0;

    // System pointer instantiation
    let mut PC: u16 = 0x200u16;
    let mut SP: u8 = 0;

    // Stack instantiation
    let mut stack: [u16; 16] = [0; 16];

    // Test operations
    /* let op: u16 = 0x1DAFu16;
    cpu(op, &mut buffer, &mut V, &mut I, &mut delay, &mut sound, &mut PC, &mut SP, &mut stack, &RAM);
    PC += 2;
    println!("V1: {:02X} \nV2: {:02X} \nVF: {:02X} \nI: {:04X} \nPC: {:04X}", V[1], V[2], V[0xF], I, PC); */

    
    // Emulation event loop (runs at 60 Hz)
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Decrement delay timer
        if delay > 0 {
            delay -= 1;
        }
        // Generate sound if sound timer is nonzero
        if sound > 0 {
            thread::spawn(|| {
                let _ = beep_with_hz_and_millis(HZ, AUDIO_TIME);
            });
            println!("beep");
            sound -= 1;
        }

        // CPU running at ~480 Hz
        for _ in 0..8 {
            println!("{:02X}{:02X}", RAM[PC as usize], RAM[PC as usize + 1]);
            cpu((u16::from(RAM[PC as usize]) << 8) | u16::from(RAM[PC as usize + 1]), &mut buffer, &mut V, &mut I, &mut delay, &mut sound, &mut PC, &mut SP, &mut stack, &mut RAM, &window);
            PC += 2;
        }

        // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .unwrap();
    }
   
    
    // Ends program, something something needed to read a file
    Ok(())
}

// Emulates CPU operations
fn cpu(op: u16, buffer: &mut Vec<u32>, V: &mut [u8], I: &mut u16, delay: &mut u8, sound: &mut u8, PC: &mut u16, SP: &mut u8, stack: &mut [u16], RAM: &mut [u8], window: &Window) {
     match op {
        0x00E0u16 => { // Clear screen
            buffer.fill(0);
        },
        0x00EEu16 => { // Return from subroutine
            *PC = stack[*SP as usize];
            *SP -= 1;
        },
        x if (x & 0xF000u16) == 0x1000u16 => { // Jumps to address (1nnn)
            *PC = op & 0x0FFFu16;
            *PC -= 2;
        },
        x if (x & 0xF000u16) == 0x2000u16 => { // Calls subroutine (2nnn)
            *SP += 1;
            stack[*SP as usize] = *PC;
            *PC = op & 0x0FFFu16;
            *PC -= 2;
        },
        x if (x & 0xF000u16) == 0x3000u16 => { // Skips instruction if Vx == 00kk
            if u16::from(V[((op & 0x0FFFu16) >> 8) as usize]) == (op & 0x00FFu16) {
                *PC += 2;
            }
        },
        x if (x & 0xF000u16) == 0x4000u16 => { // Skips instruction if Vx != 00kk
            if u16::from(V[((op & 0x0FFFu16) >> 8) as usize]) != (op & 0x00FFu16) {
                *PC += 2;
            }
        },
        x if (x & 0xF00Fu16) == 0x5000u16 => { // Skips instruction if Vx == Vy
            if V[((op & 0x0FFFu16) >> 8) as usize] == V[((op & 0x00FFu16) >> 4) as usize] {
                *PC += 2;
            }
        },
        x if (x & 0xF000u16) == 0x6000u16 => { // Sets Vx to 00kk
            V[((op & 0x0FFFu16) >> 8) as usize] = op as u8;
        },
        x if (x & 0xF000u16) == 0x7000u16 => { // Sets Vx to Vx + 00kk
            V[((op & 0x0FFFu16) >> 8) as usize] = V[((op & 0x0FFFu16) >> 8) as usize].wrapping_add(op as u8);
        },
        x if (x & 0xF00Fu16) == 0x8000u16 => { // Sets Vx to Vy
            V[((op & 0x0FFFu16) >> 8) as usize] = V[((op & 0x00FFu16) >> 4) as usize];
        },
        x if (x & 0xF00Fu16) == 0x8001u16 => { // Sets Vx to Vx | Vy
            V[((op & 0x0FFFu16) >> 8) as usize] |= V[((op & 0x00FFu16) >> 4) as usize];
        },
        x if (x & 0xF00Fu16) == 0x8002u16 => { // Sets Vx to Vx & Vy
            V[((op & 0x0FFFu16) >> 8) as usize] &= V[((op & 0x00FFu16) >> 4) as usize];
        },
        x if (x & 0xF00Fu16) == 0x8003u16 => { // Sets Vx to Vx ^ Vy
            V[((op & 0x0FFFu16) >> 8) as usize] ^= V[((op & 0x00FFu16) >> 4) as usize];
        },
        x if (x & 0xF00Fu16) == 0x8004u16 => { // Sets Vx to Vx + Vy, with V0xF as carry
            let (sum, overflow) = V[((op & 0x0FFFu16) >> 8) as usize].overflowing_add(V[((op & 0x00FFu16) >> 4) as usize]);
            V[((op & 0x0FFFu16) >> 8) as usize] = sum;
            V[0xF] = if overflow {1} else {0};
        },
        x if (x & 0xF00Fu16) == 0x8005u16 => { // Sets Vx to Vx - Vy, uses V0xF for signing
            let (res, overflow) = V[((op & 0x0FFFu16) >> 8) as usize].overflowing_sub(V[((op & 0x00FFu16) >> 4) as usize]);
            V[((op & 0x0FFFu16) >> 8) as usize] = res;
            V[0xF] = if overflow {0} else {1};
        },
        x if (x & 0xF00Fu16) == 0x8006u16 => { // Shifts Vx to the right once
            V[0xF] = 0x01u8 & V[((op & 0x0FFFu16) >> 8) as usize];
            V[((op & 0x0FFFu16) >> 8) as usize] >>= 1;
        },
        x if (x & 0xF00Fu16) == 0x8007u16 => { // Sets Vx to Vy - Vx, uses V0xF for signing
            let (res, overflow) = V[((op & 0x00FFu16) >> 4) as usize].overflowing_sub(V[((op & 0x0FFFu16) >> 8) as usize]);
            V[((op & 0x0FFFu16) >> 8) as usize] = res;
            V[0xF] = if overflow {0} else {1};
        },
        x if (x & 0xF00Fu16) == 0x800Eu16 => { // Shifts Vx to the left once
            V[0xF] = (0x80u8 & V[((op & 0x0FFFu16) >> 8) as usize]) >> 7;
            V[((op & 0x0FFFu16) >> 8) as usize] <<= 1;
        },
        x if (x & 0xF00Fu16) == 0x9000u16 => { // Skips instruction if Vx != Vy
            if V[((op & 0x0FFFu16) >> 8) as usize] != V[((op & 0x00FFu16) >> 4) as usize] {
                *PC += 2;
            }
        },
        x if (x & 0xF000u16) == 0xA000u16 => { // Sets I to 0nnn
            *I = op & 0x0FFFu16;
        },
        x if (x & 0xF000u16) == 0xB000u16 => { // Sets PC to 0nnn + V0
            *PC = (op & 0x0FFFu16) + u16::from(V[0]) - 2;
        },
        x if (x & 0xF000u16) == 0xC000u16 => { // Sets Vx to random byte
            V[((op & 0x0FFFu16) >> 8) as usize] = (Box::into_raw(Box::new(123)) as usize >> 1) as u8 & (op & 0x00FFu16) as u8;
        },
        x if (x & 0xF000u16) == 0xD000u16 => { // Display sprite
            let (Vx, Vy) = (u16::from(V[((op >> 8) & 0xF) as usize]), u16::from(V[((op >> 4) & 0xF) as usize]));
            let n = op & 0x000Fu16;
            V[0xF] = 0;
            for i in 0..n { // Iterate through rows of sprite
                let y = ((Vy + i) % 32) as usize;
                for j in 0..8 {
                    let x = ((Vx + j) % 64) as usize;
                    let sprite_bit = (RAM[(*I + i) as usize] >> (7-j)) & 1;
                    // XOR simulation
                    if buffer[(y * 64) + x] == 0 && sprite_bit == 0 { // if 0 ^ 0 == 0
                        continue
                    }
                    else if buffer[(y * 64) + x] != 0 && sprite_bit == 1 { // if 1 ^ 1 == 0
                        buffer[(y * 64) + x] = 0;
                        V[0xF] = 1;
                    }
                    else {
                        buffer[(y * 64) + x] = 0xFFFFFF;
                    }
                }
            }
        },
        x if (x & 0xF0FFu16) == 0xE09Eu16 => { // Skip instruction if Vx key is pressed
            // Determines which Vx key it is
            match V[((op >> 8) & 0xF) as usize] & 0xF {
                0 => {
                    if window.is_key_down(Key::X) {
                        *PC += 2;
                    }
                },
                1 => {
                    if window.is_key_down(Key::Key1) {
                        *PC += 2;
                    }
                },
                2 => {
                    if window.is_key_down(Key::Key2) {
                        *PC += 2;
                    }
                },
                3 => {
                    if window.is_key_down(Key::Key3) {
                        *PC += 2;
                    }
                },
                4 => {
                    if window.is_key_down(Key::Q) {
                        *PC += 2;
                    }
                },
                5 => {
                    if window.is_key_down(Key::W) {
                        *PC += 2;
                    }
                },
                6 => {
                    if window.is_key_down(Key::E) {
                        *PC += 2;
                    }
                },
                7 => {
                    if window.is_key_down(Key::A) {
                        *PC += 2;
                    }
                },
                8 => {
                    if window.is_key_down(Key::S) {
                        *PC += 2;
                    }
                },
                9 => {
                    if window.is_key_down(Key::D) {
                        *PC += 2;
                    }
                },
                10 => {
                    if window.is_key_down(Key::Z) {
                        *PC += 2;
                    }
                },
                11 => {
                    if window.is_key_down(Key::C) {
                        *PC += 2;
                    }
                },
                12 => {
                    if window.is_key_down(Key::Key4) {
                        *PC += 2;
                    }
                },
                13 => {
                    if window.is_key_down(Key::R) {
                        *PC += 2;
                    }
                },
                14 => {
                    if window.is_key_down(Key::F) {
                        *PC += 2;
                    }
                },
                15 => {
                    if window.is_key_down(Key::V) {
                        *PC += 2;
                    }
                },
                _ => {}
            }
        },
        x if (x & 0xF0FFu16) == 0xE0A1u16 => { // Skip instruction if Vx key is NOT pressed
            // Determines which Vx key it is
            match V[((op >> 8) & 0xF) as usize] {
                0 => {
                    if !window.is_key_down(Key::X) {
                        *PC += 2;
                    }
                },
                1 => {
                    if !window.is_key_down(Key::Key1) {
                        *PC += 2;
                    }
                },
                2 => {
                    if !window.is_key_down(Key::Key2) {
                        *PC += 2;
                    }
                },
                3 => {
                    if !window.is_key_down(Key::Key3) {
                        *PC += 2;
                    }
                },
                4 => {
                    if !window.is_key_down(Key::Q) {
                        *PC += 2;
                    }
                },
                5 => {
                    if !window.is_key_down(Key::W) {
                        *PC += 2;
                    }
                },
                6 => {
                    if !window.is_key_down(Key::E) {
                        *PC += 2;
                    }
                },
                7 => {
                    if !window.is_key_down(Key::A) {
                        *PC += 2;
                    }
                },
                8 => {
                    if !window.is_key_down(Key::S) {
                        *PC += 2;
                    }
                },
                9 => {
                    if !window.is_key_down(Key::D) {
                        *PC += 2;
                    }
                },
                10 => {
                    if !window.is_key_down(Key::Z) {
                        *PC += 2;
                    }
                },
                11 => {
                    if !window.is_key_down(Key::C) {
                        *PC += 2;
                    }
                },
                12 => {
                    if !window.is_key_down(Key::Key4) {
                        *PC += 2;
                    }
                },
                13 => {
                    if !window.is_key_down(Key::R) {
                        *PC += 2;
                    }
                },
                14 => {
                    if !window.is_key_down(Key::F) {
                        *PC += 2;
                    }
                },
                15 => {
                    if !window.is_key_down(Key::V) {
                        *PC += 2;
                    }
                },
                _ => {}
            }
        },
        x if (x & 0xF0FFu16) == 0xF007u16 => { // Sets Vx to the delay value
            V[((op & 0x0FFFu16) >> 8) as usize] = *delay;
        },
        x if (x & 0xF0FFu16) == 0xF00Au16 => { // Halts program for input, sets Vx to input key
            V[((op & 0x0FFFu16) >> 8) as usize] = 0;
            while V[((op & 0x0FFFu16) >> 8) as usize] == 0 {
                match window.get_keys_pressed(KeyRepeat::Yes).first() {
                    Some(Key::X) => V[((op & 0x0FFFu16) >> 8) as usize] = 0,
                    Some(Key::Key1) => V[((op & 0x0FFFu16) >> 8) as usize] = 1,
                    Some(Key::Key2) => V[((op & 0x0FFFu16) >> 8) as usize] = 2,
                    Some(Key::Key3) => V[((op & 0x0FFFu16) >> 8) as usize] = 3,
                    Some(Key::Q) => V[((op & 0x0FFFu16) >> 8) as usize] = 4,
                    Some(Key::W) => V[((op & 0x0FFFu16) >> 8) as usize] = 5,
                    Some(Key::E) => V[((op & 0x0FFFu16) >> 8) as usize] = 6,
                    Some(Key::A) => V[((op & 0x0FFFu16) >> 8) as usize] = 7,
                    Some(Key::S) => V[((op & 0x0FFFu16) >> 8) as usize] = 8,
                    Some(Key::D) => V[((op & 0x0FFFu16) >> 8) as usize] = 9,
                    Some(Key::Z) => V[((op & 0x0FFFu16) >> 8) as usize] = 10,
                    Some(Key::C) => V[((op & 0x0FFFu16) >> 8) as usize] = 11,
                    Some(Key::Key4) => V[((op & 0x0FFFu16) >> 8) as usize] = 12,
                    Some(Key::R) => V[((op & 0x0FFFu16) >> 8) as usize] = 13,
                    Some(Key::F) => V[((op & 0x0FFFu16) >> 8) as usize] = 14,
                    Some(Key::V) => V[((op & 0x0FFFu16) >> 8) as usize] = 15,
                    _ => {}
                }
            }
        },
        x if (x & 0xF0FFu16) == 0xF015u16 => { // Sets delay timer to Vx
            *delay = V[((op & 0x0FFFu16) >> 8) as usize];
        },
        x if (x & 0xF0FFu16) == 0xF018u16 => { // Sets sound timer to Vx
            *sound = V[((op & 0x0FFFu16) >> 8) as usize];
        },
        x if (x & 0xF0FFu16) == 0xF01Eu16 => { // Sets I = I + Vx
            *I = I.wrapping_add(u16::from(V[((op & 0x0FFFu16) >> 8) as usize]));
        },
        x if (x & 0xF0FFu16) == 0xF029u16 => { // Sets I = location of digit sprite in Vx
            *I = u16::from(V[((op & 0x0FFFu16) >> 8) as usize]) * 5;
        },
        x if (x & 0xF0FFu16) == 0xF033u16 => { // Sets I, I+1, I+2 = Vx in base 10
            (RAM[*I as usize], RAM[(*I+1) as usize], RAM[(*I+2) as usize]) = (0, 0, 0);
            let mut n: u16 = 3;
            let mut num = V[((op >> 8) & 0xF) as usize];
            while num != 0 {
                n -= 1;
                RAM[(*I+n) as usize] = num % 10;
                num /= 10;
            }
        },
        x if (x & 0xF0FFu16) == 0xF055u16 => { // Stores registers V0 through Vx in memory at I
            let n = ((op >> 8) & 0xF) as usize;
            for i in 0..=n {
                RAM[*I as usize+i] = V[i];
            }
            *I = I.wrapping_add(n as u16+1);
        },
        x if (x & 0xF0FFu16) == 0xF065u16 => { // Stores memory at I in registers V0 through Vx
            let n = ((op >> 8) & 0xF) as usize;
            for i in 0..=n {
                V[i] = RAM[*I as usize+i];
            }
            *I = I.wrapping_add(n as u16+1);
        },
        _ => return
    }
}