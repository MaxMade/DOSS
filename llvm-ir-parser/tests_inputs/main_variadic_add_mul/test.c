/*
 * Copyright (C) 2020-2022 JITTY Team <jitty@lists.informatik.uni-erlangen.de>.
 * This program is free software. You can redistribute it and/or modify it
 * under the terms of the GNU General Public License, either version 2 of
 * the License, or (at your option) any later version. See COPYING.
 */

#include <stdarg.h>

unsigned long long vmul(unsigned long long n, va_list ap) {
	unsigned long long res = 1;
	for (unsigned long long i = 0; i < n; i++)
		res *= va_arg(ap, unsigned long long);

	return res;
}

unsigned long long mul(unsigned long long n, ...) {
	va_list ap;
	va_start(ap, n);
	unsigned long long res = vmul(n, ap);
	va_end(ap);
	return res;
}

unsigned long long sum(unsigned long long n, ...) {
	va_list ap;
	va_start(ap, n);

	unsigned long long s = 0;
	for (unsigned long long i = 0; i < n; i++)
		s += va_arg(ap, unsigned long long);

	va_end(ap);
	return s;
}

int main(int argc, char **argv) {
	if (mul(5, 1llu, 2llu, 3llu, 4llu, 5llu) != 120)
		return 1;

	return sum(5, 1llu, 2llu, 3llu, 4llu, 5llu);
}

