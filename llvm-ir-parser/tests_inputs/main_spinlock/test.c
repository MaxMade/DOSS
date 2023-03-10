typedef volatile int lock_t;

void lock(lock_t *lock) {
	while (! __sync_bool_compare_and_swap(lock, 0, 1));
}

void unlock(lock_t *lock) {
	*lock = 0;
}

int main (int argc, char *argv[])
{
	int test = 0;
	lock_t l = 0;

	lock(&l);
	test++;
	unlock(&l);

	return test;
}
