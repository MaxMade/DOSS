int foo[] = {1, 2, 3, 42};

int main (int argc, char *argv[])
{
	if (argc >= sizeof(foo) / sizeof(*foo)) {
		return -1;
	}

	return foo[argc];
}
