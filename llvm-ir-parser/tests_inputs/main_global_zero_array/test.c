static int array[128] = { 0 };

int main (int argc, char *argv[])
{
	int ret = 0;
	for (long i = 0; i < sizeof(array) / sizeof(array[0]); i++) {
		ret += array[i];
		ret++;
	}

	return ret;
}
