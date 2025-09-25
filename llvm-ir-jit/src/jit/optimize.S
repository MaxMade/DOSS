.text

.global __jit_optimize
__jit_optimize:
	mov (%rsp), %rdi
	jmp __jit_optimize_helper

.global __jit_deoptimize
__jit_deoptimize:
	mov (%rsp), %rdi
	jmp __jit_deoptimize_helper
