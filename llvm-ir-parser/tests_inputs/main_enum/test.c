enum status {
	Success = 0,
	Failure = 1,
};

typedef enum status status_t;

int main (int argc, char *argv[])
{
	status_t status = Success;
	return status;
}
