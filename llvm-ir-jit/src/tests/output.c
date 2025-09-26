#include <stdarg.h>
#include <stdio.h>

#define BUFFER_SIZE 512

extern ssize_t __test_write(int fd, const void *buf, size_t nbyte);

int __test_printf(const char *format, ...) {
	char buffer[BUFFER_SIZE];

    va_list ap;
	va_start(ap, format);
	int ret = vsnprintf(buffer, sizeof(buffer), format, ap);
	va_end(ap);

	if (ret < 0) {
		return -1;
	}

	__test_write(fileno(stdout), buffer, ret);

	return ret < BUFFER_SIZE ? ret : BUFFER_SIZE;
}

int __test_fprintf(void *file, const char *format, ...) {
	(void) file;

	char buffer[BUFFER_SIZE];

    va_list ap;
	va_start(ap, format);
	int ret = vsnprintf(buffer, sizeof(buffer), format, ap);
	va_end(ap);

	if (ret < 0) {
		return -1;
	}

	__test_write(fileno(file), buffer, ret);

	return ret < BUFFER_SIZE ? ret : BUFFER_SIZE;
}
