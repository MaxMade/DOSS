#include <stdio.h>
#include <stddef.h>

#define LENGTH 8

void copy(int *dst, const int *src, size_t count) {
	int n = (count + 7) / 8;
	switch (count % 8) {
		case 0:
			do {
				*dst++ = *src++;
				case 7: *dst++ = *src++;
				case 6: *dst++ = *src++;
				case 5: *dst++ = *src++;
				case 4: *dst++ = *src++;
				case 3: *dst++ = *src++;
				case 2: *dst++ = *src++;
				case 1: *dst++ = *src++;
			} while (--n > 0);

	}
}

int main (int argc, char *argv[]) {
	int src[LENGTH] = {1, 2, 3, 4, 5, 6, 7, 8};
	int dst[LENGTH];

	copy(&dst[0], &src[0], LENGTH);

	for (size_t i = 0; i <  LENGTH; i++) {
		printf("%d == %d\n", src[i], dst[i]);
	}

	return 0;
}
