__attribute__((noreturn)) int should_not_return(void) {
	__builtin_unreachable();
}

int main (int argc, char *argv[])
{
	should_not_return();
	return 0;
}
