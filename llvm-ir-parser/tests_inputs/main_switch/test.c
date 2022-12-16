int main (int argc, char *argv[])
{
	int ret = 0;

	switch(argc) {
		case 1:
			ret = 42;
			break;
		case 43:
			ret = 69;
			break;
		default:
			ret = 64;
	};

	return ret;
}
