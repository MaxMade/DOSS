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
	return strlen("123");
}
