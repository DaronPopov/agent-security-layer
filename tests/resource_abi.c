#include <assert.h>
#include <errno.h>
#include <stdint.h>
#include <sys/resource.h>

int asl_memlock_v1(int configure, uint64_t expected_soft, uint64_t expected_hard,
		   uint64_t requested, uint64_t out[3]);

static struct rlimit limit;
static unsigned reads, writes;
static int fail_read, fail_write, ignore_write;

int __real_getrlimit(__rlimit_resource_t, struct rlimit *);
int __real_setrlimit(__rlimit_resource_t, const struct rlimit *);

int __wrap_getrlimit(__rlimit_resource_t kind, struct rlimit *out)
{
	if (kind != RLIMIT_MEMLOCK)
		return __real_getrlimit(kind, out);
	if (++reads == (unsigned)fail_read) {
		errno = EIO;
		return -1;
	}
	*out = limit;
	return 0;
}

int __wrap_setrlimit(__rlimit_resource_t kind, const struct rlimit *next)
{
	if (kind != RLIMIT_MEMLOCK)
		return __real_setrlimit(kind, next);
	assert(next->rlim_max == limit.rlim_max);
	writes++;
	if (fail_write) {
		errno = EPERM;
		return -1;
	}
	if (!ignore_write)
		limit = *next;
	return 0;
}

static void reset(rlim_t soft, rlim_t hard)
{
	limit = (struct rlimit){soft, hard};
	reads = writes = 0;
	fail_read = fail_write = ignore_write = 0;
}

int main(void)
{
	uint64_t out[3];

	reset(0, RLIM_INFINITY);
	assert(asl_memlock_v1(0, 0, 0, 0, out) == 0);
	assert(out[0] == 0 && out[1] == UINT64_MAX && reads == 1 && !writes);
	assert(asl_memlock_v1(1, 0, UINT64_MAX, UINT64_MAX, out) == 0);
	assert(out[0] == UINT64_MAX && out[1] == UINT64_MAX && writes == 1);

	reset(1, 2);
	assert(asl_memlock_v1(1, 1, 2, 1, out) == 0);
	assert(reads == 2 && !writes);
	assert(asl_memlock_v1(1, 0, 2, 2, out) == 4);
	assert(asl_memlock_v1(1, 1, 3, 2, out) == 4);
	assert(asl_memlock_v1(1, 1, 2, 0, out) == 4);
	assert(asl_memlock_v1(1, 1, 2, 3, out) == 4);
	assert(!writes);

	reset(1, 2);
	fail_read = 1;
	assert(asl_memlock_v1(0, 0, 0, 0, out) == 1 && out[2] == EIO);
	assert(!writes);

	reset(1, 2);
	fail_write = 1;
	assert(asl_memlock_v1(1, 1, 2, 2, out) == 2 && out[2] == EPERM);
	assert(reads == 1 && writes == 1 && limit.rlim_cur == 1);

	reset(1, 2);
	fail_read = 2;
	assert(asl_memlock_v1(1, 1, 2, 2, out) == 3 && out[2] == EIO);
	assert(writes == 1);

	reset(1, 2);
	ignore_write = 1;
	assert(asl_memlock_v1(1, 1, 2, 2, out) == 3 && out[2] == 0);
	assert(reads == 2 && writes == 1);
}
