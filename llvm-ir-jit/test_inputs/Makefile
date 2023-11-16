.PHONY: all clean

all: $(TARGET).o $(TARGET).ll $(TARGET)-debug.ll $(TARGET).bc $(TARGET)-debug.bc

CC=clang
CFLAGS=

%.o: %.c
	$(CC) $(CFLAGS) -c $^ -o $@

%.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -S $^ -o $@

%-debug.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -g -S $^ -o $@

%.bc: %.ll
	$(CC) $(CFLAGS) -emit-llvm -c $^ -o $@

%-debug.bc: %-debug.ll
	$(CC) $(CFLAGS) -emit-llvm -g -c $^ -o $@

clean:
	rm -f $(TARGET).ll $(TARGET)-debug.ll $(TARGET).bc $(TARGET)-debug.bc
