#include <stddef.h>

static size_t strlen(const char *s) {
	size_t len;

	len = 0;
	while (*s != '\0') {
		s++;
		len++;
	}

	return len;
}
int main (int argc, char *argv[]) {
	return strlen("Hello World!");
}
