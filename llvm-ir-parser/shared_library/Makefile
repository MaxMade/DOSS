.PHONY: clean

SRC_FILES=write.c
OBJ_FILES=$(SRC_FILES:.c=.o)

%.o: %.c
	clang -fno-common -fno-builtin -nodefaultlibs -nostdlib -static -fPIE -O0 -c $^ -o $@

jit.so: $(OBJ_FILES)
	clang $(WARNFLAGS) -fPIE -shared $^ -o $@

clean:
	rm -f *.o *.so
