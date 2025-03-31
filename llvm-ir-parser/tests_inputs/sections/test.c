void __attribute__((section("a.text"))) foo() { }

void __attribute__((section("b.text"))) bar() { }

int main (int argc, char *argv[])
{
	return 0;
}

void __attribute__((section("c.text"))) baz() { }
