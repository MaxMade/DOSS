#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdio.h>

#define NS_PID_MAX_NESTING 32
#define MAX_PERF_EVENTS     8
#define MAX_ENERGY_EVENTS   5
#define RLIMIT_NLIMITS      9
#define SIG_BPW            64


struct robust_list_head;
struct pipe;
struct thread_mm;

struct hw_lock {
	volatile int head;
	volatile int tail;
};

struct lock_namespace_access {
	struct hw_lock lock;
};

struct lock_objlist {
	struct hw_lock lock;
};

enum thread_state {
	THREAD_STATE_RUNNING = 1,
	THREAD_STATE_TRYING,
	THREAD_STATE_READY,
	THREAD_STATE_SLEEPING,
	THREAD_STATE_MEETING,
	THREAD_STATE_STOPPED,
	THREAD_STATE_WAIT4,
	THREAD_STATE_EXITED,
};

struct timeout_event {
	struct timeout_event *prev;
	struct timeout_event *next;
	int bucket;

	uint64_t to_time;
};

struct thread_usage {
	uint64_t utime;
	uint64_t stime;
	unsigned long minflt;
	unsigned long majflt;
	uint64_t nivcsw;
	uint64_t nvcsw;
};

struct perf_event {
	struct perf_event *prev;
	struct perf_event *next;
	struct perf_event_head *head;
	struct thread *thread;

	int64_t value;
	uint32_t last_energy_read;

	volatile uint8_t enabled;
	volatile uint8_t used;
	uint8_t thread_only;
};

struct rlimit {
	unsigned long rlim_cur;
	unsigned long rlim_max;
};

enum kern_signo_t {
	SIGHUP    =  1,
	SIGINT    =  2,
	SIGQUIT   =  3,
	SIGILL    =  4,
	SIGTRAP   =  5,
	SIGABRT   =  6,
	SIGIOT    =  SIGABRT,
	SIGEMT    =  7,
	SIGFPE    =  8,
	SIGKILL   =  9,
	SIGBUS    = 10,
	SIGSEGV   = 11,
	SIGSYS    = 12,
	SIGPIPE   = 13,
	SIGALRM   = 14,
	SIGTERM   = 15,
	SIGURG    = 16,
	SIGSTOP   = 17,
	SIGTSTP   = 18,
	SIGCONT   = 19,
	SIGCHLD   = 20,
	SIGTTIN   = 21,
	SIGTTOU   = 22,
	SIGIO     = 23,
	SIGXCPU   = 24,
	SIGXFSZ   = 25,
	SIGVTALRM = 26,
	SIGPROF   = 27,
	SIGWINCH  = 28,
	SIGINFO   = 29,
	SIGUSR1   = 30,
	SIGUSR2   = 31,

	SIGRTMIN  = 65,
	SIGRTMAX  = 128,

	NSIG      = 128,
};

struct abi_sigset {
	uint64_t bits[NSIG / SIG_BPW];
};

union sigval {
	int sival_int;
	void *sival_ptr;
};

struct siginfo {
	int si_signo;
	int si_errno;
	int si_code;

	union {
		char pad[128 - 3 * sizeof(int)];

		struct {
			int si_pid;
			int si_uid;
		} kill;

		struct {
			int si_tid;
			int si_overrun;
			union sigval si_value;
		} timer;

		struct {
			int si_pid;
			int si_uid;
			union sigval sigval;
		} rt;

		struct {
			int si_pid;
			int si_uid;
			int si_status;
		} sigchld;

		struct {
			void *si_addr;
			int si_trapno;
		} sigfault;

		struct {
			long si_band;
			int si_fd;
		} sigpoll;
	} si;
};

struct fpstate {
	uint16_t cwd;
	uint16_t swd;
	uint16_t twd;
	uint16_t fop;
	uint64_t rip;
	uint64_t rdp;
	uint32_t mxcsr;
	uint32_t mxcsr_mask;
	uint32_t st[32];
	uint32_t xmm[64];
	uint32_t reserved[24];
};

struct sigcontext {
	unsigned long r8;
	unsigned long r9;
	unsigned long r10;
	unsigned long r11;
	unsigned long r12;
	unsigned long r13;
	unsigned long r14;
	unsigned long r15;
	unsigned long rdi;
	unsigned long rsi;
	unsigned long rbp;
	unsigned long rbx;
	unsigned long rdx;
	unsigned long rax;
	unsigned long rcx;
	unsigned long rsp;
	unsigned long rip;
	unsigned long rflags;
	unsigned short cs;
	unsigned short gs;
	unsigned short fs;
	unsigned short __pad0;
	unsigned long error;
	unsigned long trapno;
	unsigned long oldmask;
	unsigned long cr2;
	struct fpstate *fpstate;
	unsigned long reserved1[8];
};

