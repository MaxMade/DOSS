int main (int argc, char *argv[])
{
	int ret = 0;
	int a[] = {1, 2, 3, 4};
	for (long i = 0; i < sizeof(a) / sizeof(a[0]); i++) {
		ret += a[i];
	}

	return ret;
}
