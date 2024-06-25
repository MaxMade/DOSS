#include <stdint.h>
int main (int argc, char *argv[])
{
	if (argv[1] == (void *) (uintptr_t) 1) {
		return 1;
	}

	if (argv[1] == (void *) (uintptr_t) -1) {
		return -1;
	}

	return 0;
}
