static int return_42() {
	return 42;
}

static int execute(int(*fn)()) {
	return fn();
}

int main (int argc, char *argv[])
{
	int(*fn)() = return_42;
	return execute(fn);
}
