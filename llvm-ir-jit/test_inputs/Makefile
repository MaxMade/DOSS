.PHONY: all clean

# Compiler options
CC=clang
CFLAGS=-mno-mmx -mno-sse -mno-sse2 -fno-inline -fdebug-prefix-map=$(shell pwd)=. -fdebug-prefix-map=$(shell clang -print-resource-dir)=.

C_SRCS = \
	main_128_byte_reg \
	main_add \
	main_array \
	main_array_odd \
	main_array_2d \
	main_assert \
	main_call \
	main_callbacks \
	main_div \
	main_fibonacci \
	main_fn_ptr \
	main_for_loop \
	main_global_var \
	main_global_var_array \
	main_global_var_struct \
	main_if_else \
	main_int_ptr_casts \
	main_mul \
	main_nested_call \
	main_large_intermediate \
	main_or \
	main_phi \
	main_ptr_constants \
	main_reachable_no_return \
	main_return_42 \
	main_return_argc \
	main_rev_for_loop \
	main_strcmp \
	main_strlen \
	main_strlen_extended \
	main_struct \
	main_sub \
	main_switch \
	main_trunc \
	main_xor \
	\
	atoi \
	\
	atomic_fn \
	atomic_fence \
	atomic_add_sub \
	atomic_and \
	atomic_or \
	\
	bubble_sort_generic \
	\
	duffs_device \
	\
	intrinsic_clz \
	intrinsic_ffs \
	intrinsic_memcpy \
	intrinsic_memset \
	intrinsic_returnaddress \
	\
	jitty_net_ipv6_generate_flow_label \
	jitty_proc_fs_lookup \
	jitty_spinlock \
	jitty_ticketlock \
	jitty_printf \
	jitty_struct_thread \
	\
	libc_fprintf \
	libc_printf \
	\
	list \
	\
	parameter_on_stack \
	\
	var_args \
	var_args_stack_alignment \
	\
	btree \
	kv_store



LL_SRCS = \
	main_spilling \
	\
	tacle_adpcm_dec \
	tacle_adpcm_enc \
	tacle_ammunition \
	tacle_anagram \
	tacle_audiobeam \
	tacle_cjpeg_transupp \
	tacle_cjpeg_wrbmp \
	tacle_dijkstra \
	tacle_epic \
	tacle_fmref \
	tacle_g723_enc \
	tacle_gsm_dec \
	tacle_gsm_enc \
	tacle_h264_dec \
	tacle_huff_dec \
	tacle_huff_enc \
	tacle_mpeg2 \
	tacle_ndes \
	tacle_petrinet \
	tacle_rijndael_dec \
	tacle_rijndael_enc \
	tacle_statemate \
	tacle_susan

OUTPUT_FILES = \
	${C_SRCS:%=%/test.o} \
	${C_SRCS:%=%/test.ll} ${C_SRCS:%=%/test-dbg.ll} ${C_SRCS:%=%/test-opt.ll} \
	${C_SRCS:%=%/test.bc} ${C_SRCS:%=%/test-dbg.bc} ${C_SRCS:%=%/test-opt.bc} \
	\
	${LL_SRCS:%=%/test.bc}


all: $(OUTPUT_FILES)

%.o: %.c
	$(CC) $(CFLAGS) -c $^ -o $@

%.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -S $^ -o $@

%-dbg.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -g -S $^ -o $@

%-opt.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -O2 -S $^ -o $@

%.bc: %.ll
	$(CC) $(CFLAGS) -emit-llvm -c $^ -o $@

%-dbg.bc: %-dbg.ll
	$(CC) $(CFLAGS) -emit-llvm -g -c $^ -o $@

%-opt.bc: %-opt.ll
	$(CC) $(CFLAGS) -emit-llvm -O2 -c $^ -o $@

clean:
	rm -f $(OUTPUT_FILES)
