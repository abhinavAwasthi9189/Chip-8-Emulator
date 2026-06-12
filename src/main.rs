use minifb::{Key, Scale, Window, WindowOptions};
use rand::random;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};
use std::{
    fs::File,
    io::{self, Read},
};


struct Memory {
    mem: [u8; 4096],
}

struct Registers {
    v: [u8; 16], //the V[15] register is used as a flag for some instructions, so not to be used as a general purpose register
    i: u16,
    pc: u16, //sp is inside of the stack
    sound_timer: u8,
    delay_timer: u8,
}

struct Stack {
    stack: [u16; 16],
    sp: isize,
}

impl Memory {
    fn new() -> Self {
        Self { mem: [0; 4096] }
    }
}

impl Registers {
    fn new() -> Self {
        Self {
            v: [0; 16],
            i: 0,
            pc: 0x200, //PC starts at 0x1FF because the first 512 bytes of memory are reserved for the interpreter
            sound_timer: 0,
            delay_timer: 0,
        }
    }
}

impl Stack {
    fn new() -> Self {
        Self {
            stack: [0; 16],
            sp: -1,
        }
    }

    fn push(&mut self, value: u16) {
        if self.sp < 15 {
            self.sp += 1;
            self.stack[self.sp as usize] = value;
        } else {
            println!("Stack overflow!");
        }
    }

    fn pop(&mut self) -> u16 {
        if self.sp == -1 {
            panic!("stack underflow");
        } else {
            let value = self.stack[self.sp as usize];
            self.sp -= 1;
            return value;
        }
    }
}

struct Cpu {
    mem: Memory,
    reg: Registers,
    stack: Stack,

    pub screen: [u8; 64 * 32],
    pub draw_flag: bool,

    pub keypad: [bool; 16],
}

impl Cpu {
    fn new() -> Self {
        let mut cpu = Self {
            mem: Memory::new(),
            reg: Registers::new(),
            stack: Stack::new(),
            screen: [0; 64 * 32],
            draw_flag: false,
            keypad: [false; 16],
        };
        //initialize the font.
        for i in 0..FONT_SET.len() {
            cpu.mem.mem[i] = FONT_SET[i];
        }
        return cpu;
    }

    // We pass a path to the file we want to load
    pub fn load_rom<P: AsRef<Path>>(&mut self, path: P) -> std::io::Result<()> {
        // 1. Attempt to open the file on the hard drive
        let mut file = File::open(path)?;

        // 2. Create a mutable reference to the target area of our RAM
        // This is a slice starting at 0x200 (512) to the end of the array
        let target_memory_slice = &mut self.mem.mem[0x200..];

        // 3. Read the file bytes directly into our memory slice
        // The read() function returns how many bytes were actually read
        let bytes_read = file.read(target_memory_slice)?;

        println!(
            "Successfully loaded {} bytes into RAM starting at 0x200.",
            bytes_read
        );

        Ok(())
    }

    fn cycle(&mut self) -> u16 {
        let pc = &mut self.reg.pc;
        let hb = self.mem.mem[*pc as usize] as u16; //the high bytes
        let lb = self.mem.mem[(*pc + 1) as usize] as u16; //the lower bytes
        let opcode: u16 = (hb << 8) | lb; //combine them to make the opcode

        *pc += 2; //moving pc forward
        return opcode;
    }

