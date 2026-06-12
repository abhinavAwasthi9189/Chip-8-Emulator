use std::{fs::File,io::{self,Read}};
use std::path::Path;

struct memory{
    mem: [u8; 4096],
}

struct registers {
    v: [u8; 16],//the V[15] register is used as a flag for some instructions, so not to be used as a general purpose register
    i: u16,
    pc: u16,
    sp: u8,
    sound_timer: u8,
    delay_timer: u8,
}

struct stack {
    stack: [u16; 16],
}

impl memory {
    fn new() -> Self {
        Self { mem: [0; 4096] }
    }
}

impl registers {
    fn new() -> Self {
        Self {
            v: [0; 16],
            i: 0,
            pc: 0x200,//PC starts at 0x1FF because the first 512 bytes of memory are reserved for the interpreter
            sp: 0,
            sound_timer: 0,
            delay_timer: 0,
        }
    }
}

impl stack {
    fn new() -> Self {
        Self { stack: [0; 16] }
    }
}

struct cpu {
    mem: memory,
    reg: registers,
    stack: stack,
}

impl cpu {
    fn new() -> Self {
        Self {
            mem: memory::new(),
            reg: registers::new(),
            stack: stack::new(),
        }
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

        println!("Successfully loaded {} bytes into RAM starting at 0x200.", bytes_read);
        
        Ok(())
    }

    fn cycle(&mut self) -> u16{
        let pc = &mut self.reg.pc;
        let hb=self.mem.mem[*pc as usize] as u16;//the high bytes
        let lb=self.mem.mem[(*pc + 1) as usize] as u16;//the lower bytes
        let opcode:u16 = (hb<<8)|lb;//combine them to make the opcode

        *pc+=2;//moving pc forward
        return opcode;
    }

    fn interpret(&mut self, opcode:u16){
        let instype = (opcode & 0xF000) >> 12;//to get what type of instruction it is
        match instype{//we do what that type of instruction might as for
            0x0 => {},
            0x1 => {},
            0x2 => {},
            0x3 => {},
            0x4 => {},
            0x5 => {},
            0x6 => {},
            0x7 => {},
            0x8 => {
                // 1. Isolate the internal variables
                let x = ((opcode & 0x0F00) >> 8) as usize;
                let vx= self.reg.v[x];
                let y = ((opcode & 0x00F0) >> 4) as usize;
                let vy= self.reg.v[y];
                let variant = opcode & 0x000F; // Extract the last 4 bits
                match variant{
                    0x0 => {self.reg.v[x]=vy;},
                    0x1 => {self.reg.v[x]=vx|vy;},
                    0x2 => {self.reg.v[x]=vx&vy;},
                    0x3 => {self.reg.v[x]=vx^vy;},
                    0x4 => {
                        let result = vx as u16 + vy as u16;
                        //check for overflow
                        if result > 0xFF {
                            self.reg.v[0xF] = 1; // Carry flag set: overflow occurred!
                        } else {
                            self.reg.v[0xF] = 0; // Carry flag cleared: no overflow
                        }
                        self.reg.v[x] = result as u8;},
                    0x5 => {
                        if vx >= vy{//negative result checker
                                self.reg.v[0xF] = 1; //+
                            } else {
                                self.reg.v[0xF] = 0; //-
                            }
                        self.reg.v[x]=vx.wrapping_sub(vy);
                    },
                    0x6 => {
                        self.reg.v[0xF] = vx & 1; // Check LSB of vx
                        self.reg.v[x] = vx >> 1;  // Shift vx right by 1
                    },
                    0x7 => {
                        if vx <= vy{//negative result checker
                                self.reg.v[0xF] = 1; //+
                            } else {
                                self.reg.v[0xF] = 0; //-
                            }
                        self.reg.v[x]=vy.wrapping_sub(vx);
                    },
                    0xE => {
                        self.reg.v[0xF] = (vx & 0x80) >> 7;// Check MSB of vx
                        self.reg.v[x] = vx << 1;                // Shift vx left by 1
                    }
                    _ => {}
                }

            },
            0x9 => {},
            0xA => {},
            0xB => {},
            0xC => {},
            0xD => {},
            0xE => {},
            0xF => {},
            _ => {},
        }
    }
}


//not know how to display right now.
fn main() {
    //Initialize your emulator state
    let mut cpu = cpu::new();

    //write the rom address
    let mut rom_path = String::new();
    io::stdin()
        .read_line(&mut rom_path)
        .trim()
        .expect("Failed to read line");

    //Get the ROM into the CPU
    match cpu.load_rom(rom_path) {
        Ok(()) => {
            println!("ROM loaded successfully! Starting emulation loop...");
            // Your execution loop will eventually go here
        }
        Err(error) => {
            // If it failed, we print the exact OS error (e.g., "No such file or directory")
            eprintln!("Error: Failed to load ROM from '{}'. Details: {}", rom_path, error);
            println!("Please check if the file path is correct and try again.");
            // Exit the program gracefully without crashing the whole terminal
            std::process::exit(1);
        }
    }
}

