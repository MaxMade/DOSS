static int foo = 24;

asm(
	".text\n"
	"return_42:\n"
	"retq $42\n"

);

int main (int argc, char *argv[])
{
	return foo;
}