    fn interpret(&mut self, opcode: u16) {
        let instype = (opcode & 0xF000) >> 12; //to get what type of instruction it is
        match instype {
            //we do what that type of instruction might as for
            0x0 => {
                let nnn = (opcode & 0x0FFF) as u16;
                match nnn {
                    0x0E0 => {
                        self.screen = [0; 64 * 32];
                        self.draw_flag = true;
                    }
                    0x0EE => {
                        let addr = self.stack.pop();
                        self.reg.pc = addr;
                    }
                    _ => {}
                }
            }
            0x1 => {
                let nnn = (opcode & 0x0FFF) as u16;
                self.reg.pc = nnn;
            }
            0x2 => {
                let nnn = (opcode & 0x0FFF) as u16;
                self.stack.push(self.reg.pc);
                self.reg.pc = nnn;
            }
            0x3 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let nn = (opcode & 0x00FF) as u8;
                if vx == nn {
                    self.reg.pc += 2;
                }
            }
            0x4 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let nn = (opcode & 0x00FF) as u8;
                if vx != nn {
                    self.reg.pc += 2;
                }
            }
            0x5 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let y = ((opcode & 0x00F0) >> 4) as usize;
                let vy = self.reg.v[y];
                let variant = opcode & 0x000F;
                if variant == 0x0 {
                    if vx == vy {
                        self.reg.pc += 2;
                    }
                } else {
                    println!("error cause 0x5xyh here h is not 0");
                }
            }
            0x6 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let nn = (opcode & 0x00FF) as u8;
                self.reg.v[x] = nn;
            }
            0x7 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let nn = (opcode & 0x00FF) as u8;
                self.reg.v[x] = self.reg.v[x].wrapping_add(nn);
            }
            0x8 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let y = ((opcode & 0x00F0) >> 4) as usize;
                let vy = self.reg.v[y];
                let variant = opcode & 0x000F; // Extract the last 4 bits
                match variant {
                    0x0 => {
                        self.reg.v[x] = vy;
                    }
                    0x1 => {
                        self.reg.v[x] = vx | vy;
                    }
                    0x2 => {
                        self.reg.v[x] = vx & vy;
                    }
                    0x3 => {
                        self.reg.v[x] = vx ^ vy;
                    }
                    0x4 => {
                        let result = vx as u16 + vy as u16;
                        //check for overflow
                        if result > 0xFF {
                            self.reg.v[0xF] = 1; // Carry flag set: overflow occurred!
                        } else {
                            self.reg.v[0xF] = 0; // Carry flag cleared: no overflow
                        }
                        self.reg.v[x] = result as u8;
                    }
                    0x5 => {
                        if vx >= vy {
                            //negative result checker
                            self.reg.v[0xF] = 1; //+
                        } else {
                            self.reg.v[0xF] = 0; //-
                        }
                        self.reg.v[x] = vx.wrapping_sub(vy);
                    }
                    0x6 => {
                        self.reg.v[0xF] = vx & 1; // Check LSB of vx
                        self.reg.v[x] = vx >> 1; // Shift vx right by 1
                    }
                    0x7 => {
                        if vx <= vy {
                            //negative result checker
                            self.reg.v[0xF] = 1; //+
                        } else {
                            self.reg.v[0xF] = 0; //-
                        }
                        self.reg.v[x] = vy.wrapping_sub(vx);
                    }
                    0xE => {
                        self.reg.v[0xF] = (vx & 0x80) >> 7; // Check MSB of vx
                        self.reg.v[x] = vx << 1; // Shift vx left by 1
                    }
                    _ => {}
                }
            }
            0x9 => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let y = ((opcode & 0x00F0) >> 4) as usize;
                let vy = self.reg.v[y];
                let variant = opcode & 0x000F;
                if variant == 0x0 {
                    if vx != vy {
                        self.reg.pc += 2;
                    }
                } else {
                    println!("error cause 0x9xyh here h is not 0");
                }
            }
            0xA => {
                let nnn = (opcode & 0x0FFF) as u16;
                self.reg.i = nnn;
            }
            0xB => {
                let nnn = (opcode & 0x0FFF) as u16;
                let v0 = self.reg.v[0];
                let result = nnn + (v0 as u16);
                self.reg.pc = result;
            }
            0xC => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let nn = (opcode & 0x00FF) as u8;
                let rand_byte: u8 = random(); //way to get random bytes
                self.reg.v[x] = rand_byte & nn;
            }
            0xD => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let y: usize = ((opcode & 0x00F0) >> 4) as usize;
                let vy = self.reg.v[y];
                let n = (opcode & 0x000F) as usize;

                self.reg.v[0xF] = 0; //default

                for row in 0..n {
                    // Read the 8-pixel byte from RAM starting at Index Register I
                    let sprite_byte = self.mem.mem[(self.reg.i as usize) + row];

                    // Loop through all 8 bits (pixels) inside that byte from left to right
                    for col in 0..8 {
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            // standard CHIP-8 wrapping rule for screens
                            let screen_x = ((vx as usize) + col) % 64;
                            let screen_y = ((vy as usize) + row) % 32;

                            // If using a flat 1D array for your screen tracking:
                            let pixel_index = screen_x + (screen_y * 64);
                            // 2. Check for the collision condition!
                            // If the screen pixel is ALREADY active (1), it will flip to 0.
                            if self.screen[pixel_index] == 1 {
                                self.reg.v[0xF] = 1; // Collision detected!
                            }

                            // 3. XOR the sprite pixel onto the screen
                            self.screen[pixel_index] ^= 1;
                        }
                    }
                }
                self.draw_flag = true;
            }
            0xE => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let nn = (opcode & 0x00FF) as u8;
                match nn {
                    0xA1 => {
                        if self.keypad[vx as usize] == false {
                            self.reg.pc += 2;
                        }
                    }
                    0x9E => {
                        if self.keypad[vx as usize] == true {
                            self.reg.pc += 2;
                        }
                    }
                    _ => {}
                }
            }
            0xF => {
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx = self.reg.v[x];
                let nn = (opcode & 0x00FF) as u8;
                match nn {
                    0x07 => {
                        self.reg.v[x] = self.reg.delay_timer;
                    }
                    0x0A => {
                        //checks if any key was pressed if yes. go forward.
                        let mut key_pressed = false;
                        for i in 0..16 {
                            if self.keypad[i] {
                                self.reg.v[x] = i as u8;
                                key_pressed = true;
                                break;
                            }
                        }
                        // If no key was pressed, run this instruction again on the next cycle
                        if !key_pressed {
                            self.reg.pc -= 2;
                        }
                    }
                    0x15 => {
                        self.reg.delay_timer = self.reg.v[x];
                    }
                    0x18 => {
                        //for sound working system
                        self.reg.sound_timer = self.reg.v[x];
                    }
                    0x1E => {
                        //adds register vx with i
                        self.reg.i = self.reg.i.wrapping_add(vx as u16);
                    }
                    0x29 => {
                        //it gets the font for the system
                        let font_character = self.reg.v[x] as u16;
                        self.reg.i = font_character * 5; //as each sprite takes 5 bytes of memory space.
                    }
                    0x33 => {
                        //system to store large number. hence usually the score. so need to be broken down.
                        let value = self.reg.v[x];

                        let hundreds = value / 100;
                        let tens = (value / 10) % 10;
                        let ones = value % 10;

                        let i_idx = self.reg.i as usize;
                        self.mem.mem[i_idx] = hundreds;
                        self.mem.mem[i_idx + 1] = tens;
                        self.mem.mem[i_idx + 2] = ones;
                    }
                    0x55 => {
                        //Store registers V0 through Vx in memory starting at location I
                        let i_idx = self.reg.i as usize;
                        for reg_idx in 0..=x {
                            self.mem.mem[i_idx + reg_idx] = self.reg.v[reg_idx];
                        }
                    }
                    0x65 => {
                        //Read registers V0 through Vx from memory starting at location I
                        let i_idx = self.reg.i as usize;
                        for reg_idx in 0..=x {
                            self.reg.v[reg_idx] = self.mem.mem[i_idx + reg_idx];
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn update_timers(&mut self) {
        if self.reg.delay_timer > 0 {
            self.reg.delay_timer -= 1;
        }
        if self.reg.sound_timer > 0 {
            self.reg.sound_timer -= 1;
        }
    }
}

fn map_key(key: Key) -> Option<usize> {
    match key {
        // Row 1
        Key::Key1 => Some(0x1),
        Key::Key2 => Some(0x2),
        Key::Key3 => Some(0x3),
        Key::Key4 => Some(0xC), // Maps '4' to hex key C

        // Row 2
        Key::Q => Some(0x4),
        Key::W => Some(0x5),
        Key::E => Some(0x6),
        Key::R => Some(0xD), // Maps 'R' to hex key D

        // Row 3
        Key::A => Some(0x7),
        Key::S => Some(0x8),
        Key::D => Some(0x9),
        Key::F => Some(0xE), // Maps 'F' to hex key E

        // Row 4
        Key::Z => Some(0xA),
        Key::X => Some(0x0), // Maps 'X' to hex key 0
        Key::C => Some(0xB),
        Key::V => Some(0xF), // Maps 'V' to hex key F

        _ => None, // Any other key pressed on the keyboard is ignored
    }
}

const FONT_SET: [u8; 80] = [
    //each sprite takes 5 bytes of space.
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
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
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

//not know how to display right now.
fn main() {
    //Initialize your emulator state
    let mut cpu = Cpu::new();

    //write the rom address
    let mut rom_path = String::new();
    io::stdin()
        .read_line(&mut rom_path)
        .expect("Failed to read line");
    rom_path = rom_path.trim().to_string();

    //Get the ROM into the CPU
    match cpu.load_rom(&rom_path) {
        Ok(()) => {
            println!("ROM loaded successfully! Starting emulation loop...");
            // Your execution loop will eventually go here
        }
        Err(error) => {
            // If it failed, we print the exact OS error (e.g., "No such file or directory")
            eprintln!(
                "Error: Failed to load ROM from '{}'. Details: {}",
                rom_path, error
            );
            println!("Please check if the file path is correct and try again.");
            // Exit the program gracefully without crashing the whole terminal
            std::process::exit(1);
        }
    }

    //time to make the window!!!!
    let mut window = Window::new(
        "ABHI-8 Emulator", // The title displayed at the top of the window
        64,                // The native width of CHIP-8 screen
        32,                // The native height of CHIP-8 screen
        WindowOptions {
            scale: Scale::X8, // Upscales our tiny 64x32 grid to 640x320 so we can see it!
            ..WindowOptions::default()
        },
    )
    .unwrap_or_else(|e| {
        // If the computer's OS refuses to open a window, crash gracefully with an error
        panic!("Could not open desktop window: {}", e);
    });

    //for me there is less understanding of this part. audio is not done by me, i used help.
    // 1. Initialize the physical host audio channel
    let (_stream, stream_handle) = rodio::OutputStream::try_default()
        .expect("Failed to find a default audio output device");
    
    // 2. Connect a dedicated playback Sink to that speaker channel
    let audio_device = rodio::Sink::try_new(&stream_handle)
        .expect("Failed to initialize audio playback controller");

    // 3. Keep it paused on boot so it's ready to blip
    audio_device.pause();

    // Target duration for 1 single frame at 60Hz (16,666 microseconds)
    let frame_target_time = Duration::from_micros(16666);
    let cpu_operations_per_frame = 10; // 10 operations * 60Hz = 600Hz CPU speed

    // Create a 32-bit pixel buffer between cpu.screen and window ;)
    let mut display_buffer = vec![0u32; 64 * 32];

    println!("Starting emulation loop...");

    // --- MAIN EMULATION LOOP ---
    while window.is_open() && !window.is_key_down(Key::Escape) {//before i used loop but then i could not stop the game when i clicked the exit cross. so i changed it to this.
        cpu.keypad = [false; 16]; //so this helps us clean the keyboard after the frame
        // Start tracking the exact time this frame began
        let frame_start_time = Instant::now();

        //get what keys have been pressed and tell the cpu keypad about it. :3
        let keys = window.get_keys();
        for key in keys {
            if let Some(chip8_index) = map_key(key) {
                cpu.keypad[chip8_index] = true;
            }
        }

        //RUN THE CPU OPERATIONS FOR THIS FRAME
        for _ in 0..cpu_operations_per_frame {
            let opcode = cpu.cycle();
            cpu.interpret(opcode);
        }

        //RUN THE TIMERS AT 60HZ (Once per frame block)
        cpu.update_timers();

        if cpu.reg.sound_timer > 0 {
            // Change play_beep() to the real rodio play method
            audio_device.play(); 
        } else {
            // Change stop_beep() to the real rodio pause method
            audio_device.pause();
        }

        //the draw_flag tells us if there is any change in the cpu.screen or not
        if cpu.draw_flag {
            // Translate your CHIP-8 1-bit tracking data to modern 32-bit hexadecimal colors
            for i in 0..(64 * 32) {
                display_buffer[i] = if cpu.screen[i] == 1 {
                    0xFFFFFF // Active Pixel: Sharp White
                } else {
                    0x000000 // Inactive Pixel: Pure Black
                };
            }

            // Direct the window instance to draw your mapped colors to the monitor
            window
                .update_with_buffer(&display_buffer, 64, 32)
                .unwrap_or_else(|e| {
                    eprintln!("Failed to refresh display: {}", e);
                });

            cpu.draw_flag = false;
        } else {
            // update the window to make it more responsive even if there's no new graphics update
            window.update();
        }

        //CLOCK SYNC: Calculate how much time this work actually took
        let elapsed_time = frame_start_time.elapsed();
        // If we finished our work faster than 16.67ms, sleep for the remaining time
        if elapsed_time < frame_target_time {
            let time_left_to_sleep = frame_target_time - elapsed_time;
            thread::sleep(time_left_to_sleep);
        }
    }
}
