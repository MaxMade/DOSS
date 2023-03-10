int main (int argc, char *argv[])
{
	volatile int test = 0;
	__sync_fetch_and_add(&test, 1);
	return test;
}
