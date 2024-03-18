#include <stddef.h>

void swap(int arr[], int idx_a, int idx_b) {
	int temp = arr[idx_a];
	arr[idx_a] = arr[idx_b];
	arr[idx_b] = temp;
}

void bubbleSort(int arr[], int n) {
	for (int i = 0; i < n - 1; i++) {
		for (int j = 0; j < n - i - 1; j++) {
			if (arr[j] > arr[j + 1]) {
				swap(arr, j, j + 1);
			}
		}
	}
}

int main (int argc, char *argv[]) {
	int arr[] = {4, 3, 2, 1};
	bubbleSort(arr, sizeof(arr) / sizeof(arr[0]));
	return arr[argc];
}
