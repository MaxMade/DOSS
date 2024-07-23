#include <stddef.h>

int main (int argc, char *argv[])
{
	unsigned char arr[] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};

	const size_t LENGTH = sizeof(typeof(arr)) / sizeof(typeof(*arr));
	__builtin_memset(arr, 0x1, LENGTH);

	int sum = 0;
	for (int i = 0; i < LENGTH; i++) {
		sum += arr[i];
	}
	return sum;
}
