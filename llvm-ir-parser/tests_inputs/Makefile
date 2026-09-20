.PHONY: all clean

# Compiler options
CC=clang
CFLAGS=-mno-mmx -mno-sse -mno-sse2 -fno-inline -fdebug-prefix-map=$(shell pwd)=. -fdebug-prefix-map=$(shell clang -print-resource-dir)=.

C_SRCS = \
	external_var \
	function_alignment \
	main_add_signed \
	main_add_signed_overflow \
	main_add_signed_underflow \
	main_add_unsigned \
	main_add_unsigned_overflow \
	main_and \
	main_array_sum \
	main_ashr_signed \
	main_atomic_add \
	main_atomic_load \
	main_atomic_store \
	main_bubble_sort \
	main_bool \
	main_cmp_signed_eq_neg_one_neg_one \
	main_cmp_signed_eq_one_one \
	main_cmp_signed_eq_zero_zero \
	main_cmp_signed_gt_one_zero \
	main_cmp_signed_lt_neg_one_one \
	main_cmp_signed_lt_neg_one_zero \
	main_cmp_signed_lt_zero_one \
	main_cmp_signed_ne_neg_one_one \
	main_cmp_signed_ne_neg_one_zero \
	main_cmp_signed_ne_one_neg_one \
	main_cmp_signed_ne_one_zero \
	main_cmp_signed_ne_zero_neg_one \
	main_cmp_signed_ne_zero_one \
	main_cmp_unsigned_eq_neg_one_neg_one \
	main_cmp_unsigned_eq_one_one \
	main_cmp_unsigned_eq_zero_zero \
	main_cmp_unsigned_gt_neg_one_one \
	main_cmp_unsigned_gt_neg_one_zero \
	main_cmp_unsigned_gt_one_zero \
	main_cmp_unsigned_lt_one_neg_one \
	main_cmp_unsigned_lt_zero_neg_one \
	main_cmp_unsigned_lt_zero_one \
	main_cmp_unsigned_ne_neg_one_one \
	main_cmp_unsigned_ne_neg_one_zero \
	main_cmp_unsigned_ne_one_neg_one \
	main_cmp_unsigned_ne_one_zero \
	main_cmp_unsigned_ne_zero_neg_one \
	main_cmp_unsigned_ne_zero_one \
	main_enum \
	main_fake_init \
	main_fibonacci \
	main_fn_ptr \
	main_for_loop \
	main_goto_label \
	main_global_zero_array \
	main_lshr_unsigned \
	main_module_asm \
	main_mul_signed \
	main_mul_signed_overflow \
	main_mul_signed_underflow \
	main_mul_unsigned \
	main_mul_unsigned_overflow \
	main_nested_for_loop \
	main_or \
	main_recursive_add \
	main_ret_ce_cast \
	main_return_0 \
	main_return_argc \
	main_return_array_3 \
	main_return_fn \
	main_return_global_var \
	main_return_if_argc \
	main_sdiv \
	main_shl_signed \
	main_shl_unsigned \
	main_special_section \
	main_spinlock \
	main_srem \
	main_store_ce_cast \
	main_struct_sum \
	main_sub_signed \
	main_sub_signed_overflow \
	main_sub_signed_underflow \
	main_sub_unsigned \
	main_sub_unsigned_underflow \
	main_switch \
	main_udiv \
	main_urem \
	main_variadic_add_mul \
	main_variadic_fn \
	main_x86_cpuid \
	main_x86_inline_assembler \
	main_xor \
	printf_hello_world \
	printf_integer \
	sections \
	sprintf_hello_world \
	strcmp_eq \
	strcmp_ne \
	strlen \
	write_shared_library

LL_SRCS=\
	main_phi


OUTPUT_FILES = \
	${C_SRCS:%=%/test.ll} ${C_SRCS:%=%/test_dbg.ll} \
	${C_SRCS:%=%/test.bc} ${C_SRCS:%=%/test_dbg.bc} \
	\
	${LL_SRCS:%=%/test.bc}

all: $(OUTPUT_FILES)

%.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -S $^ -o $@

%_dbg.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -g -S $^ -o $@

%.bc: %.ll
	$(CC) $(CFLAGS) -emit-llvm -c $^ -o $@

%_dbg.bc: %-debug.ll
	$(CC) $(CFLAGS) -emit-llvm -g -c $^ -o $@

clean:
	rm -f $(OUTPUT_FILES)
