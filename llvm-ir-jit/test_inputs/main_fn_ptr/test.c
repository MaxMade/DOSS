int foo = 40;

void add_one_foo() {
	foo += 1;
}

void twice(void (*fn)()) {
	fn();
	fn();
}

int main (int argc, char *argv[])
{
	twice(add_one_foo);
	return foo;
}
