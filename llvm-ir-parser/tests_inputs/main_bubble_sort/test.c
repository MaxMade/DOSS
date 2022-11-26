int main (int argc, char *argv[])
{
	int a[] = {4, 3, 2, 1};
	long length = sizeof(a) / sizeof(a[0]);
	for (long i = 0; i < length; i++) {
		for (long j = i; j < length; j++) {
			if (a[i] > a[j]) {
				int tmp = a[i];
				a[i] = a[j];
				a[j] = tmp;
			}
		}
	}

	return a[2];
}
