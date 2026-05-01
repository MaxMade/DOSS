#ifndef _JIT_H_
#define _JIT_H_

#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Enable/disable [`SpectreV1MitigationPass`](crate::passes::transformations::spectrev1_mitigation::SpectreV1MitigationPass).
 */
bool __jit_enable_spectrev1_mitigation(bool enabled);

/**
 * Trigger recompilation to optimize calling function.
 */
void __jit_optimize(void);

/**
 * Trigger recompilation to deoptimize calling function.
 */
void __jit_deoptimize(void);

/**
 * Trace target function by identifier by inlining tracing function
 */
int __jit_trace(const char *identifier, const void *bitcode, unsigned long bitcode_size);


#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* _JIT_H_ */
