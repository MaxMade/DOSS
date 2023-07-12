static int foo = 0;

static void init(void) {
	foo = 42;
}

static void finit(void) {
	foo = 24;
}

void (*ini_ptr)(void) __attribute__ ((section(".ctors"))) = init;
void (*fini_ptr)(void) __attribute__ ((section(".dtors"))) = finit;

int main (int argc, char *argv[])
{
	return foo;
}
