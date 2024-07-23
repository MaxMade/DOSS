int main (int argc, char *argv[])
{
	int arr[] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
	int sum = 0;
	for (int i = 0; i < sizeof(typeof(arr)) / sizeof(typeof(*arr)); i++) {
		sum += arr[i];
	}
	return sum;
}
