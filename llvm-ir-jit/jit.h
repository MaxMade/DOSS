#ifndef _JIT_H_
#define _JIT_H_

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

/**
 * Enable/disable [`SpectreV1MitigationPass`](crate::passes::transformations::spectrev1_mitigation::SpectreV1MitigationPass).
 */
bool __jit_enable_spectrev1_mitigation(bool enabled);

/**
 * Enable/disable [`StaticCallPass (Analysis)`](crate::passes::analysis::static_call::StaticCallPass))
 * and [`StaticCallPass (Transformations)`](crate::passes::transformations::static_call::StaticCallPass)).
 */
bool __jit_enable_static_call(bool enabled);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* _JIT_H_ */
