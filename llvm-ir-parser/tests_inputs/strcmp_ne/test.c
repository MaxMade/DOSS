#include <stddef.h>

static int strcmp(const char *s1, const char *s2) {
	while (*s1 != '\0') {
		if (*s1 < *s2) {
			return -1;
		}

		if (*s1 > *s2) {
			return 1;
		}

		s1++;
		s2++;
	}

	return 0;
}

int main (int argc, char *argv[]) {
	return strcmp("Hello World!", "Hello 42");
}
