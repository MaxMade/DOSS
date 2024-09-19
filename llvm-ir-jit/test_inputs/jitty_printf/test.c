#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void kputchar(void (*out)(void *state, char c), void *state, char c) {
	out(state, c);
}

static char *do_print(char *buf, unsigned long long val, unsigned int base, int uppercasedigits) {
	static const char DIGIT[] = "0123456789abcdef";
	static const char DIGIT_UPPER[] = "0123456789ABCDEF";

	if (val != 0) {
		buf = do_print(buf, val / base, base, uppercasedigits);
		if (uppercasedigits) {
			*buf++ = DIGIT_UPPER[val % base];
		} else {
			*buf++ = DIGIT[val % base];
		}
	}
	*buf = '\0';

	return buf;
	return NULL;
}

static void kprint(void (*out)(void *state, char c), void *state, char flag, size_t width, size_t precision, int sign, long long val, int base, int uppercasedigits) {
	char extra;
	char buf[sizeof(val) * 8 + 1];
	size_t i;

	(void) width;

	/* Get leading sign. */
	if (sign) {
		if (val < 0) {
			extra = '-';
			val = -val;
			if (0 < width) {
				width--;
			}
		} else if (flag == '+') {
			extra = '+';
			if (0 < width) {
				width--;
			}
		} else if (flag == ' ') {
			extra = ' ';
			if (0 < width) {
				width--;
			}
		} else {
			extra = '\0';
		}
	} else {
		extra = '\0';
	}

	/* Print digits to buffer. */
	if (val == 0) {
		strcpy(buf, "0");
	} else {
		do_print(buf, (unsigned long long) val, (unsigned int) base, uppercasedigits);
	}

	/* Adapt minimum width/precision. */
	if (precision < strlen(buf)) {
		precision = strlen(buf);
	}
	if (width < precision) {
		width = precision;
	}

	if (flag != '-') {
		if (flag == '0') {
			/* Output leading '0'. */
			for (i = 0; i < width - precision; i++) {
				kputchar(out, state, '0');
			}
			if (extra) {
				/* Output sign. */
				kputchar(out, state, extra);
			}
		} else {
			if (extra) {
				/* Output sign. */
				kputchar(out, state, extra);
			}
			/* Output leading ' '. */
			for (i = 0; i < width - precision; i++) {
				kputchar(out, state, ' ');
			}
		}
	}
	/* Fill up with '0'/' '. */
	for (i = 0; i < precision - strlen(buf); i++) {
		if (flag == '0') {
			kputchar(out, state, '0');
		} else {
			kputchar(out, state, ' ');
		}
	}
	/* Output digits. */
	for (i = 0; i < strlen(buf); i++) {
		kputchar(out, state, buf[i]);
	}
	if (flag == '-') {
		/* Output trailing ' '. */
		for (i = 0; i < width - strlen(buf); i++) {
			kputchar(out, state, ' ');
		}
	}
}

static void kprints(void (*out)(void *state, char c), void *state, char flag, int width, const char *p) {
	int pad = width - strlen(p);
	if (pad < 0) {
		pad = 0;
	}

	if (flag == '+' || flag == '\0') {
		for (int i = 0; i < pad; i++) {
			kputchar(out, state, ' ');
		}
	}

	for ( ; *p != '\0'; p++) {
		kputchar(out, state, *p);
	}

	if (flag == '-') {
		for (int i = 0; i < pad; i++) {
			kputchar(out, state, ' ');
		}
	}
}

