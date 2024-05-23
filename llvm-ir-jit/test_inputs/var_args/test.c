#include <stdarg.h>

int add(int num, ...) {
	int ret = 0;

	va_list argptr;
	va_start(argptr, num);
	for (int i = 0; i < num; i++) {
		ret += va_arg(argptr, int);
	}
	va_end(argptr);

	return ret;
}

int main(int argc, char *argv[]) {
	return add(8, 1, 2, 3, 4, 5, 6, 7, 8);
}
