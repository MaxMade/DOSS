#include <stdio.h>
#include <asm/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>

static int foo = 42;

int main(int argc, char *argv[]) {
  (void)argc;
  (void)argv;

  if (syscall(SYS_arch_prctl, ARCH_SET_GS, &foo) == -1) {
    perror("arch_prctl(ARCH_SET_GS, ...)");
    return -1;
  }


  long local = 0;
  __asm__ volatile("movq %%gs:0x00, %0" : "=r"(local));
  return local;
}
