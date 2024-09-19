#include <stdio.h>

int main (int argc, char *argv[])
{
	argv[0] = "test"; // For uniform output
	for (int i = argc - 1; 0 <= i; i--) {
		char *arg = argv[i];
		printf("%s\n", arg);
	}
	return argc;
}
