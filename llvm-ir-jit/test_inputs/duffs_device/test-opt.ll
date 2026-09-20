; ModuleID = 'duffs_device/test.c'
source_filename = "duffs_device/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.src = private unnamed_addr constant [8 x i32] [i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7, i32 8], align 16
@.str = private unnamed_addr constant [10 x i8] c"%d == %d\0A\00", align 1

; Function Attrs: nofree noinline norecurse nosync nounwind memory(readwrite, inaccessiblemem: none) uwtable
define dso_local void @copy(ptr nocapture noundef writeonly %0, ptr nocapture noundef readonly %1, i64 noundef %2) local_unnamed_addr #0 {
  %4 = add i64 %2, 7
  %5 = lshr i64 %4, 3
  %6 = trunc i64 %5 to i32
  %7 = and i64 %2, 7
  switch i64 %7, label %66 [
    i64 0, label %8
    i64 7, label %15
    i64 6, label %22
    i64 5, label %29
    i64 4, label %36
    i64 3, label %43
    i64 2, label %50
    i64 1, label %57
  ]

8:                                                ; preds = %3, %57
  %9 = phi ptr [ %61, %57 ], [ %1, %3 ]
  %10 = phi ptr [ %63, %57 ], [ %0, %3 ]
  %11 = phi i32 [ %64, %57 ], [ %6, %3 ]
  %12 = getelementptr inbounds i32, ptr %9, i64 1
  %13 = load i32, ptr %9, align 4, !tbaa !5
  %14 = getelementptr inbounds i32, ptr %10, i64 1
  store i32 %13, ptr %10, align 4, !tbaa !5
  br label %15

15:                                               ; preds = %3, %8
  %16 = phi ptr [ %12, %8 ], [ %1, %3 ]
  %17 = phi ptr [ %14, %8 ], [ %0, %3 ]
  %18 = phi i32 [ %11, %8 ], [ %6, %3 ]
  %19 = getelementptr inbounds i32, ptr %16, i64 1
  %20 = load i32, ptr %16, align 4, !tbaa !5
  %21 = getelementptr inbounds i32, ptr %17, i64 1
  store i32 %20, ptr %17, align 4, !tbaa !5
  br label %22

22:                                               ; preds = %3, %15
  %23 = phi ptr [ %19, %15 ], [ %1, %3 ]
  %24 = phi ptr [ %21, %15 ], [ %0, %3 ]
  %25 = phi i32 [ %18, %15 ], [ %6, %3 ]
  %26 = getelementptr inbounds i32, ptr %23, i64 1
  %27 = load i32, ptr %23, align 4, !tbaa !5
  %28 = getelementptr inbounds i32, ptr %24, i64 1
  store i32 %27, ptr %24, align 4, !tbaa !5
  br label %29

29:                                               ; preds = %3, %22
  %30 = phi ptr [ %26, %22 ], [ %1, %3 ]
  %31 = phi ptr [ %28, %22 ], [ %0, %3 ]
  %32 = phi i32 [ %25, %22 ], [ %6, %3 ]
  %33 = getelementptr inbounds i32, ptr %30, i64 1
  %34 = load i32, ptr %30, align 4, !tbaa !5
  %35 = getelementptr inbounds i32, ptr %31, i64 1
  store i32 %34, ptr %31, align 4, !tbaa !5
  br label %36

36:                                               ; preds = %3, %29
  %37 = phi ptr [ %33, %29 ], [ %1, %3 ]
  %38 = phi ptr [ %35, %29 ], [ %0, %3 ]
  %39 = phi i32 [ %32, %29 ], [ %6, %3 ]
  %40 = getelementptr inbounds i32, ptr %37, i64 1
  %41 = load i32, ptr %37, align 4, !tbaa !5
  %42 = getelementptr inbounds i32, ptr %38, i64 1
  store i32 %41, ptr %38, align 4, !tbaa !5
  br label %43

