#include <stdio.h>
#include <stdlib.h>

#define assert(ass) \
	do { \
		if (! (ass)) { \
			assert_failed(#ass, __FILE__, __LINE__, __func__); \
		} \
	} while (0)

void __attribute__((__noreturn__)) assert_failed(const char *ass, const char *file, int line, const char *func) {
	fprintf(stderr, "%s:%d: %s: Assertion %s failed.\n", file, line, func, ass);
	while (1);
}

int main (int argc, char *argv[])
{
	switch (argc) {
	case 2:
		return atoi(argv[1]);
	default:
		assert(0);
	}
	return 0;
}
