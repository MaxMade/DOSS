__attribute__((noreturn)) int should_not_return(void) {
}

int main (int argc, char *argv[])
{
	should_not_return();
	return 0;
}
