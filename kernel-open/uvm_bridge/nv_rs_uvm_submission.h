/* SPDX-License-Identifier: MIT */
#ifndef NV_RS_UVM_SUBMISSION_H
#define NV_RS_UVM_SUBMISSION_H

#include <linux/types.h>

/* Private FFI shared by nvidia_rs and its UVM bridge. Addresses are kernel BAR0 mappings. */
struct nv_rs_uvm_submission {
	u64 chram;
	u64 doorbell;
	u32 work_token;
	u32 clear_token;
	u32 max_subctx;
};

#endif
