#include <stdint.h>

int main (int argc, char *argv[])
{
	int64_t x = 0xffffffffffffffc0;
	x += argc;
	return (int8_t) x;
}
