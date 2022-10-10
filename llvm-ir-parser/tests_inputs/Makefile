.PHONY: all clean

all: $(TARGET).ll $(TARGET)-debug.ll $(TARGET).bc $(TARGET)-debug.bc


%.ll: %.c
	clang -emit-llvm -S $^ -o $@

%-debug.ll: %.c
	clang -emit-llvm -g -S $^ -o $@

%.bc: %.ll
	clang -emit-llvm -c $^ -o $@

%-debug.bc: %-debug.ll
	clang -emit-llvm -g -c $^ -o $@

clean:
	rm -f $(TARGET).ll $(TARGET)-debug.ll $(TARGET).bc $(TARGET)-debug.bc
