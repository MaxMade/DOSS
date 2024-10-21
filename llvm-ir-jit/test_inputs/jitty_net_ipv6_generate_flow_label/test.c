#include <stdint.h>
#include <assert.h>

uint32_t
rand(void)
{
	return 0;
}

uint64_t
hw_timestamp(void)
{
	return -1;
}

uint32_t
net_ipv6_generate_flow_label(void)
{
	uint32_t flow = (rand() ^ (uint32_t) hw_timestamp()) % 0xFFFFF + 1;
	assert(flow != 0);
	return flow;
}

int main(int argc, char *argv[])
{
	return net_ipv6_generate_flow_label();
}
