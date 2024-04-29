int main (int argc, char *argv[])
{
	int test = 0;
	__atomic_store_n(&test, 42, __ATOMIC_RELAXED);
	__atomic_store_n(&test, 42, __ATOMIC_RELEASE);
	__atomic_store_n(&test, 42, __ATOMIC_SEQ_CST);
	return test;
}
