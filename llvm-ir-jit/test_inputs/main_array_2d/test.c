#include <stdio.h>

int main (int argc, char *argv[])
{
	char values[3][8] = {
		{0, 1, 2, 3, 4, 5, 6, 7},
		{8, 9, 10, 11, 12, 13, 14, 15},
		{16, 17, 18, 19, 20, 21, 22, 23},
	};

	int sum = 0;
	for (int i = 0; i < 3; i++) {
		for (int j = 0; j < 8; j++) {
			printf("values[%d][%d] = %d\n", i, j, values[i][j]);
			sum += values[i][j];
		}
	}

	printf("%d\n", sum);

	return 0;
}
