#include <stdio.h>
#include <stdbool.h>
#include <pthread.h>

int var = 1;

int increment(int x) {
	return x + 1;
}

void atomic_fn(int *x, int (*fn)(int)) {
	bool success = false;
	do {
		int old = __atomic_load_n(x, __ATOMIC_RELAXED);
		int new = fn(old);
		success = __atomic_compare_exchange_n(x, &old, new, true,  __ATOMIC_RELAXED,  __ATOMIC_RELAXED);
	} while(!success);
}

void *callback(void *args) {
	for (int i = 0; i < 1000; i++) {
		atomic_fn(&var, increment);
	}

	return NULL;
}

int main (int argc, char *argv[])
{
	pthread_t tid_0 = 0;
	pthread_t tid_1 = 0;
	pthread_t tid_2 = 0;
	pthread_t tid_3 = 0;
	if (pthread_create(&tid_0, NULL, callback, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_1, NULL, callback, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_2, NULL, callback, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_3, NULL, callback, NULL) != 0) {
		return -1;
	}

	pthread_join(tid_0, NULL);
	pthread_join(tid_1, NULL);
	pthread_join(tid_2, NULL);
	pthread_join(tid_3, NULL);

	printf("%d\n", var);

	return 0;
}