struct refcnt {
	int refcnt;
};

struct thread_fs {
	struct refcnt refcnt;

	struct lock_objlist lock;
	int umask;
	struct dentry *root;
	struct dentry *cwd;
} REF_TYPE;

struct thread {
	struct hw_ctxt *hw_ctxtp;

	int refcnt;

	struct thread *prev;
	struct thread *next;
	struct thread *run_prev;
	struct thread *run_next;
	struct thread *process_prev;
	struct thread *process_next;

	struct thread *ns_pid_next[NS_PID_MAX_NESTING];
	struct thread *ns_pid_prev[NS_PID_MAX_NESTING];


	struct lock_namespace_access net_ns_lock;
	struct lock_namespace_access mount_ns_lock;

	struct ns_net *net_ns;
	struct ns_mount *mount_ns;


	enum thread_state state;
	int needs_resched;
	char comm[16 + 1];
	uint64_t timeout;
	uint64_t timeout_begin;
	struct timeout_event timeout_event;
	int exit_code;
	int exit_sig;
	int prio;


	int tid[NS_PID_MAX_NESTING];


	int uid;
	int gid;
	int euid;
	int egid;
	int suid;
	int sgid;
	int fsuid;
	int fsgid;
	int group[16];
	int ngroups;


	struct thread_usage usage;
	struct perf_event events[MAX_PERF_EVENTS];
	struct perf_event sw_events[MAX_PERF_EVENTS];
	struct perf_event energy_events[MAX_ENERGY_EVENTS];


	struct rlimit rlim[RLIMIT_NLIMITS];

	struct thread_group *process;
	struct thread_files *files;
	struct thread_fs *fs;
	struct thread_mm *mm;
	struct thread_sig *sig;


	void *sigstack_sp;
	size_t sigstack_size;
	struct abi_sigset sigblock;
	struct abi_sigset sigpend;
	struct siginfo siginfo[NSIG];
	struct sigcontext sigcontext[NSIG];
	int meeting;
	enum kern_signo_t sighandle;
	struct siginfo sighandle_info;
	struct sigcontext sighandle_context;


	const struct abi_ops *abi_ops;


	int errno;


	int32_t *set_child_tid;
	int32_t *clear_child_tid;
	struct robust_list_head *robust_list;
	volatile uint64_t timer_cpu_begin;
	volatile uint64_t timer_userspace_begin;
	volatile bool timer_in_userspace;

	uint8_t _hw_ctxt[0] __attribute__((__aligned__(0x10)));
};


