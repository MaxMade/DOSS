#include <stdbool.h>

int main (int argc, char *argv[])
{
	bool even = argc % 2 == 0;
	if (even == true) {
		return 1;
	} else {
		return 0;
	}
}
