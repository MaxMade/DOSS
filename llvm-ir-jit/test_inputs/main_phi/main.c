#include <stdlib.h>
#include <stdbool.h>

int main(int argc, char *argv[])
{
	if (argc < 3) {
		return EXIT_FAILURE;
	}

	bool r = argv[1][0] == 0;
	bool l = argv[2][0] == 0;

	return r || l;
}
