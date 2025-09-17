#include <stdint.h>
#include <pthread.h>
#include <stdio.h>

static volatile unsigned counter = -1;

struct range {
	int from;
	int to;
};

static void *or(void *arg) {
	struct range *r = (struct range *) arg;
	for (int i = r->from; i <= r->to; i++) {
		__atomic_fetch_and(&counter, ~(1 << i), __ATOMIC_RELAXED);
	}

	return NULL;
}

int main (int argc, char *argv[])
{
	pthread_t tid_0 = 0;
	pthread_t tid_1 = 0;
	pthread_t tid_2 = 0;
	pthread_t tid_3 = 0;

	struct range r0 = { .from = 0, .to = 1};
	if (pthread_create(&tid_0, NULL, or, &r0) != 0) {
		return -1;
	}
	struct range r1 = { .from = 2, .to = 3};
	if (pthread_create(&tid_1, NULL, or, &r1) != 0) {
		return -1;
	}
	struct range r2 = { .from = 4, .to = 5};
	if (pthread_create(&tid_2, NULL, or, &r2) != 0) {
		return -1;
	}
	struct range r3 = { .from = 6, .to = 6};
	if (pthread_create(&tid_3, NULL, or, &r3) != 0) {
		return -1;
	}

	pthread_join(tid_0, NULL);
	pthread_join(tid_1, NULL);
	pthread_join(tid_2, NULL);
	pthread_join(tid_3, NULL);

	return counter;
}
