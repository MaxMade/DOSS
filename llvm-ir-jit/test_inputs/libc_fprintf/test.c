#include <stdio.h>
#include <stdlib.h>

int main (int argc, char *argv[])
{
	if (argc < 2) {
		fprintf(stderr, "Usage: %s STRINGS\n", argv[0]);
		return EXIT_FAILURE;
	}

	for (int i = 1; i < argc; i++) {
		printf("%s\n", argv[i]);
	}
	return EXIT_SUCCESS;
}
