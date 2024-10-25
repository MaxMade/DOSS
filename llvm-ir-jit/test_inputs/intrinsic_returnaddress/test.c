#include <stdlib.h>

int main (int argc, char *argv[])
{
	void *rip = __builtin_return_address(0);
	if (rip == NULL) {
		return -1;
	}

	return 0;
}
