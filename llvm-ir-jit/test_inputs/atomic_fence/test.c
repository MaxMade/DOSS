int main (int argc, char *argv[])
{
	__atomic_thread_fence(__ATOMIC_RELAXED);
	__atomic_thread_fence(__ATOMIC_ACQUIRE);
	__atomic_thread_fence(__ATOMIC_RELEASE);
	__atomic_thread_fence(__ATOMIC_ACQ_REL);
	__atomic_thread_fence(__ATOMIC_SEQ_CST);

	return 0;
}
