#include <pthread.h>

typedef long __attribute__((aligned(64))) lock_t;

static lock_t global_lock = 0;
static volatile int counter = 0;

static void lock_init(lock_t *lock) {
	lock = 0;
}


static void lock(lock_t *lock) {
	while(__atomic_test_and_set(lock, __ATOMIC_ACQUIRE));
}

static void unlock(lock_t *lock) {
	__atomic_clear(lock, __ATOMIC_RELEASE);
}

static void *increment(void *arg) {
	(void) arg;

	for (int i = 0; i < 12345678; i++) {
		lock(&global_lock);
		counter += 1;
		unlock(&global_lock);
	}

	return NULL;
}

int main (int argc, char *argv[])
{
	pthread_t tid_0 = 0;
	pthread_t tid_1 = 0;
	if (pthread_create(&tid_0, NULL, increment, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_1, NULL, increment, NULL) != 0) {
		return -1;
	}

	pthread_join(tid_0, NULL);
	pthread_join(tid_1, NULL);

	return counter;
}
