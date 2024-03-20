static int strlen(const char *str) {
	int len = 0;
	while (*str != '\0') {
		len++;
		str++;
	}
	return len;
}

int main (int argc, char *argv[])
{
	int len = 0;
	for (int i = 1; i < argc; i++) {
		len += strlen(argv[i]);
	}
	return len;
}
