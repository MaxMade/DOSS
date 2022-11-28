static int llvm_ir_jit_result = 0;

int fake_main (int fake_argc, char *fake_argv[]) {
	return fake_argc;
}

int main (int argc, char *argv[])
{
	int fake_argc = 2;
	char **fake_argv = (char **) 0xdeadbabe;
	llvm_ir_jit_result = fake_main(fake_argc, fake_argv);
	return llvm_ir_jit_result;
}
