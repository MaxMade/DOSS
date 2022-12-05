int sum(int num_args, ...) {
	__builtin_va_list vl;
	__builtin_va_start(vl, num_args);

	int sum = 0;
	for (int i = 0; i < num_args; i++) {
		int x = __builtin_va_arg(vl, int);
		sum += x;
	}

	__builtin_va_end(vl);
	return sum;
}

int main (int argc, char *argv[])
{
	return sum(8, 1, 2, 3, 4, 5, 6, 7, 8);
}
