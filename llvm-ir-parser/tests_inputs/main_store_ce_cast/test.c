#include <stddef.h>
#include <stdint.h>

int main (int argc, char *argv[])
{
	void *test = (void *) (uintptr_t) 0x1;
	if (test != NULL) {
		return 1;
	}

	return 0;
}
