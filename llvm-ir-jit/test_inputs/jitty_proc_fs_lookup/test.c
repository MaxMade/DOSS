#include <string.h>

enum fs_proc_fn {
  FS_PROC_INVALID = 0,
  FS_PROC = 10,
  FS_PROC_CMDLINE,
  FS_PROC_INTERRUPTS,
  FS_PROC_LOADAVG,
  FS_PROC_MEMINFO,
  FS_PROC_NET,
  FS_PROC_SELF,
  FS_PROC_STAT,
  FS_PROC_THREAD_SELF,
  FS_PROC_UPTIME,
  FS_PROC_TGID,
  FS_PROC_TGID_CMDLINE,
  FS_PROC_TGID_CWD,
  FS_PROC_TGID_COMM,
  FS_PROC_TGID_FD,
  FS_PROC_TGID_ENVIRON,
  FS_PROC_TGID_EXE,
  FS_PROC_TGID_NET,
  FS_PROC_TGID_OOM_ADJ,
  FS_PROC_TGID_OOM_SCORE_ADJ,
  FS_PROC_TGID_ROOT,
  FS_PROC_TGID_STAT,
  FS_PROC_TGID_STATM,
  FS_PROC_TGID_STATUS,
  FS_PROC_TGID_TASK,
  FS_PROC_TGID_UID_MAP,
  FS_PROC_TGID_GID_MAP,
  FS_PROC_TGID_SETGROUPS,
  FS_PROC_TGID_NS,
  FS_PROC_TGID_FD_FD,
  FS_PROC_TGID_NET_ARP,
  FS_PROC_TGID_NET_DEV,
  FS_PROC_TGID_NET_ROUTE,
  FS_PROC_TGID_NET_RPC,
  FS_PROC_TGID_NET_IF_INET6,
  FS_PROC_TGID_NET_RPC_AUTHUNIXIP,
  FS_PROC_TGID_NET_RPC_NFSDEXPORT,
  FS_PROC_TGID_NET_RPC_AUTHUNIXIP_CHANNEL,
  FS_PROC_TGID_NET_RPC_NFSDEXPORT_CHANNEL,
  FS_PROC_TGID_TASK_TID,
  FS_PROC_TGID_TASK_TID_CMDLINE,
  FS_PROC_TGID_TASK_TID_CWD,
  FS_PROC_TGID_TASK_TID_COMM,
  FS_PROC_TGID_TASK_TID_FD,
  FS_PROC_TGID_TASK_TID_ENVIRON,
  FS_PROC_TGID_TASK_TID_EXE,
  FS_PROC_TGID_TASK_TID_NET,
  FS_PROC_TGID_TASK_TID_OOM_ADJ,
  FS_PROC_TGID_TASK_TID_OOM_SCORE_ADJ,
  FS_PROC_TGID_TASK_TID_ROOT,
  FS_PROC_TGID_TASK_TID_STAT,
  FS_PROC_TGID_TASK_TID_STATM,
  FS_PROC_TGID_TASK_TID_STATUS,
  FS_PROC_TGID_TASK_TID_UID_MAP,
  FS_PROC_TGID_TASK_TID_GID_MAP,
  FS_PROC_TGID_TASK_TID_SETGROUPS,
  FS_PROC_TGID_TASK_TID_FD_FD,
  FS_PROC_TGID_NS_USER,
  FS_PROC_TGID_NS_PID,
  FS_PROC_TGID_NS_NET,
  FS_PROC_TGID_NS_MOUNT,
  FS_PROC_MAX_FN,
};

struct fs_proc_dir_entry {
  const char *name;
  enum fs_proc_fn fn;
};

struct fs_proc_dir_entries {
  const size_t num_children;
  const struct fs_proc_dir_entry *children;
};

static enum fs_proc_fn
fs_proc_lookup_child(const struct fs_proc_dir_entries *dir, const char *name) {
  for (size_t i = 0; i < dir->num_children; ++i) {
    if (!strcmp(dir->children[i].name, name)) {
      return dir->children[i].fn;
    }
  }
  return FS_PROC_INVALID;
}

int main(int argc, char *argv[]) {

	struct fs_proc_dir_entry children[2] = {
		{.name = "interrupts", .fn = FS_PROC_INTERRUPTS},
		{.name = "cmdline", .fn = FS_PROC_CMDLINE}
	};

	struct fs_proc_dir_entries proc = {
		.num_children = 2,
		.children = &children[0],
	};

	enum fs_proc_fn fn = fs_proc_lookup_child(&proc, "cmdline");
	if (fn == FS_PROC_CMDLINE) {
		return 0;
	}
	return -1;
}
