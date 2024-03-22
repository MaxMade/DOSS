int atoi(const char *str) {
	int ret = 0;
	int sign = 1;

	// Skip whitespace characters
	while (*str == ' ') {
		str++;
	}

	// Check for negative number
	if (*str == '-') {
		sign = -1;
	}

	// Actual conversion
	while (*str != '\0') {
		if ('0' <= *str && *str <= '9') {
			int digit = *str - '0';
			ret *= 10;
			ret += digit;
		}

		// Process next character
		str++;
	}

	return sign * ret;
}

int main (int argc, char *argv[])
{
	if (argc == 1) {
		return -1;
	}

	return atoi(argv[1]);
}
