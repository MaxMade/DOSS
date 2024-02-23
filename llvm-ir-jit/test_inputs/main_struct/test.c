struct test {
	short a;
	int b;
	int c;
};

int main (int argc, char *argv[])
{
	struct test test;
	test.a = 42;
	test.b = 21;
	test.c = 11;

	return test.a + test.b + test.c;
}
