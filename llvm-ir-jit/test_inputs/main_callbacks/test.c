struct ops {
	int (*add)(int, int);
	int (*sub)(int, int);
	int (*mul)(int, int);
	int (*div)(int, int);
};

static int add(int x, int y) {
	return x + y;
}

static int sub(int x, int y) {
	return x - y;
}

static int mul(int x, int y) {
	return x * y;
}

static int div(int x, int y) {
	return x / y;
}

const struct ops OPS = {
	.add = add,
	.sub = sub,
	.mul = mul,
	.div = div,
};

int main (int argc, char *argv[])
{
	int ret = 0;
	ret += OPS.add(argc, argc);
	ret += OPS.sub(argc, argc);
	ret += OPS.mul(argc, argc);
	ret += OPS.div(argc, argc);
	return ret;
}
