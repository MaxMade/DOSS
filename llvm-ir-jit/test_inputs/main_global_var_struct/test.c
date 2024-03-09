struct test {
	short a;
	int b;
	long c;
};

struct test foo = {
	.a = 1,
	.b = 2,
	.c = 3,
};

int main (int argc, char *argv[])
{
	return foo.a + foo.b + foo.c;
}
