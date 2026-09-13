use std::fmt::Write;

use crate::Instruction;

// x86-64

pub fn x86_64(instructions: &[Instruction], symbol: &str) -> String {
    let label_prefix = symbol.trim_start_matches('_');
    let mut out = String::new();
    let mut label = 0u32;

    writeln!(out, ".globl {symbol}").unwrap();
    writeln!(out, ".p2align 4").unwrap();
    writeln!(out, "{symbol}:").unwrap();
    writeln!(out, "    push rbp").unwrap();
    writeln!(out, "    mov rbp, rsp").unwrap();
    writeln!(out, "    push r12").unwrap();
    writeln!(out, "    sub rsp, 8").unwrap();
    writeln!(out, "    mov r12, rdi").unwrap();

    x86_body(instructions, &mut out, &mut label, label_prefix);

    writeln!(out, "    add rsp, 8").unwrap();
    writeln!(out, "    pop r12").unwrap();
    writeln!(out, "    pop rbp").unwrap();
    writeln!(out, "    ret").unwrap();
    out
}

fn x86_body(instructions: &[Instruction], out: &mut String, label: &mut u32, label_prefix: &str) {
    for instr in instructions {
        match instr {
            Instruction::Noop => {}
            Instruction::MoveRight => writeln!(out, "    inc r12").unwrap(),
            Instruction::MoveLeft => writeln!(out, "    dec r12").unwrap(),
            Instruction::Increment => writeln!(out, "    inc byte ptr [r12]").unwrap(),
            Instruction::Decrement => writeln!(out, "    dec byte ptr [r12]").unwrap(),
            Instruction::Output => {
                writeln!(out, "    movzx edi, byte ptr [r12]").unwrap();
                writeln!(out, "    call _putchar").unwrap();
            }
            Instruction::Input => {
                writeln!(out, "    call _getchar").unwrap();
                writeln!(out, "    xor ecx, ecx").unwrap();
                writeln!(out, "    cmp eax, -1").unwrap();
                writeln!(out, "    cmove eax, ecx").unwrap();
                writeln!(out, "    mov byte ptr [r12], al").unwrap();
            }
            Instruction::Loop(body) => {
                let n = *label;
                *label += 1;
                writeln!(out, "L{label_prefix}_h{n}:").unwrap();
                writeln!(out, "    cmp byte ptr [r12], 0").unwrap();
                writeln!(out, "    je L{label_prefix}_t{n}").unwrap();
                x86_body(body, out, label, label_prefix);
                writeln!(out, "    jmp L{label_prefix}_h{n}").unwrap();
                writeln!(out, "L{label_prefix}_t{n}:").unwrap();
            }
        }
    }
}

// aarch64 (Apple Silicon)

pub fn arm64(instructions: &[Instruction], symbol: &str) -> String {
    let label_prefix = symbol.trim_start_matches('_');
    let mut out = String::new();
    let mut label = 0u32;

    writeln!(out, ".globl {symbol}").unwrap();
    writeln!(out, ".p2align 2").unwrap();
    writeln!(out, "{symbol}:").unwrap();
    writeln!(out, "    stp x29, x30, [sp, #-32]!").unwrap();
    writeln!(out, "    mov x29, sp").unwrap();
    writeln!(out, "    str x19, [sp, #16]").unwrap();
    writeln!(out, "    mov x19, x0").unwrap();

    arm_body(instructions, &mut out, &mut label, label_prefix);

    writeln!(out, "    ldr x19, [sp, #16]").unwrap();
    writeln!(out, "    ldp x29, x30, [sp], #32").unwrap();
    writeln!(out, "    ret").unwrap();
    out
}

fn arm_body(instructions: &[Instruction], out: &mut String, label: &mut u32, label_prefix: &str) {
    for instr in instructions {
        match instr {
            Instruction::Noop => {}
            Instruction::MoveRight => writeln!(out, "    add x19, x19, #1").unwrap(),
            Instruction::MoveLeft => writeln!(out, "    sub x19, x19, #1").unwrap(),
            Instruction::Increment => {
                writeln!(out, "    ldrb w0, [x19]").unwrap();
                writeln!(out, "    add w0, w0, #1").unwrap();
                writeln!(out, "    strb w0, [x19]").unwrap();
            }
            Instruction::Decrement => {
                writeln!(out, "    ldrb w0, [x19]").unwrap();
                writeln!(out, "    sub w0, w0, #1").unwrap();
                writeln!(out, "    strb w0, [x19]").unwrap();
            }
            Instruction::Output => {
                writeln!(out, "    ldrb w0, [x19]").unwrap();
                writeln!(out, "    bl _putchar").unwrap();
            }
            Instruction::Input => {
                writeln!(out, "    bl _getchar").unwrap();
                writeln!(out, "    cmn w0, #1").unwrap();
                writeln!(out, "    csel w0, wzr, w0, eq").unwrap();
                writeln!(out, "    strb w0, [x19]").unwrap();
            }
            Instruction::Loop(body) => {
                let n = *label;
                *label += 1;
                writeln!(out, "L{label_prefix}_h{n}:").unwrap();
                writeln!(out, "    ldrb w0, [x19]").unwrap();
                writeln!(out, "    cbz w0, L{label_prefix}_t{n}").unwrap();
                arm_body(body, out, label, label_prefix);
                writeln!(out, "    b L{label_prefix}_h{n}").unwrap();
                writeln!(out, "L{label_prefix}_t{n}:").unwrap();
            }
        }
    }
}
