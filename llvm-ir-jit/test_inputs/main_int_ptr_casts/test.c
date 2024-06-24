#include <stdint.h>
int main (int argc, char *argv[])
{
	uintptr_t integer = (uintptr_t) &argc;
	int *pointer = (int *) integer;
	return *pointer;
}
