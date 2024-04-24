int main (int argc, char *argv[])
{
	int test = 42;
	int result = 0;
	result += __atomic_load_n(&test, __ATOMIC_RELAXED);
	result += __atomic_load_n(&test, __ATOMIC_ACQUIRE);
	result += __atomic_load_n(&test, __ATOMIC_SEQ_CST);
	return result;
}
