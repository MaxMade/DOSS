int main(int argc, char *argv[]) {
	unsigned long dummy = 0;
	unsigned long info = 0;

	/* Check 64 bit support (See Table 3-8. Information Returned by CPUID Instruction) */
	asm volatile (
		"cpuid\n"
		: "=a" (dummy), "=b" (dummy), "=c" (dummy), "=d" (info)
		: "0" (0x80000001)
	);

	return (info & (1 << 29)) != 0;
}
