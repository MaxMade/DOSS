.PHONY: all clean

all: $(TARGET).o $(TARGET).ll $(TARGET)-dbg.ll $(TARGET)-opt.ll $(TARGET).bc $(TARGET)-dbg.bc $(TARGET)-opt.bc 

CC=clang
CFLAGS=

%.o: %.c
	$(CC) $(CFLAGS) -c $^ -o $@

%.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -S $^ -o $@

%-dbg.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -g -S $^ -o $@

%-opt.ll: %.c
	$(CC) $(CFLAGS) -emit-llvm -O3 -S $^ -o $@

%.bc: %.ll
	$(CC) $(CFLAGS) -emit-llvm -c $^ -o $@

%-dbg.bc: %-dbg.ll
	$(CC) $(CFLAGS) -emit-llvm -g -c $^ -o $@

%-opt.bc: %-opt.ll
	$(CC) $(CFLAGS) -emit-llvm -O3 -c $^ -o $@

clean:
	rm -f $(TARGET).ll $(TARGET)-dbg.ll $(TARGET)-opt.ll $(TARGET).bc $(TARGET)-dbg.bc $(TARGET)-opt.bc
