#include <stdint.h>
#include <pthread.h>
#include <stdio.h>

#define INC_COUNT 1001
#define DEC_COUNT 1000

static int counter = 0;

static void *increment(void *arg) {
	for (int i = 0; i < INC_COUNT; i++) {
		__atomic_fetch_add(&counter, 1, __ATOMIC_SEQ_CST);
	}

	return NULL;
}

static void *decrement(void *arg) {
	for (int i = 0; i < DEC_COUNT; i++) {
		__atomic_fetch_sub(&counter, 1, __ATOMIC_SEQ_CST);
	}

	return NULL;
}

int main (int argc, char *argv[])
{
	pthread_t tid_0 = 0;
	pthread_t tid_1 = 0;
	pthread_t tid_2 = 0;
	pthread_t tid_3 = 0;

	if (pthread_create(&tid_0, NULL, increment, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_1, NULL, increment, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_2, NULL, increment, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_3, NULL, increment, NULL) != 0) {
		return -1;
	}

	pthread_join(tid_0, NULL);
	pthread_join(tid_1, NULL);
	pthread_join(tid_2, NULL);
	pthread_join(tid_3, NULL);

	if (pthread_create(&tid_0, NULL, decrement, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_1, NULL, decrement, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_2, NULL, decrement, NULL) != 0) {
		return -1;
	}
	if (pthread_create(&tid_3, NULL, decrement, NULL) != 0) {
		return -1;
	}

	pthread_join(tid_0, NULL);
	pthread_join(tid_1, NULL);
	pthread_join(tid_2, NULL);
	pthread_join(tid_3, NULL);

	return counter;
}
