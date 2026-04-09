
.section .data
.align 4
foo:
.long 42

.global .str
.section .rodata
.align 1
.str:
.byte 0x61, 0x72, 0x63, 0x68, 0x5f, 0x70, 0x72, 0x63, 0x74, 0x6c, 0x28, 0x41, 0x52, 0x43, 0x48, 0x5f, 0x53, 0x45, 0x54, 0x5f, 0x47, 0x53, 0x2c, 0x20, 0x2e, 0x2e, 0x2e, 0x29, 0x00 // "arch\5fprctl\28ARCH\5fSET\5fGS\2c\20\2e\2e\2e\29\00"

.global main
.section .text
main:
    push %rbp
    mov %rsp, %rbp
    sub $48, %rsp
  .L1:
    mov %rbx, -32(%rbp, 1)
    mov %edi, %eax
    mov %rsi, %rbx
  .L2:
    movl $0, -36(%rbp, 1)
    mov %eax, -40(%rbp, 1)
    mov %rbx, -8(%rbp, 1)
    mov -40(%rbp, 1), %eax
    mov -8(%rbp, 1), %rax
    mov $158, %rdi
    mov $4097, %esi
    lea foo(%rip), %rax
    mov %rax, %rdx
    call syscall
    mov %rax, %rbx
    cmp $-1, %rbx
    jne .L5
  .L3:
    nop
  .L4:
    lea .str(%rip), %rax
    mov %rax, %rdi
    call perror
    movl $-1, -36(%rbp, 1)
    jmp .L6
  .L5:
    movq $0, -16(%rbp, 1)
    mov +0(), %rax
    mov %rax, %rbx
    mov %rbx, -16(%rbp, 1)
    mov -16(%rbp, 1), %rax
    mov %rax, -24(%rbp, 1)
    mov -24(%rbp, 1), %eax
    mov %eax, -36(%rbp, 1)
  .L6:
    mov -36(%rbp, 1), %eax
    mov %eax, %eax
    mov -32(%rbp, 1), %rbx
    mov %rbp, %rsp
    pop %rbp
    ret

