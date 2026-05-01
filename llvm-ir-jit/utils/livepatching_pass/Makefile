.PHONY: all clean

CC=clang++
CFLAGS=-shared -fPIC $(shell llvm-config --cxxflags) -fno-rtti

all: livepatching.so

livepatching.so: livepatching.cpp
	$(CC) $(CFLAGS) $< -o $@   

clean:
	rm -f *.so
