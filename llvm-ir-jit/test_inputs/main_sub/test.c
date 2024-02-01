int main (int argc, char *argv[])
{
	int i_argc = argc;
	unsigned int u_argc = (unsigned int) argc;

	int i_val = 42;
	i_val -= i_argc;

	unsigned int u_val = 42;
	u_val -= u_argc;

	return i_val + (int) u_val;
}
