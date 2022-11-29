int add(int a, int b) {
	if (b == 0) {
		return a;
	}

	return add(a + 1, b - 1);
}

int main (int argc, char *argv[])
{
	return add(42, 24);
}
