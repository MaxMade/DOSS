struct foo {
	long a;
	long b;
};

struct foo create_foo() {
	struct foo ret = {
		.a = 42,
		.b = 24,
	};
	return ret;
}

int main (int argc, char *argv[]) {
	struct foo ret = create_foo();
	return ret.a + ret.b;
}
