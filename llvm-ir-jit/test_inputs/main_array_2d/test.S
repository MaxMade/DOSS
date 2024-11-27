.file 0 "test.c"
.global main
.global printf

.section .rodata
.align 1
__const.main.values:
.byte 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07
.byte 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f
.byte 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17
.align 1
.str:
.byte 0x76, 0x61, 0x6c, 0x75, 0x65, 0x73, 0x5b, 0x25, 0x64, 0x5d, 0x5b, 0x25, 0x64, 0x5d, 0x20, 0x3d, 0x20, 0x25, 0x64, 0x0a, 0x00
.align 1
.str.1:
.byte 0x25, 0x64, 0x0a, 0x00

.section .bss

.section .data

.section .text
.loc 0 3 0
main:
    push %rbp
    mov %rsp, %rbp
    sub $144, %rsp
  .L1:
    mov %r12, -16(%rbp, 1)
    mov %r13, -24(%rbp, 1)
    mov %r14, -32(%rbp, 1)
    mov %r15, -40(%rbp, 1)
    mov %edi, %r15d
    mov %rsi, %r14
    jmp .L2
  .L2:
    movl $0, -92(%rbp, 1)
    mov %r15d, -96(%rbp, 1)
    mov %r14, -8(%rbp, 1)
    .loc 0 5 7
    lea -132(%rbp, 1), %rdi
    lea __const.main.values(%rip), %r15
    .loc 0 5 7
    mov %r15, %rsi
    .loc 0 5 7
    mov $24, %rdx
    .loc 0 5 7
    mov $0, %cl
    mov %rax, -48(%rbp, 1)
    mov %r11, -56(%rbp, 1)
    .loc 0 5 7
    call llvm.memcpy.p0.p0.i64
    mov -48(%rbp, 1), %rax
    mov -56(%rbp, 1), %r11
    .loc 0 11 6
    movl $0, -100(%rbp, 1)
    .loc 0 12 11
    movl $0, -104(%rbp, 1)
    .loc 0 12 7
    jmp .L3
  .L3:
    .loc 0 12 18
    mov -104(%rbp, 1), %r15d
    cmp $3, %r15d
    jl .L5
  .L4:
    .loc 0 12 2
    jmp .L12
  .L5:
    .loc 0 13 12
    movl $0, -108(%rbp, 1)
    .loc 0 13 8
    jmp .L6
  .L6:
    .loc 0 13 19
    mov -108(%rbp, 1), %r15d
    cmp $8, %r15d
    jl .L8
  .L7:
    .loc 0 13 3
    jmp .L11
  .L8:
    .loc 0 14 36
    mov -104(%rbp, 1), %r15d
    .loc 0 14 39
    mov -108(%rbp, 1), %r14d
    .loc 0 14 49
    mov -104(%rbp, 1), %r13d
    .loc 0 14 42
    movsx %r13d, %r12
    lea -132(%rbp, %r12, 8), %r13
    .loc 0 14 52
    mov -108(%rbp, 1), %r12d
    .loc 0 14 42
    movsx %r12d, %r11
    lea 0(%r13, %r11, 1), %r12
    .loc 0 14 42
    mov (%r12), %r13b
    .loc 0 14 42
    movsx %r13b, %r12d
    lea .str(%rip), %r13
    .loc 0 14 4
    mov %r13, %rdi
    .loc 0 14 4
    mov %r15d, %esi
    .loc 0 14 4
    mov %r14d, %edx
    .loc 0 14 4
    mov %r12d, %ecx
    mov %r11, -56(%rbp, 1)
    .loc 0 14 4
    call printf
    mov -56(%rbp, 1), %r11
    .loc 0 14 4
    mov %eax, %r15d
    .loc 0 15 18
    mov -104(%rbp, 1), %r15d
    .loc 0 15 11
    movsx %r15d, %r14
    lea -132(%rbp, %r14, 8), %r15
    .loc 0 15 21
    mov -108(%rbp, 1), %r14d
    .loc 0 15 11
    movsx %r14d, %r13
    lea 0(%r15, %r13, 1), %r14
    .loc 0 15 11
    mov (%r14), %r15b
    .loc 0 15 11
    movsx %r15b, %r14d
    .loc 0 15 8
    mov -100(%rbp, 1), %r15d
    .loc 0 15 8
    mov %r15d, %r13d
    .loc 0 15 8
    add %r14d, %r13d
    .loc 0 15 8
    mov %r13d, -100(%rbp, 1)
    .loc 0 16 3
    jmp .L9
  .L9:
    .loc 0 13 27
    mov -108(%rbp, 1), %r15d
    .loc 0 13 27
    mov %r15d, %r14d
    .loc 0 13 27
    add $1, %r14d
    .loc 0 13 27
    mov %r14d, -108(%rbp, 1)
    .loc 0 13 3
    jmp .L6
  .L10:
    .loc 0 17 2
    jmp .L11
  .L11:
    .loc 0 12 26
    mov -104(%rbp, 1), %r15d
    .loc 0 12 26
    mov %r15d, %r14d
    .loc 0 12 26
    add $1, %r14d
    .loc 0 12 26
    mov %r14d, -104(%rbp, 1)
    .loc 0 12 2
    jmp .L3
  .L12:
    .loc 0 19 17
    mov -100(%rbp, 1), %r15d
    lea .str.1(%rip), %r14
    .loc 0 19 2
    mov %r14, %rdi
    .loc 0 19 2
    mov %r15d, %esi
    mov %rcx, -64(%rbp, 1)
    mov %rdx, -72(%rbp, 1)
    mov %r11, -56(%rbp, 1)
    .loc 0 19 2
    call printf
    mov -64(%rbp, 1), %rcx
    mov -72(%rbp, 1), %rdx
    mov -56(%rbp, 1), %r11
    .loc 0 19 2
    mov %eax, %r15d
    mov $0, %eax
    mov -16(%rbp, 1), %r12
    mov -24(%rbp, 1), %r13
    mov -32(%rbp, 1), %r14
    mov -40(%rbp, 1), %r15
    mov %rbp, %rsp
    pop %rbp
    .loc 0 21 2
    ret

llvm.memcpy.p0.p0.i64:
    push %rbp
    mov %rsp, %rbp
    mov %rdi, %rax
    mov %rdx, %rcx
    shr $3, %rcx
    rep movsq
    mov %rdx, %rcx
    and $7, %rcx
    rep movsb
    mov %rbp, %rsp
    pop %rbp
    ret

