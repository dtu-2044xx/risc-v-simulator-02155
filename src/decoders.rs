pub fn decode_func3(instr: u32) -> i8 {
    (instr >> 12 & 0b111) as i8
}

pub fn decode_func7(instr: u32) -> i8 {
    (instr >> 25) as i8
}

pub fn decode_rd(instr: u32) -> i8 {
    (instr >> 7 & 0x01f) as i8
}

pub fn decode_rs1(instr: u32) -> i8 {
    (instr >> 15 & 0x01f) as i8
}

pub fn decode_rs2(instr: u32) -> i8 {
    (instr >> 20 & 0b1_1111) as i8
}

pub fn decode_imm_i(instr: u32) -> i32 {
    (instr as i32) >> 20
}

pub fn decode_imm_s(instr: u32) -> i32 {
    let instr_i = instr as i32;
    ((instr & 0xFE00_0000) as i32 | instr_i << 13 & 0x1F0_0000) >> 20
}

pub fn decode_imm_b(instr: u32) -> i32 {
    ((instr & 0x80000000) as i32
        | (instr as i32) << 23 & 0x40000000
        | (instr as i32) >> 1 & 0x3F000000
        | (instr as i32) << 12 & 0xF00000)
        >> 19
}

pub fn decode_imm_u(instr: u32) -> i32 {
    (instr & 0xFFFFF000) as i32
}

pub fn decode_imm_j(instr: u32) -> i32 {
    let instr_i = instr as i32;

    ((instr & 0x8000_0000) as i32
        | instr_i << 11 & 0x7F80_0000
        | instr_i << 2 & 0x40_0000
        | instr_i >> 9 & 0x3F_F000)
        >> 11
}
