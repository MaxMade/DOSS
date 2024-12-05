#include <pthread.h>

typedef struct {
	size_t serving __attribute__((aligned(64)));
	size_t ticket __attribute__((aligned(64)));
}  lock_t;

static lock_t global_lock;
static volatile int counter = 0;

static void lock_init(lock_t *lock) {
	lock->serving = 0;
	lock->ticket = 0;
}


static void lock(lock_t *lock) {
	size_t myticket = __atomic_fetch_add(&lock->ticket, 1, __ATOMIC_RELAXED);
	while (myticket != __atomic_load_n(&lock->serving, __ATOMIC_ACQUIRE)) {
	}
}

static void unlock(lock_t *lock) {
	size_t nextserving = __atomic_load_n(&lock->serving, __ATOMIC_RELAXED) + 1;
	__atomic_store_n(&lock->serving, nextserving, __ATOMIC_RELEASE);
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
