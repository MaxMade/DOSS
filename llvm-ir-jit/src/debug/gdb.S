.global __jit_debug_register_code
.global __jit_debug_descriptor

.text
__jit_debug_register_code:
	ret

.data
__jit_debug_descriptor:
	.4byte 1
	.4byte 0
	.8byte 0
	.8byte 0
