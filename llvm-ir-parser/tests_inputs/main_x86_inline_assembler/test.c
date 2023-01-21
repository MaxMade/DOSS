int main(int argc, char *argv[]) {
	int a = 0;
	int b = 1;
	int c = 2;
	asm volatile(
		"addc %[result], %[first], %[second]"
		: [result] "=r"(a)
		: [first] "r"(b), [second] "r"(c)
	);

	return a;
}