static int do_vprintf(void (*func)(void *state, char c), void *state, const char *fmt, va_list args) {
	char flag;
	int width;
	int precision;
	char modifier;
	long long val;
	const char *p;

	for ( ; *fmt != '\0'; fmt++) {
		if (*fmt != '%') {
			kputchar(func, state, *fmt);

		} else {
			/* Skip '%'. */
			fmt++;

			/* Get flag (if any). */
			switch (*fmt) {
			case '-':
			case '+':
			case ' ':
			case '0':
				flag = *fmt;
				fmt++;
				break;
			default:
				flag = '\0';
				break;
			}

			/* Get width (if any). */
			if ('0' <= *fmt && *fmt <= '9') {
				width = 0;
				while ('0' <= *fmt && *fmt <= '9') {
					width *= 10;
					width += *fmt - '0';
					fmt++;
				}

			} else {
				width = 0;
			}

			/* Get precision (if any). */
			if (*fmt == '.') {
				fmt++;
				precision = 0;
				while ('0' <= *fmt && *fmt <= '9') {
					precision *= 10;
					precision += *fmt - '0';
					fmt++;
				}

			} else {
				precision = 1;
			}

			/* Get modifier (if any). */
			switch (*fmt) {
			case 'h':
				modifier = 'h';
				fmt++;
				break;
			case 'l':
			case 'z':
				modifier = 'l';
				fmt++;
				if (*fmt == 'l') {
					modifier = 'L';
					fmt++;
				}
				break;
			default:
				modifier = '\0';
				break;
			}

			switch (*fmt) {
			case '%':
				kputchar(func, state, '%');
				break;
			case 'c':
				kputchar(func, state, (char) va_arg(args, int));
				break;
			case 'u':
				if (modifier == 'L') {
					val = va_arg(args, unsigned long long);
				} else if (modifier == 'l') {
					val = va_arg(args, unsigned long);
				} else if (modifier == 'h') {
					val = (unsigned short) va_arg(args, unsigned int);
				} else {
					val = va_arg(args, unsigned int);
				}
				kprint(func, state, flag, width, precision, 0, val, 10, 0);
				break;
			case 'o':
				if (modifier == 'L') {
					val = va_arg(args, unsigned long long);
				} else if (modifier == 'l') {
					val = va_arg(args, unsigned long);
				} else if (modifier == 'h') {
					val = (unsigned short) va_arg(args, unsigned int);
				} else {
					val = va_arg(args, unsigned int);
				}
				kprint(func, state, flag, width, precision, 0, val, 8, 0);
				break;
			case 'x':
			case 'X':
				if (modifier == 'L') {
					val = va_arg(args, unsigned long long);
				} else if (modifier == 'l') {
					val = va_arg(args, unsigned long);
				} else if (modifier == 'h') {
					val = (unsigned short) va_arg(args, unsigned int);
				} else {
					val = va_arg(args, unsigned int);
				}
				kprint(func, state, flag, width, precision, 0, val, 16, *fmt == 'X');
				break;
			case 'd':
			case 'i':
				if (modifier == 'L') {
					val = va_arg(args, unsigned long long);
				} else if (modifier == 'l') {
					val = va_arg(args, long);
				} else if (modifier == 'h') {
					val = (short int) va_arg(args, int);
				} else {
					val = va_arg(args, int);
				}
				kprint(func, state, flag, width, precision, 1, val, 10, 0);
				break;
			case 'p':
				p = va_arg(args, const char *);
				kprint(func, state, '0', width, sizeof(long) * 2, 0, (unsigned long) p, 16, 0);
				break;
			case 's':
				p = va_arg(args, const char *);
				kprints(func, state, flag, width, p);
				break;
			default:
				kputchar(func, state, '%');
				kputchar(func, state, *fmt);
				break;
			}
			(void) precision;
		}
	}

	return 0;
}

static void write(void *state, char c) {
	(void) state;
	putchar(c);
}

void kprintf(const char *fmt, ...) {
	va_list args;

	va_start(args, fmt);

	do_vprintf(write, NULL, fmt, args);

	va_end(args);
}

int main(int argc, char *argv[]) {
	(void) argc;
	(void) argv;
	kprintf("%s: %02d %02d %02d %02d %02d %02d %02d %02d %02d %02d!\n", "Hello World", 1, 2, 3, 4, 5, 6, 7, 8, 9, 10);
	return EXIT_SUCCESS;
}
