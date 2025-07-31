#include <stdio.h>
#include <stdlib.h>

#define ITERATIONS 1024

struct btree_ops {
	struct btree_node *(*alloc)(void *);
	int (*cmp)(const struct btree_node *, const struct btree_node *);
	void (*free)(struct btree_node *);
};

struct btree {
	struct btree_node *root;
	const struct btree_ops *ops;
};

struct btree_node {
	struct btree_node *parent;
	struct btree_node *left;
	struct btree_node *right;
};

void btree_init(struct btree *tree, const struct btree_ops *ops) {
	tree->root = NULL;
	tree->ops = ops;
}

struct btree_int_node {
	struct btree_node node;
	int value;
};

void btree_insert(struct btree *tree, void *value) {
	struct btree_node *node = tree->ops->alloc(value);
	node->parent = NULL;
	node->left = NULL;
	node->right = NULL;
	if (tree->root == NULL) {
		tree->root = node;
	} else {
		struct btree_node **drag = &tree->root;
		while (1) {
			struct btree_node **drag_next = NULL;
			if (tree->ops->cmp(*drag, node) > 0) {
				drag_next = &(*drag)->right;
			} else {
				drag_next = &(*drag)->left;
			}

			if (*drag_next == NULL) {
				*drag_next = node;
				node->parent = *drag;
				break;
			}

			drag = drag_next;
		}
	}
}

static void btree_node_iter(struct btree_node *node, void (*iter)(struct btree_node *)) {
	if (node->left) {
		btree_node_iter(node->left, iter);
	}

	iter(node);

	if (node->right) {
		btree_node_iter(node->right, iter);
	}
}

void btree_iter(struct btree *tree, void (*iter)(struct btree_node *)) {
	if (tree->root == NULL) {
		return;
	}

	btree_node_iter(tree->root, iter);
}

void btree_destroy(struct btree *tree) {
	btree_iter(tree, tree->ops->free);

	tree->root = NULL;
}

static struct btree_node *btree_int_alloc(void *value) {
	struct btree_int_node *node = malloc(sizeof(*node));
	if (node == NULL) {
		abort();
	}

	node->value = *((const int *) value);

	return &node->node;
}

static void btree_int_iter_print(struct btree_node *node) {
	const struct btree_int_node *int_node = (const struct btree_int_node *) node;
	printf("%d\n", int_node->value);
}

static int btree_int_cmp(const struct btree_node *a, const struct btree_node *b) {
	const struct btree_int_node *_a = (const struct btree_int_node *) a;
	const struct btree_int_node *_b = (const struct btree_int_node *) b;

	return _a->value < _b->value;
}

static void btree_int_free(struct btree_node *node) {
	free(node);
}

static const struct btree_ops BTREE_INT_OPS = {
	.alloc = btree_int_alloc,
	.cmp = btree_int_cmp,
	.free = btree_int_free,
};

static int values[ITERATIONS];

int main (int argc, char *argv[])
{
	srand(42);
	for (size_t i = 0; i < ITERATIONS; i++) {
		values[i] = rand();
	}

	struct btree tree;
	btree_init(&tree, &BTREE_INT_OPS);
	for (size_t i = 0; i< ITERATIONS; i++) {
		btree_insert(&tree, &values[i]);
	}

	btree_iter(&tree, btree_int_iter_print);

	btree_destroy(&tree);

	return 0;
}
