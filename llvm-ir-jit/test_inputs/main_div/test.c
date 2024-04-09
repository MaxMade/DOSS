int signed_div(int divisor, int dividend) {
	return divisor / dividend;
}

int signed_rem(int divisor, int dividend) {
	return divisor % dividend;
}

unsigned unsigned_div(unsigned divisor, unsigned dividend) {
	return divisor / dividend;
}

unsigned unsigned_rem(unsigned divisor, unsigned dividend) {
	return divisor % dividend;
}

int main (int argc, char *argv[])
{
	int dividend = 3;

	unsigned unsigned_div_result = unsigned_div((unsigned) argc, dividend);
	unsigned unsigned_rem_result = unsigned_rem((unsigned) argc, dividend);
	int signed_div_result = signed_div(argc, dividend);
	int signed_rem_result = signed_div(argc, dividend);

	return (unsigned_div_result * dividend + unsigned_rem_result) + (signed_div_result * dividend + signed_rem_result);
}
