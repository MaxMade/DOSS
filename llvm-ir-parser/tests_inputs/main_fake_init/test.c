int main (int argc, char *argv[])
{
	int fake_argc = 2;
	char *fake_argv[2];
	fake_argv[0] = (char *) (long) 0xcafebabe;
	fake_argv[1] = (char *) (long) 0xdeadbeef;
	return fake_argc;
}
