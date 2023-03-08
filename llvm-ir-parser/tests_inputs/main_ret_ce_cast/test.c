#include <stddef.h>
#include <stdint.h>

void *return_ptr() {
	return (void *) (uintptr_t) 0x1;
}

int main (int argc, char *argv[])
{
	void *test = return_ptr();
	if (test != NULL) {
		return 1;
	}

	return 0;
}
