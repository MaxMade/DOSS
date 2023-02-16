int main(int argc, char *argv[]) {
	int a = 0;
	int b = 42;
	asm volatile(
		"mov %[destination], %[source]"
		: [destination] "=r"(a)
		: [source] "r"(b)
	);

	return a;
}
