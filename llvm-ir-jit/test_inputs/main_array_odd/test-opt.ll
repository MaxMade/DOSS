; ModuleID = 'main_array_odd/test.c'
source_filename = "main_array_odd/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.coordinates = type { i32, i32, i32 }

@cube = dso_local local_unnamed_addr global [8 x %struct.coordinates] zeroinitializer, align 16
@.str = private unnamed_addr constant [12 x i8] c"(%d,%d,%d)\0A\00", align 1

; Function Attrs: nofree noinline nounwind uwtable
define dso_local noundef i32 @main(i32 noundef %0, ptr nocapture noundef readnone %1) local_unnamed_addr #0 {
  tail call void @llvm.memset.p0.i64(ptr noundef nonnull align 16 dereferenceable(20) @cube, i8 0, i64 20, i1 false)
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 1, i32 2), align 4, !tbaa !5
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 2), align 8, !tbaa !10
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 2, i32 1), align 4, !tbaa !11
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 2, i32 2), align 16, !tbaa !5
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 3), align 4, !tbaa !10
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 3, i32 1), align 8, !tbaa !11
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 3, i32 2), align 4, !tbaa !5
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 4), align 16, !tbaa !10
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 4, i32 1), align 4, !tbaa !11
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 4, i32 2), align 8, !tbaa !5
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 5), align 4, !tbaa !10
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 5, i32 1), align 16, !tbaa !11
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 5, i32 2), align 4, !tbaa !5
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 6), align 8, !tbaa !10
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 6, i32 1), align 4, !tbaa !11
  store i32 0, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 6, i32 2), align 16, !tbaa !5
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 7), align 4, !tbaa !10
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 7, i32 1), align 8, !tbaa !11
  store i32 1, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 7, i32 2), align 4, !tbaa !5
  %3 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 0, i32 noundef 0, i32 noundef 0)
  %4 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 1), align 4, !tbaa !10
  %5 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 1, i32 1), align 16, !tbaa !11
  %6 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 1, i32 2), align 4, !tbaa !5
  %7 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %4, i32 noundef %5, i32 noundef %6)
  %8 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 2), align 8, !tbaa !10
  %9 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 2, i32 1), align 4, !tbaa !11
  %10 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 2, i32 2), align 16, !tbaa !5
  %11 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %8, i32 noundef %9, i32 noundef %10)
  %12 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 3), align 4, !tbaa !10
  %13 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 3, i32 1), align 8, !tbaa !11
  %14 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 3, i32 2), align 4, !tbaa !5
  %15 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %12, i32 noundef %13, i32 noundef %14)
  %16 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 4), align 16, !tbaa !10
  %17 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 4, i32 1), align 4, !tbaa !11
  %18 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 4, i32 2), align 8, !tbaa !5
  %19 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %16, i32 noundef %17, i32 noundef %18)
  %20 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 5), align 4, !tbaa !10
  %21 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 5, i32 1), align 16, !tbaa !11
  %22 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 5, i32 2), align 4, !tbaa !5
  %23 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %20, i32 noundef %21, i32 noundef %22)
  %24 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 6), align 8, !tbaa !10
  %25 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 6, i32 1), align 4, !tbaa !11
  %26 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 6, i32 2), align 16, !tbaa !5
  %27 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %24, i32 noundef %25, i32 noundef %26)
  %28 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 7), align 4, !tbaa !10
  %29 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 7, i32 1), align 8, !tbaa !11
  %30 = load i32, ptr getelementptr inbounds ([8 x %struct.coordinates], ptr @cube, i64 0, i64 7, i32 2), align 4, !tbaa !5
  %31 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef %28, i32 noundef %29, i32 noundef %30)
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #1

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #2

attributes #0 = { nofree noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #2 = { nocallback nofree nounwind willreturn memory(argmem: write) }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!5 = !{!6, !7, i64 8}
!6 = !{!"coordinates", !7, i64 0, !7, i64 4, !7, i64 8}
!7 = !{!"int", !8, i64 0}
!8 = !{!"omnipotent char", !9, i64 0}
!9 = !{!"Simple C/C++ TBAA"}
!10 = !{!6, !7, i64 0}
!11 = !{!6, !7, i64 4}
