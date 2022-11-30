struct test {
	int a;
	int b;
	int c;
	int d;
};

int main (int argc, char *argv[])
{
	struct test test = {1, 2, 3, 4};
	int sum = test.a + test.b + test.c + test.d;
	return sum;
}
