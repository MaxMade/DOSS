#include <stdint.h>

int foo(int num, ...)
{
	int local __attribute__((aligned(16)));
	return ((uintptr_t) &local) & 0xf;
}

int main (int argc, char *argv[])
{
	return foo(9, 1, 2, 3, 4, 5, 6, 7, 8, 9);
}
