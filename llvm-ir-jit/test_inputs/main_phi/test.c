#include <stdlib.h>
#include <stdbool.h>

int main(int argc, char *argv[])
{
	if (argc < 3) {
		return -1;
	}

	bool r = argv[1][0] == 'a';
	bool l = argv[2][0] == 'b';

	return r || l;
}