43:                                               ; preds = %3, %36
  %44 = phi ptr [ %40, %36 ], [ %1, %3 ]
  %45 = phi ptr [ %42, %36 ], [ %0, %3 ]
  %46 = phi i32 [ %39, %36 ], [ %6, %3 ]
  %47 = getelementptr inbounds i32, ptr %44, i64 1
  %48 = load i32, ptr %44, align 4, !tbaa !5
  %49 = getelementptr inbounds i32, ptr %45, i64 1
  store i32 %48, ptr %45, align 4, !tbaa !5
  br label %50

50:                                               ; preds = %3, %43
  %51 = phi ptr [ %47, %43 ], [ %1, %3 ]
  %52 = phi ptr [ %49, %43 ], [ %0, %3 ]
  %53 = phi i32 [ %46, %43 ], [ %6, %3 ]
  %54 = getelementptr inbounds i32, ptr %51, i64 1
  %55 = load i32, ptr %51, align 4, !tbaa !5
  %56 = getelementptr inbounds i32, ptr %52, i64 1
  store i32 %55, ptr %52, align 4, !tbaa !5
  br label %57

57:                                               ; preds = %3, %50
  %58 = phi ptr [ %1, %3 ], [ %54, %50 ]
  %59 = phi ptr [ %0, %3 ], [ %56, %50 ]
  %60 = phi i32 [ %6, %3 ], [ %53, %50 ]
  %61 = getelementptr inbounds i32, ptr %58, i64 1
  %62 = load i32, ptr %58, align 4, !tbaa !5
  %63 = getelementptr inbounds i32, ptr %59, i64 1
  store i32 %62, ptr %59, align 4, !tbaa !5
  %64 = add nsw i32 %60, -1
  %65 = icmp sgt i32 %60, 1
  br i1 %65, label %8, label %67, !llvm.loop !9

66:                                               ; preds = %3
  unreachable

67:                                               ; preds = %57
  ret void
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: nofree noinline nounwind uwtable
define dso_local noundef i32 @main(i32 noundef %0, ptr nocapture noundef readnone %1) local_unnamed_addr #2 {
  %3 = alloca [8 x i32], align 16
  call void @llvm.lifetime.start.p0(i64 32, ptr nonnull %3) #4
  call void @copy(ptr noundef nonnull %3, ptr noundef nonnull @__const.main.src, i64 noundef 8)
  %4 = load i32, ptr %3, align 16, !tbaa !5
  %5 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 1, i32 noundef %4)
  %6 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 1
  %7 = load i32, ptr %6, align 4, !tbaa !5
  %8 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 2, i32 noundef %7)
  %9 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 2
  %10 = load i32, ptr %9, align 8, !tbaa !5
  %11 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 3, i32 noundef %10)
  %12 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 3
  %13 = load i32, ptr %12, align 4, !tbaa !5
  %14 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 4, i32 noundef %13)
  %15 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 4
  %16 = load i32, ptr %15, align 16, !tbaa !5
  %17 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 5, i32 noundef %16)
  %18 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 5
  %19 = load i32, ptr %18, align 4, !tbaa !5
  %20 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 6, i32 noundef %19)
  %21 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 6
  %22 = load i32, ptr %21, align 8, !tbaa !5
  %23 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 7, i32 noundef %22)
  %24 = getelementptr inbounds [8 x i32], ptr %3, i64 0, i64 7
  %25 = load i32, ptr %24, align 4, !tbaa !5
  %26 = tail call i32 (ptr, ...) @printf(ptr noundef nonnull dereferenceable(1) @.str, i32 noundef 8, i32 noundef %25)
  call void @llvm.lifetime.end.p0(i64 32, ptr nonnull %3) #4
  ret i32 0
}

; Function Attrs: nofree nounwind
declare noundef i32 @printf(ptr nocapture noundef readonly, ...) local_unnamed_addr #3

attributes #0 = { nofree noinline norecurse nosync nounwind memory(readwrite, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nofree noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!5 = !{!6, !6, i64 0}
!6 = !{!"int", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = distinct !{!9, !10}
!10 = !{!"llvm.loop.mustprogress"}
