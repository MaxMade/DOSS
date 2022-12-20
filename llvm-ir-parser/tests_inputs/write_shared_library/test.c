#include <unistd.h>

int main (int argc, char *argv[])
{
	return write(STDOUT_FILENO, "Hello World!\n", 13);
}
