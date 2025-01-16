#include <stdint.h>

uint32_t clz(uint32_t x) {
	return __builtin_clz(x);
}

int main (int argc, char *argv[])
{
	if (clz(0) != 0) {
		return 0;
	}
	if (clz(-1) != 1) {
		return 1;
	}

	if (clz(0x7fffffff) != 2) {
		return 2;
	}

	return 0;
}
