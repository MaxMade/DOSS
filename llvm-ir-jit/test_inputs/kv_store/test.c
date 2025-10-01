#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>

#define ITERATIONS 1024

#ifndef BENCHMARK
#define BENCHMARK 0
#endif

#if BENCHMARK
#include "../../jit.h"

#include <time.h>
#include <pthread.h>

static volatile bool running = false;
static volatile bool optimize = false;
#endif

#define STORE_SIZE 1021

struct kv_store_ops {
	struct kv_store_node *(*alloc)(void *);
	size_t (*hash)(const struct kv_store_node *);
	bool (*eq)(const struct kv_store_node *, void *);
	void (*free)(struct kv_store_node *);
};

struct kv_store {
	struct kv_store_node *base[STORE_SIZE];
	const struct kv_store_ops *ops;
};

struct kv_store_node {
	struct kv_store_node *next;
};

void kv_store_init(struct kv_store *store, const struct kv_store_ops *ops) {
	memset(&store->base, 0, sizeof(store->base));
	store->ops = ops;
}

void kv_store_insert(struct kv_store *store, void *value) {
#if BENCHMARK
	if (optimize) {
		optimize = false;
		__jit_optimize();
	}
#endif

	struct kv_store_node *node = store->ops->alloc(value);
	size_t hash = store->ops->hash(node);


	size_t bucket = hash % STORE_SIZE;
	node->next = store->base[bucket];
	store->base[bucket] = node;
}

const struct kv_store_node *kv_store_get(struct kv_store *store, void *value) {
#if BENCHMARK
	if (optimize) {
		optimize = false;
		// __jit_optimize();
	}
#endif

	struct kv_store_node *node = store->ops->alloc(value);
	size_t hash = store->ops->hash(node);


	size_t bucket = hash % STORE_SIZE;
	for (const struct kv_store_node *curr = store->base[bucket]; curr != NULL; curr = curr->next) {
		if (store->ops->eq(curr, value)) {
			return curr;
		}
	}
	return NULL;
}

void kv_store_iter(struct kv_store *store, void (*iter)(struct kv_store *, struct kv_store_node *, void *), void *arg) {
	for (size_t bucket = 0; bucket < STORE_SIZE; bucket++) {
		struct kv_store_node *curr = store->base[bucket];
		while (curr != NULL) {
			struct kv_store_node *next = curr->next;
			iter(store, curr, arg);
			curr = next;
		}
	}
}

static void kv_store_destroy_helper(struct kv_store *store, struct kv_store_node *node, void *arg) {
	(void) arg;
	store->ops->free(node);
}

void kv_store_destroy(struct kv_store *store) {
	kv_store_iter(store, kv_store_destroy_helper, NULL);

	memset(&store->base, 0, sizeof(store->base));
}

struct kv_store_int {
	struct kv_store store;
};

struct kv_store_int_entry {
	int key;
	int value;
};


struct kv_store_int_node {
	struct kv_store_node node;
	int key;
	int value;
};


static struct kv_store_node *kv_store_int_alloc(void *value) {
	struct kv_store_int_node *node = malloc(sizeof(*node));
	if (node == NULL) {
		abort();
	}

	const struct kv_store_int_entry *value_int = (const struct kv_store_int_entry *) value;

	node->key = value_int->key;
	node->value = value_int->value;

	return &node->node;
}

static void kv_store_int_iter_print(struct kv_store *store, struct kv_store_node *node, void *arg) {
	(void) store;
	(void) arg;

	const struct kv_store_int_node *node_int = (const struct kv_store_int_node *) node;

	printf("Key: %d, Value: %d\n", node_int->key, node_int->value);
}

static size_t kv_store_int_hash(const struct kv_store_node *node) {
	const struct kv_store_int_node *node_int = (const struct kv_store_int_node *) node;
	return node_int->key;
}

static bool kv_store_int_eq(const struct kv_store_node *node, void *arg) {
	const struct kv_store_int_node *node_int = (const struct kv_store_int_node *) node;
	const struct kv_store_int_entry *entry = (const struct kv_store_int_entry *) arg;

	return node_int->key == entry->key;
}

static void kv_store_int_free(struct kv_store_node *node) {
	free(node);
}

static const struct kv_store_ops KV_STORE_INT_OPS = {
	.alloc = kv_store_int_alloc,
	.hash = kv_store_int_hash,
	.eq = kv_store_int_eq,
	.free = kv_store_int_free,
};

void kv_store_int_init(struct kv_store_int *store) {
	kv_store_init(&store->store, &KV_STORE_INT_OPS);
}

void kv_store_int_insert(struct kv_store_int *store, int key, int value) {
	struct kv_store_int_entry entry = {
		.value = value,
		.key = key,
	};
	kv_store_insert(&store->store, (void *) &entry);
}

void kv_store_int_dump(struct kv_store_int *store) {
	kv_store_iter(&store->store, kv_store_int_iter_print, NULL);
}

bool kv_store_int_get(struct kv_store_int *store, int key, int *value) {
	struct kv_store_int_entry entry = {
		.key = key,
		.value = 0,
	};
	const struct kv_store_int_node *node = (const struct kv_store_int_node *) kv_store_get(&store->store, (void *) &entry);
	if (node == NULL) {
		return false;
	}

	*value = node->value;
	return true;
}

void kv_store_int_destory(struct kv_store_int *store) {
	kv_store_destroy(&store->store);
}

#if BENCHMARK
static void *benchmark_timer(void *arg) {
	(void) arg;

    struct timespec start;
	struct timespec end;
	unsigned long elapsed_ns;

    // Get starting time
    clock_gettime(CLOCK_MONOTONIC, &start);

	// Wait 1ms
    do {
        clock_gettime(CLOCK_MONOTONIC, &end);
        elapsed_ns = (end.tv_sec - start.tv_sec) * 1000000000lu +
                     (end.tv_nsec - start.tv_nsec);
    } while (elapsed_ns < 1000000lu);

	// Signal elapsed timer
	running = false;

	return NULL;
}

static void benchmark(const char *cfg, FILE *output) {
	for (size_t i = 0; i < 1000; i++) {
		struct kv_store_int store;
		kv_store_int_init(&store);

		running = true;

		pthread_t timer_thread;
		if (pthread_create(&timer_thread, NULL, benchmark_timer, NULL) != 0) {
			abort();
		}

		size_t ops = 0;
		while (running) {
			kv_store_int_insert(&store, ops, ops + 1);
			ops++;
		}

		if (output != NULL) {
			fprintf(output, "%s;%lu\n", cfg, ops);
		}

		pthread_join(timer_thread, NULL);

		kv_store_int_destory(&store);
	}
}
#endif

int main (int argc, char *argv[])
{
	(void) argc;
	(void) argv;

#if BENCHMARK
	benchmark("default", NULL);

	__jit_enable_static_call(false);
	benchmark("default", stdout);

	optimize = true;
	__jit_enable_static_call(true);
	benchmark("instrumented", stdout);

	optimize = true;
	benchmark("optimized", stdout);

#else
	struct kv_store_int store;
	kv_store_int_init(&store);

	for (size_t i = 0; i< ITERATIONS; i++) {
		kv_store_int_insert(&store, i, i + 1);
	}

	kv_store_int_dump(&store);

	kv_store_int_destory(&store);
#endif

	return 0;
}
