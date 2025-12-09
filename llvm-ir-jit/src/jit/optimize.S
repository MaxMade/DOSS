.text

.global __jit_optimize
__jit_optimize:
	mov (%rsp), %rdi
	jmp __jit_optimize_helper

.global __jit_deoptimize
__jit_deoptimize:
    push %rbp
    mov %rsp, %rbp
    sub $48, %rsp

	// Save context
    mov %rdi, -8(%rbp)
    mov %rsi, -16(%rbp)
    mov %rdx, -24(%rbp)
    mov %rcx, -32(%rbp)
    mov %r8, -40(%rbp)
    mov %r9, -48(%rbp)

	// Load instruction pointer
	mov 0x30(%rsp), %rdi
	call __jit_deoptimize_helper

	// Restore context
    mov %r9, -48(%rbp)
    mov %r8, -40(%rbp)
    mov %rcx, -32(%rbp)
    mov %rdx, -24(%rbp)
    mov %rsi, -16(%rbp)
    mov %rdi, -8(%rbp)

	mov %rbp, %rsp
	pop %rbp

	// Remove return address
	add $8, %rsp

	/// Jump to new version
	jmp *%rax
