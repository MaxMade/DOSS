#include <stdint.h>

uint64_t ffs(uint64_t x) {
	return __builtin_ffsll(x);
}

int main (int argc, char *argv[])
{
	if (ffs(0) != 0) {
		return -1;
	}
	if (ffs(1) != 1) {
		return -1;
	}

	if (ffs(2) != 2) {
		return -1;
	}

	return 0;
}
