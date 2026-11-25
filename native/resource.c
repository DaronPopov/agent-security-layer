#include <errno.h>
#include <stdint.h>
#include <sys/resource.h>

_Static_assert(sizeof(rlim_t) == sizeof(uint64_t), "64-bit rlim_t required");
_Static_assert(RLIM_INFINITY == UINT64_MAX, "unexpected infinity encoding");

/*
 * out = soft, hard, errno. Return 1 on initial read failure, 2 on
 * configuration failure, 3 on verification failure, 4 on changed input.
 * The standalone exec helper is the only mutating caller.
 */
int asl_memlock_v1(int configure, uint64_t expected_soft, uint64_t expected_hard,
		   uint64_t requested, uint64_t out[3])
{
	struct rlimit current, updated;

	out[2] = 0;
	if (getrlimit(RLIMIT_MEMLOCK, &current)) {
		out[2] = errno;
		return 1;
	}
	if (configure) {
		if (current.rlim_cur != expected_soft ||
		    current.rlim_max != expected_hard)
			return 4;
		if (requested < current.rlim_cur || requested > current.rlim_max)
			return 4;
		updated = current;
		updated.rlim_cur = requested;
		if (requested != current.rlim_cur &&
		    setrlimit(RLIMIT_MEMLOCK, &updated)) {
			out[2] = errno;
			return 2;
		}
		if (getrlimit(RLIMIT_MEMLOCK, &current)) {
			out[2] = errno;
			return 3;
		}
		if (current.rlim_cur != requested || current.rlim_max != expected_hard)
			return 3;
	}
	out[0] = current.rlim_cur;
	out[1] = current.rlim_max;
	return 0;
}
