#include <stddef.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <errno.h>
#include <string.h>

struct list_element {
	struct list_element* prev;
	struct list_element* next;
};

struct list {
	struct list_element* front;
	struct list_element* back;
	size_t size;
};

struct list_int_element {
	struct list_element element;
	int value;
};

static struct list_element* __list_front(struct list* list) {
	return list->front;
}

static struct list_element* __list_back(struct list* list) {
	return list->back;
}

static void __list_push_back(struct list* list, struct list_element* element) {
	/* Increment size */
	list->size++;

	element->next = NULL;
	element->prev = list->back;

	/* Case 1: List is non-empty */
	if (list->back != NULL) {
		list->back->next = element;

	/* Case 2: List is empty */
	} else {
		list->front = element;
	}

	list->back = element;
}

static void __list_push_front(struct list* list, struct list_element* element) {
	/* Increment size */
	list->size++;

	element->prev = NULL;
	element->next = list->front;

	/* Case 1: List is non-empty */
	if (list->front != NULL) {
		list->front->prev = element;

	/* Case 2: List is empty */
	} else {
		list->back = element;
	}

	list->front = element;
}

static int __list_insert(struct list* list, struct list_element* element, size_t position) {
	/* Early out: Invalid position */
	if (position > list->size) {
		return -EINVAL;
	}

	/* Case 1: Prepend */
	if (position == 0) {
		__list_push_front(list, element);
		return 0;
	}

	/* Case 2: Append */
	if (position == list->size) {
		__list_push_back(list, element);
		return 0;
	}

	/* Case 3: Insert */
	list->size++;
	struct list_element* drag = list->front;
	for (size_t i = 0; i < position; i++) {
		drag = drag->next;
	}
	struct list_element* prev = drag->prev;
	struct list_element* next = drag;

	/* Update element */
	element->next = next;
	element->prev = prev;

	/* Update previous and next */
	prev->next = element;
	next->prev = element;

	return 0;
}

static struct list_element* __list_get(struct list* list, size_t position) {
	/* Early out: Out of Bounds */
	if (position >= list->size) {
		return NULL;
	}

	/* Iterate over list */
	struct list_element* drag = list->front;
	for (size_t i = 0; i < position; i++) {
		drag = drag->next;
	}

	return drag;
}

static struct list_element* __list_remove(struct list* list, struct list_element* element) {
	/* Decrement list size */
	list->size--;

	struct list_element* prev = element->prev;
	struct list_element* next = element->next;

	/* Update next element (if possible) */
	if (next != NULL) {
		next->prev = prev;

	/* Otherwise element was the last entry -> Update back */
	} else {
		list->back = prev;
	}

	/* Update prev element (if possible) */
	if (prev != NULL) {
		prev->next = next;

	/* Otherwise element was the first entry -> Update front */
	} else {
		list->front = next;
	}

	/* Invalidate pointers */
	element->next = NULL;
	element->prev = NULL;

	return element;
}

void __list_callback(struct list *list, void (*fn)(struct list_element *)) {
	/* Iterate over list */
	for (struct list_element* drag = list->front; drag != NULL; drag = drag->next) {
		fn(drag);
	}
}

void list_init(struct list* list) {
	list->front = NULL;
	list->back = NULL;
	list->size = 0;
}

bool list_empty(struct list* list) {
	return list->size == 0;
}

size_t list_size(struct list* list) {
	return list->size;
}

void list_clear(struct list *list) {
	size_t size = list_size(list);
	for (size_t i = 0; i < size; i++) {
		__list_remove(list, __list_front(list));
	}
}

int *list_int_front(struct list *list) {
	struct list_element *front = __list_front(list);
	if (front == NULL) {
		return NULL;
	}

	return &((struct list_int_element *) front)->value;
}

int *list_int_back(struct list *list) {
	struct list_element *back = __list_back(list);
	if (back == NULL) {
		return NULL;
	}

	return &((struct list_int_element *) back)->value;
}

int list_int_push_front(struct list *list, int value) {
	struct list_int_element *element = (struct list_int_element *) malloc(sizeof(*element));
	if (element == NULL) {
		return -1;
	}
	element->value = value;

	__list_push_front(list, &element->element);
	return 0;
}

int list_int_push_back(struct list *list, int value) {
	struct list_int_element *element = (struct list_int_element *) malloc(sizeof(*element));
	if (element == NULL) {
		return -1;
	}
	element->value = value;

	__list_push_back(list, &element->element);
	return 0;
}

int *list_int_get(struct list *list, size_t position) {
	struct list_element *element = __list_get(list, position);
	if (element != NULL) {
		return &(((struct list_int_element *) element)->value);
	}
	return NULL;
}

int list_int_remove(struct list *list, size_t position) {
	struct list_element *element = __list_get(list, position);
	if (element) {
		__list_remove(list, element);
		free(element);
		return 0;
	}

	return -1;
}

void __list_int_print_helper(struct list_element *element) {
	struct list_int_element *int_element = (struct list_int_element *) element;
	printf("%d", int_element->value);
	if (int_element->element.next) {
		putchar(' ');
	} else {
		putchar('\n');
	}
}

void list_int_print(struct list *list) {
	__list_callback(list, __list_int_print_helper);
}

int main(int argc, char *argv[])
{
	if (argc == 1 || strcmp(argv[1], "-h") == 0 || strcmp(argv[1], "--help") == 0) {
		printf("Usage %s: %s ARGS\n", argv[0], argv[0]);
		printf("Arguments:\n");
		printf("  e: Return if list is empty\n");
		printf("  s: Return list size\n");
		printf("  p<NUM>: Prepend <NUM> to list\n");
		printf("  a<NUM>: Append <NUM> to list\n");
		printf("  f: Show front of list (if any)\n");
		printf("  b: Show back of list (if any)\n");
		printf("  l: Show list\n");
		printf("  g<NUM>: Get value at position <NUM> (if any)\n");
		printf("  r<NUM>: Remove element at position <NUM> (if any)\n");
		return -1;
	}

	/* Create an empty list */
	struct list list;
	list_init(&list);

	for (int i = 1; i < argc; i++) {
		switch (argv[i][0]) {
			case 'e':
				if (list_empty(&list)) {
					puts("empty");
				} else {
					puts("non-empty");
				}
				break;
			case 's':
				printf("%lu\n", list_size(&list));
				break;
			case 'p':
				if (list_int_push_front(&list, atoi(&argv[i][1])) != 0) {
					return -1;
				}
				break;
			case 'a':
				if (list_int_push_back(&list, atoi(&argv[i][1])) != 0) {
					return -1;
				}
				break;
			case 'f':
				{
					int *front = list_int_front(&list);
					if (front != NULL) {
						printf("%d\n", *front);
					}
				}
				break;
			case 'b':
				{
					int *front = list_int_back(&list);
					if (front != NULL) {
						printf("%d\n", *front);
					}
				}
				break;
			case 'l':
				list_int_print(&list);
				break;
			case 'r':
				list_int_remove(&list, atoi(&argv[i][1]));
				break;
			case 'c':
				list_clear(&list);
				break;
			default:
				/* Ignore invalid character */
				break;
		};
	}

	return 0;
}
