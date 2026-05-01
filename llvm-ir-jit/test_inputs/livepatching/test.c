#include "../../jit.h"

#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <unistd.h>

#define MAX_BITCODE_SIZE (16 * 1024 * 1024)

static int foo(void) {
  static int counter = 0;
  return counter++;
}

int main(int argc, char *argv[]) {
  if (argc != 2) {
    fprintf(stderr, "Usage: %s BITCODE\n", argv[0]);
    return -1;
  }

  foo();

  int fd = open(argv[1], O_RDONLY);
  if (fd < 0) {
    perror("open");
    return -1;
  }

  struct stat st;
  if (fstat(fd, &st) < 0) {
    perror("fstat");
    close(fd);
    return -1;
  }

  size_t size = st.st_size;
  char *bitcode = malloc(size + 1);
  if (!bitcode) {
    perror("fstat");
    close(fd);
    return -1;
  }

  ssize_t n = read(fd, bitcode, size);
  if (n < 0 || (size_t)n != size) {
    perror("read");
    free(bitcode);
    close(fd);
    return -1;
  }

  bitcode[size] = '\0'; // safe to treat as C string
  close(fd);

	__jit_trace("foo", bitcode, size);

	foo();
	return 0;
}
