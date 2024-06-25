#include <stdio.h>

struct coordinates {
	int x;
	int y;
	int z;
};

struct coordinates cube[8];

int main (int argc, char *argv[])
{
	int index = 0;
	for (int x = 0; x < 2; x++) {
		for (int y = 0; y < 2; y++) {
			for (int z = 0; z < 2; z++) {
				cube[index].x = x;
				cube[index].y = y;
				cube[index].z = z;
				index++;
			}
		}
	}

	for (int i = 0; i < sizeof(cube)/sizeof(*cube); i++) {
		printf("(%d,%d,%d)\n", cube[i].x, cube[i].y, cube[i].z);
	}

	return 0;
}
