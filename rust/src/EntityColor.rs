#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

#[derive(Debug, Clone, Copy)]
#[repr(u32)] 
pub enum Color {
    NIL = (1<<31) - 1, // Empty color
    
    RGB_RED = 0xFF0000,
    RGB_GREEN = 0x00FF00,
    RGB_BLUE = 0x0000FF,
    RGB_YELLOW = 0xFFFF00,
    RGB_CYAN = 0x00FFFF,
    RGB_MAGENTA = 0xFF00FF,
    RGB_BLACK = 0,
    RGB_WHITE = 0xFFFFFF,
    
    RGB_ORANGE = 0xFF8000,
    RGB_GREY = 0x808080,
    RGB_DARK = 0x404040,
    RGB_LIGHT = 0x0C0C0C,
    
    // Furries!
    
    SP2 = 0xCEB7FF,
    SP1 = 0x8AD8FF
}

pub static COLORS: [Color; 7] = [Color::RGB_RED, Color::RGB_YELLOW, Color::RGB_GREEN, Color::RGB_CYAN, Color::RGB_BLUE, Color::RGB_MAGENTA, Color::RGB_WHITE];