int main (int argc, char *argv[])
{
	struct thread_fs thread_fs = { 0 };
	struct thread thread = { 0 };

	struct thread *thread_ptr = &thread;

	// 1st sanity check
	void *hw_ctxtp_ptr = (void *) &thread.hw_ctxtp;
	size_t got_hw_ctxtp_offset = ((uintptr_t) hw_ctxtp_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_hw_ctxtp_offset = offsetof(struct thread, hw_ctxtp);
	if (got_hw_ctxtp_offset != expected_hw_ctxtp_offset) {
		fprintf(stderr, "Expected offset for hw_ctxtp: %lu, got: %lu\n", expected_hw_ctxtp_offset, got_hw_ctxtp_offset);
		return -1;
	}

	// 2nd sanity check
	void *refcnt_ptr = (void *) &thread.refcnt;
	size_t got_refcnt_offset = ((uintptr_t) refcnt_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_refcnt_offset = offsetof(struct thread, refcnt);
	if (got_refcnt_offset != expected_refcnt_offset) {
		fprintf(stderr, "Expected offset for refcnt: %lu, got: %lu\n", expected_refcnt_offset, got_refcnt_offset);
		return -1;
	}

	// 3rd sanity check
	void *prev_ptr = (void *) &thread.prev;
	size_t got_prev_offset = ((uintptr_t) prev_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_prev_offset = offsetof(struct thread, prev);
	if (got_prev_offset != expected_prev_offset) {
		fprintf(stderr, "Expected offset for prev: %lu, got: %lu\n", expected_prev_offset, got_prev_offset);
		return -1;
	}

	// 4th sanity check
	void *next_ptr = (void *) &thread.next;
	size_t got_next_offset = ((uintptr_t) next_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_next_offset = offsetof(struct thread, next);
	if (got_next_offset != expected_next_offset) {
		fprintf(stderr, "Expected offset for next: %lu, got: %lu\n", expected_next_offset, got_next_offset);
		return -1;
	}

	// 5th sanity check
	void *run_prev_ptr = (void *) &thread.run_prev;
	size_t got_run_prev_offset = ((uintptr_t) run_prev_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_run_prev_offset = offsetof(struct thread, run_prev);
	if (got_run_prev_offset != expected_run_prev_offset) {
		fprintf(stderr, "Expected offset for run_prev: %lu, got: %lu\n", expected_run_prev_offset, got_run_prev_offset);
		return -1;
	}

	// 6th sanity check
	void *run_next_ptr = (void *) &thread.run_next;
	size_t got_run_next_offset = ((uintptr_t) run_next_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_run_next_offset = offsetof(struct thread, run_next);
	if (got_run_next_offset != expected_run_next_offset) {
		fprintf(stderr, "Expected offset for run_next: %lu, got: %lu\n", expected_run_next_offset, got_run_next_offset);
		return -1;
	}

	// 7th sanity check
	void *ns_pid_next_ptr = (void *) &thread.ns_pid_next[0];
	size_t got_ns_pid_next_offset = ((uintptr_t) ns_pid_next_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_ns_pid_next_offset = offsetof(struct thread, ns_pid_next);
	if (got_ns_pid_next_offset != expected_ns_pid_next_offset) {
		fprintf(stderr, "Expected offset for ns_pid_next: %lu, got: %lu\n", expected_ns_pid_next_offset, got_ns_pid_next_offset);
		return -1;
	}

	// 8th sanity check
	void *ns_pid_prev_ptr = (void *) &thread.ns_pid_prev[0];
	size_t got_ns_pid_prev_offset = ((uintptr_t) ns_pid_prev_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_ns_pid_prev_offset = offsetof(struct thread, ns_pid_prev);
	if (got_ns_pid_prev_offset != expected_ns_pid_prev_offset) {
		fprintf(stderr, "Expected offset for ns_pid_prev: %lu, got: %lu\n", expected_ns_pid_prev_offset, got_ns_pid_prev_offset);
		return -1;
	}

	// 9th sanity check
	void *net_ns_lock_ptr = (void *) &thread.net_ns_lock;
	size_t got_net_ns_lock_offset = ((uintptr_t) net_ns_lock_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_net_ns_lock_offset = offsetof(struct thread, net_ns_lock);
	if (got_net_ns_lock_offset != expected_net_ns_lock_offset) {
		fprintf(stderr, "Expected offset for net_ns_lock: %lu, got: %lu\n", expected_net_ns_lock_offset, got_net_ns_lock_offset);
		return -1;
	}

	// 10th sanity check
	void *mount_ns_lock_ptr = (void *) &thread.mount_ns_lock;
	size_t got_mount_ns_lock_offset = ((uintptr_t) mount_ns_lock_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_mount_ns_lock_offset = offsetof(struct thread, mount_ns_lock);
	if (got_mount_ns_lock_offset != expected_mount_ns_lock_offset) {
		fprintf(stderr, "Expected offset for mount_ns_lock: %lu, got: %lu\n", expected_mount_ns_lock_offset, got_mount_ns_lock_offset);
		return -1;
	}

	// 11th sanity check
	void *net_ns_ptr = (void *) &thread.net_ns;
	size_t got_net_ns_offset = ((uintptr_t) net_ns_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_net_ns_offset = offsetof(struct thread, net_ns);
	if (got_net_ns_offset != expected_net_ns_offset) {
		fprintf(stderr, "Expected offset for net_ns: %lu, got: %lu\n", expected_net_ns_offset, got_net_ns_offset);
		return -1;
	}

	// 12th sanity check
	void *mount_ns_ptr = (void *) &thread.mount_ns;
	size_t got_mount_ns_offset = ((uintptr_t) mount_ns_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_mount_ns_offset = offsetof(struct thread, mount_ns);
	if (got_mount_ns_offset != expected_mount_ns_offset) {
		fprintf(stderr, "Expected offset for mount_ns: %lu, got: %lu\n", expected_mount_ns_offset, got_mount_ns_offset);
		return -1;
	}

	// 13th sanity check
	void *state_ptr = (void *) &thread.state;
	size_t got_state_offset = ((uintptr_t) state_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_state_offset = offsetof(struct thread, state);
	if (got_state_offset != expected_state_offset) {
		fprintf(stderr, "Expected offset for state: %lu, got: %lu\n", expected_state_offset, got_state_offset);
		return -1;
	}

	// 14th sanity check
	void *needs_resched_ptr = (void *) &thread.needs_resched;
	size_t got_needs_resched_offset = ((uintptr_t) needs_resched_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_needs_resched_offset = offsetof(struct thread, needs_resched);
	if (got_needs_resched_offset != expected_needs_resched_offset) {
		fprintf(stderr, "Expected offset for needs_resched: %lu, got: %lu\n", expected_needs_resched_offset, got_needs_resched_offset);
		return -1;
	}

	// 15th sanity check
	void *comm_ptr = (void *) &thread.comm;
	size_t got_comm_offset = ((uintptr_t) comm_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_comm_offset = offsetof(struct thread, comm);
	if (got_comm_offset != expected_comm_offset) {
		fprintf(stderr, "Expected offset for comm: %lu, got: %lu\n", expected_comm_offset, got_comm_offset);
		return -1;
	}

	// 16th sanity check
	void *timeout_ptr = (void *) &thread.timeout;
	size_t got_timeout_offset = ((uintptr_t) timeout_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_timeout_offset = offsetof(struct thread, timeout);
	if (got_timeout_offset != expected_timeout_offset) {
		fprintf(stderr, "Expected offset for timeout: %lu, got: %lu\n", expected_timeout_offset, got_timeout_offset);
		return -1;
	}

	// 17th sanity check
	void *timeout_begin_ptr = (void *) &thread.timeout_begin;
	size_t got_timeout_begin_offset = ((uintptr_t) timeout_begin_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_timeout_begin_offset = offsetof(struct thread, timeout_begin);
	if (got_timeout_begin_offset != expected_timeout_begin_offset) {
		fprintf(stderr, "Expected offset for timeout_begin: %lu, got: %lu\n", expected_timeout_begin_offset, got_timeout_begin_offset);
		return -1;
	}

	// 18th sanity check
	void *timeout_event_ptr = (void *) &thread.timeout_event;
	size_t got_timeout_event_offset = ((uintptr_t) timeout_event_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_timeout_event_offset = offsetof(struct thread, timeout_event);
	if (got_timeout_event_offset != expected_timeout_event_offset) {
		fprintf(stderr, "Expected offset for timeout_event: %lu, got: %lu\n", expected_timeout_event_offset, got_timeout_event_offset);
		return -1;
	}

	// 19th sanity check
	void *exit_code_ptr = (void *) &thread.exit_code;
	size_t got_exit_code_offset = ((uintptr_t) exit_code_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_exit_code_offset = offsetof(struct thread, exit_code);
	if (got_exit_code_offset != expected_exit_code_offset) {
		fprintf(stderr, "Expected offset for exit_code: %lu, got: %lu\n", expected_exit_code_offset, got_exit_code_offset);
		return -1;
	}

	// 20th sanity check
	void *exit_sig_ptr = (void *) &thread.exit_sig;
	size_t got_exit_sig_offset = ((uintptr_t) exit_sig_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_exit_sig_offset = offsetof(struct thread, exit_sig);
	if (got_exit_sig_offset != expected_exit_sig_offset) {
		fprintf(stderr, "Expected offset for exit_sig: %lu, got: %lu\n", expected_exit_sig_offset, got_exit_sig_offset);
		return -1;
	}

	// 21th sanity check
	void *prio_ptr = (void *) &thread.prio;
	size_t got_prio_offset = ((uintptr_t) prio_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_prio_offset = offsetof(struct thread, prio);
	if (got_prio_offset != expected_prio_offset) {
		fprintf(stderr, "Expected offset for prio: %lu, got: %lu\n", expected_prio_offset, got_prio_offset);
		return -1;
	}

	// 22th sanity check
	void *tid_ptr = (void *) &thread.tid;
	size_t got_tid_offset = ((uintptr_t) tid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_tid_offset = offsetof(struct thread, tid);
	if (got_tid_offset != expected_tid_offset) {
		fprintf(stderr, "Expected offset for tid: %lu, got: %lu\n", expected_tid_offset, got_tid_offset);
		return -1;
	}


	// 23th sanity check
	void *uid_ptr = (void *) &thread.uid;
	size_t got_uid_offset = ((uintptr_t) uid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_uid_offset = offsetof(struct thread, uid);
	if (got_uid_offset != expected_uid_offset) {
		fprintf(stderr, "Expected offset for uid: %lu, got: %lu\n", expected_uid_offset, got_uid_offset);
		return -1;
	}


	// 24th sanity check
	void *gid_ptr = (void *) &thread.gid;
	size_t got_gid_offset = ((uintptr_t) gid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_gid_offset = offsetof(struct thread, gid);
	if (got_gid_offset != expected_gid_offset) {
		fprintf(stderr, "Expected offset for gid: %lu, got: %lu\n", expected_gid_offset, got_gid_offset);
		return -1;
	}


	// 25th sanity check
	void *euid_ptr = (void *) &thread.euid;
	size_t got_euid_offset = ((uintptr_t) euid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_euid_offset = offsetof(struct thread, euid);
	if (got_euid_offset != expected_euid_offset) {
		fprintf(stderr, "Expected offset for euid: %lu, got: %lu\n", expected_euid_offset, got_euid_offset);
		return -1;
	}


	// 26th sanity check
	void *egid_ptr = (void *) &thread.egid;
	size_t got_egid_offset = ((uintptr_t) egid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_egid_offset = offsetof(struct thread, egid);
	if (got_egid_offset != expected_egid_offset) {
		fprintf(stderr, "Expected offset for egid: %lu, got: %lu\n", expected_egid_offset, got_egid_offset);
		return -1;
	}


	// 27th sanity check
	void *suid_ptr = (void *) &thread.suid;
	size_t got_suid_offset = ((uintptr_t) suid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_suid_offset = offsetof(struct thread, suid);
	if (got_suid_offset != expected_suid_offset) {
		fprintf(stderr, "Expected offset for suid: %lu, got: %lu\n", expected_suid_offset, got_suid_offset);
		return -1;
	}


	// 28th sanity check
	void *sgid_ptr = (void *) &thread.sgid;
	size_t got_sgid_offset = ((uintptr_t) sgid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sgid_offset = offsetof(struct thread, sgid);
	if (got_sgid_offset != expected_sgid_offset) {
		fprintf(stderr, "Expected offset for sgid: %lu, got: %lu\n", expected_sgid_offset, got_sgid_offset);
		return -1;
	}


	// 29th sanity check
	void *fsuid_ptr = (void *) &thread.fsuid;
	size_t got_fsuid_offset = ((uintptr_t) fsuid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_fsuid_offset = offsetof(struct thread, fsuid);
	if (got_fsuid_offset != expected_fsuid_offset) {
		fprintf(stderr, "Expected offset for fsuid: %lu, got: %lu\n", expected_fsuid_offset, got_fsuid_offset);
		return -1;
	}


	// 30th sanity check
	void *fsgid_ptr = (void *) &thread.fsgid;
	size_t got_fsgid_offset = ((uintptr_t) fsgid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_fsgid_offset = offsetof(struct thread, fsgid);
	if (got_fsgid_offset != expected_fsgid_offset) {
		fprintf(stderr, "Expected offset for fsgid: %lu, got: %lu\n", expected_fsgid_offset, got_fsgid_offset);
		return -1;
	}


	// 31th sanity check
	void *group_ptr = (void *) &thread.group;
	size_t got_group_offset = ((uintptr_t) group_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_group_offset = offsetof(struct thread, group);
	if (got_group_offset != expected_group_offset) {
		fprintf(stderr, "Expected offset for group: %lu, got: %lu\n", expected_group_offset, got_group_offset);
		return -1;
	}


	// 32th sanity check
	void *ngroups_ptr = (void *) &thread.ngroups;
	size_t got_ngroups_offset = ((uintptr_t) ngroups_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_ngroups_offset = offsetof(struct thread, ngroups);
	if (got_ngroups_offset != expected_ngroups_offset) {
		fprintf(stderr, "Expected offset for ngroups: %lu, got: %lu\n", expected_ngroups_offset, got_ngroups_offset);
		return -1;
	}


	// 33th sanity check
	void *usage_ptr = (void *) &thread.usage;
	size_t got_usage_offset = ((uintptr_t) usage_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_usage_offset = offsetof(struct thread, usage);
	if (got_usage_offset != expected_usage_offset) {
		fprintf(stderr, "Expected offset for usage: %lu, got: %lu\n", expected_usage_offset, got_usage_offset);
		return -1;
	}


	// 34th sanity check
	void *events_ptr = (void *) &thread.events;
	size_t got_events_offset = ((uintptr_t) events_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_events_offset = offsetof(struct thread, events);
	if (got_events_offset != expected_events_offset) {
		fprintf(stderr, "Expected offset for events: %lu, got: %lu\n", expected_events_offset, got_events_offset);
		return -1;
	}


	// 35th sanity check
	void *sw_events_ptr = (void *) &thread.sw_events;
	size_t got_sw_events_offset = ((uintptr_t) sw_events_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sw_events_offset = offsetof(struct thread, sw_events);
	if (got_sw_events_offset != expected_sw_events_offset) {
		fprintf(stderr, "Expected offset for sw_events: %lu, got: %lu\n", expected_sw_events_offset, got_sw_events_offset);
		return -1;
	}


	// 36th sanity check
	void *energy_events_ptr = (void *) &thread.energy_events;
	size_t got_energy_events_offset = ((uintptr_t) energy_events_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_energy_events_offset = offsetof(struct thread, energy_events);
	if (got_energy_events_offset != expected_energy_events_offset) {
		fprintf(stderr, "Expected offset for energy_events: %lu, got: %lu\n", expected_energy_events_offset, got_energy_events_offset);
		return -1;
	}


	// 37th sanity check
	void *rlim_ptr = (void *) &thread.rlim;
	size_t got_rlim_offset = ((uintptr_t) rlim_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_rlim_offset = offsetof(struct thread, rlim);
	if (got_rlim_offset != expected_rlim_offset) {
		fprintf(stderr, "Expected offset for rlim: %lu, got: %lu\n", expected_rlim_offset, got_rlim_offset);
		return -1;
	}


	// 38th sanity check
	void *process_ptr = (void *) &thread.process;
	size_t got_process_offset = ((uintptr_t) process_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_process_offset = offsetof(struct thread, process);
	if (got_process_offset != expected_process_offset) {
		fprintf(stderr, "Expected offset for process: %lu, got: %lu\n", expected_process_offset, got_process_offset);
		return -1;
	}


	// 39th sanity check
	void *files_ptr = (void *) &thread.files;
	size_t got_files_offset = ((uintptr_t) files_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_files_offset = offsetof(struct thread, files);
	if (got_files_offset != expected_files_offset) {
		fprintf(stderr, "Expected offset for files: %lu, got: %lu\n", expected_files_offset, got_files_offset);
		return -1;
	}


	// 40th sanity check
	void *fs_ptr = (void *) &thread.fs;
	size_t got_fs_offset = ((uintptr_t) fs_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_fs_offset = offsetof(struct thread, fs);
	if (got_fs_offset != expected_fs_offset) {
		fprintf(stderr, "Expected offset for fs: %lu, got: %lu\n", expected_fs_offset, got_fs_offset);
		return -1;
	}


	// 41th sanity check
	void *mm_ptr = (void *) &thread.mm;
	size_t got_mm_offset = ((uintptr_t) mm_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_mm_offset = offsetof(struct thread, mm);
	if (got_mm_offset != expected_mm_offset) {
		fprintf(stderr, "Expected offset for mm: %lu, got: %lu\n", expected_mm_offset, got_mm_offset);
		return -1;
	}


	// 42th sanity check
	void *sig_ptr = (void *) &thread.sig;
	size_t got_sig_offset = ((uintptr_t) sig_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sig_offset = offsetof(struct thread, sig);
	if (got_sig_offset != expected_sig_offset) {
		fprintf(stderr, "Expected offset for sig: %lu, got: %lu\n", expected_sig_offset, got_sig_offset);
		return -1;
	}


	// 43th sanity check
	void *sigstack_sp_ptr = (void *) &thread.sigstack_sp;
	size_t got_sigstack_sp_offset = ((uintptr_t) sigstack_sp_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sigstack_sp_offset = offsetof(struct thread, sigstack_sp);
	if (got_sigstack_sp_offset != expected_sigstack_sp_offset) {
		fprintf(stderr, "Expected offset for sigstack_sp: %lu, got: %lu\n", expected_sigstack_sp_offset, got_sigstack_sp_offset);
		return -1;
	}


	// 44th sanity check
	void *sigstack_size_ptr = (void *) &thread.sigstack_size;
	size_t got_sigstack_size_offset = ((uintptr_t) sigstack_size_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sigstack_size_offset = offsetof(struct thread, sigstack_size);
	if (got_sigstack_size_offset != expected_sigstack_size_offset) {
		fprintf(stderr, "Expected offset for sigstack_size: %lu, got: %lu\n", expected_sigstack_size_offset, got_sigstack_size_offset);
		return -1;
	}


	// 45th sanity check
	void *sigblock_ptr = (void *) &thread.sigblock;
	size_t got_sigblock_offset = ((uintptr_t) sigblock_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sigblock_offset = offsetof(struct thread, sigblock);
	if (got_sigblock_offset != expected_sigblock_offset) {
		fprintf(stderr, "Expected offset for sigblock: %lu, got: %lu\n", expected_sigblock_offset, got_sigblock_offset);
		return -1;
	}


	// 46th sanity check
	void *sigpend_ptr = (void *) &thread.sigpend;
	size_t got_sigpend_offset = ((uintptr_t) sigpend_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sigpend_offset = offsetof(struct thread, sigpend);
	if (got_sigpend_offset != expected_sigpend_offset) {
		fprintf(stderr, "Expected offset for sigpend: %lu, got: %lu\n", expected_sigpend_offset, got_sigpend_offset);
		return -1;
	}


	// 47th sanity check
	void *siginfo_ptr = (void *) &thread.siginfo;
	size_t got_siginfo_offset = ((uintptr_t) siginfo_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_siginfo_offset = offsetof(struct thread, siginfo);
	if (got_siginfo_offset != expected_siginfo_offset) {
		fprintf(stderr, "Expected offset for siginfo: %lu, got: %lu\n", expected_siginfo_offset, got_siginfo_offset);
		return -1;
	}


	// 48th sanity check
	void *sigcontext_ptr = (void *) &thread.sigcontext;
	size_t got_sigcontext_offset = ((uintptr_t) sigcontext_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sigcontext_offset = offsetof(struct thread, sigcontext);
	if (got_sigcontext_offset != expected_sigcontext_offset) {
		fprintf(stderr, "Expected offset for sigcontext: %lu, got: %lu\n", expected_sigcontext_offset, got_sigcontext_offset);
		return -1;
	}


	// 49th sanity check
	void *meeting_ptr = (void *) &thread.meeting;
	size_t got_meeting_offset = ((uintptr_t) meeting_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_meeting_offset = offsetof(struct thread, meeting);
	if (got_meeting_offset != expected_meeting_offset) {
		fprintf(stderr, "Expected offset for meeting: %lu, got: %lu\n", expected_meeting_offset, got_meeting_offset);
		return -1;
	}


	// 50th sanity check
	void *sighandle_ptr = (void *) &thread.sighandle;
	size_t got_sighandle_offset = ((uintptr_t) sighandle_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sighandle_offset = offsetof(struct thread, sighandle);
	if (got_sighandle_offset != expected_sighandle_offset) {
		fprintf(stderr, "Expected offset for sighandle: %lu, got: %lu\n", expected_sighandle_offset, got_sighandle_offset);
		return -1;
	}


	// 51th sanity check
	void *sighandle_info_ptr = (void *) &thread.sighandle_info;
	size_t got_sighandle_info_offset = ((uintptr_t) sighandle_info_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sighandle_info_offset = offsetof(struct thread, sighandle_info);
	if (got_sighandle_info_offset != expected_sighandle_info_offset) {
		fprintf(stderr, "Expected offset for sighandle_info: %lu, got: %lu\n", expected_sighandle_info_offset, got_sighandle_info_offset);
		return -1;
	}


	// 52th sanity check
	void *sighandle_context_ptr = (void *) &thread.sighandle_context;
	size_t got_sighandle_context_offset = ((uintptr_t) sighandle_context_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_sighandle_context_offset = offsetof(struct thread, sighandle_context);
	if (got_sighandle_context_offset != expected_sighandle_context_offset) {
		fprintf(stderr, "Expected offset for sighandle_context: %lu, got: %lu\n", expected_sighandle_context_offset, got_sighandle_context_offset);
		return -1;
	}


	// 53th sanity check
	void *abi_ops_ptr = (void *) &thread.abi_ops;
	size_t got_abi_ops_offset = ((uintptr_t) abi_ops_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_abi_ops_offset = offsetof(struct thread, abi_ops);
	if (got_abi_ops_offset != expected_abi_ops_offset) {
		fprintf(stderr, "Expected offset for abi_ops: %lu, got: %lu\n", expected_abi_ops_offset, got_abi_ops_offset);
		return -1;
	}


	// 54th sanity check
	void *errno_ptr = (void *) &thread.errno;
	size_t got_errno_offset = ((uintptr_t) errno_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_errno_offset = offsetof(struct thread, errno);
	if (got_errno_offset != expected_errno_offset) {
		fprintf(stderr, "Expected offset for errno: %lu, got: %lu\n", expected_errno_offset, got_errno_offset);
		return -1;
	}


	// 55th sanity check
	void *set_child_tid_ptr = (void *) &thread.set_child_tid;
	size_t got_set_child_tid_offset = ((uintptr_t) set_child_tid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_set_child_tid_offset = offsetof(struct thread, set_child_tid);
	if (got_set_child_tid_offset != expected_set_child_tid_offset) {
		fprintf(stderr, "Expected offset for set_child_tid: %lu, got: %lu\n", expected_set_child_tid_offset, got_set_child_tid_offset);
		return -1;
	}


	// 56th sanity check
	void *clear_child_tid_ptr = (void *) &thread.clear_child_tid;
	size_t got_clear_child_tid_offset = ((uintptr_t) clear_child_tid_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_clear_child_tid_offset = offsetof(struct thread, clear_child_tid);
	if (got_clear_child_tid_offset != expected_clear_child_tid_offset) {
		fprintf(stderr, "Expected offset for clear_child_tid: %lu, got: %lu\n", expected_clear_child_tid_offset, got_clear_child_tid_offset);
		return -1;
	}


	// 57th sanity check
	void *robust_list_ptr = (void *) &thread.robust_list;
	size_t got_robust_list_offset = ((uintptr_t) robust_list_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_robust_list_offset = offsetof(struct thread, robust_list);
	if (got_robust_list_offset != expected_robust_list_offset) {
		fprintf(stderr, "Expected offset for robust_list: %lu, got: %lu\n", expected_robust_list_offset, got_robust_list_offset);
		return -1;
	}


	// 58th sanity check
	void *timer_cpu_begin_ptr = (void *) &thread.timer_cpu_begin;
	size_t got_timer_cpu_begin_offset = ((uintptr_t) timer_cpu_begin_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_timer_cpu_begin_offset = offsetof(struct thread, timer_cpu_begin);
	if (got_timer_cpu_begin_offset != expected_timer_cpu_begin_offset) {
		fprintf(stderr, "Expected offset for timer_cpu_begin: %lu, got: %lu\n", expected_timer_cpu_begin_offset, got_timer_cpu_begin_offset);
		return -1;
	}


	// 59th sanity check
	void *timer_userspace_begin_ptr = (void *) &thread.timer_userspace_begin;
	size_t got_timer_userspace_begin_offset = ((uintptr_t) timer_userspace_begin_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_timer_userspace_begin_offset = offsetof(struct thread, timer_userspace_begin);
	if (got_timer_userspace_begin_offset != expected_timer_userspace_begin_offset) {
		fprintf(stderr, "Expected offset for timer_userspace_begin: %lu, got: %lu\n", expected_timer_userspace_begin_offset, got_timer_userspace_begin_offset);
		return -1;
	}


	// 60th sanity check
	void *timer_in_userspace_ptr = (void *) &thread.timer_in_userspace;
	size_t got_timer_in_userspace_offset = ((uintptr_t) timer_in_userspace_ptr) - ((uintptr_t) thread_ptr);
	size_t expected_timer_in_userspace_offset = offsetof(struct thread, timer_in_userspace);
	if (got_timer_in_userspace_offset != expected_timer_in_userspace_offset) {
		fprintf(stderr, "Expected offset for timer_in_userspace: %lu, got: %lu\n", expected_timer_in_userspace_offset, got_timer_in_userspace_offset);
		return -1;
	}


	// 61th sanity check
	void *_hw_ctxt_ptr = (void *) &thread._hw_ctxt;
	size_t got__hw_ctxt_offset = ((uintptr_t) _hw_ctxt_ptr) - ((uintptr_t) thread_ptr);
	size_t expected__hw_ctxt_offset = offsetof(struct thread, _hw_ctxt);
	if (got__hw_ctxt_offset != expected__hw_ctxt_offset) {
		fprintf(stderr, "Expected offset for _hw_ctxt: %lu, got: %lu\n", expected__hw_ctxt_offset, got__hw_ctxt_offset);
		return -1;
	}

	return 0;
}
