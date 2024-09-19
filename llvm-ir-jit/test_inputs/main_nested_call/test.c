int inc(int x) {
	return x + 1;
}

int main(int argc, char *argv[]) {
	(void) argc;
	(void) argv;

	return inc(inc(3));
}
