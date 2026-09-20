; ModuleID = 'atomic_add_sub/test.c'
source_filename = "atomic_add_sub/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@counter = internal global i32 0, align 4

; Function Attrs: noinline nounwind uwtable
define dso_local i32 @main(i32 noundef %0, ptr nocapture noundef readnone %1) local_unnamed_addr #0 {
  %3 = alloca i64, align 8
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %3) #5
  store i64 0, ptr %3, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4) #5
  store i64 0, ptr %4, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %5) #5
  store i64 0, ptr %5, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %6) #5
  store i64 0, ptr %6, align 8, !tbaa !5
  %7 = call i32 @pthread_create(ptr noundef nonnull %3, ptr noundef null, ptr noundef nonnull @increment, ptr noundef null) #5
  %8 = icmp eq i32 %7, 0
  br i1 %8, label %9, label %48

9:                                                ; preds = %2
  %10 = call i32 @pthread_create(ptr noundef nonnull %4, ptr noundef null, ptr noundef nonnull @increment, ptr noundef null) #5
  %11 = icmp eq i32 %10, 0
  br i1 %11, label %12, label %48

12:                                               ; preds = %9
  %13 = call i32 @pthread_create(ptr noundef nonnull %5, ptr noundef null, ptr noundef nonnull @increment, ptr noundef null) #5
  %14 = icmp eq i32 %13, 0
  br i1 %14, label %15, label %48

15:                                               ; preds = %12
  %16 = call i32 @pthread_create(ptr noundef nonnull %6, ptr noundef null, ptr noundef nonnull @increment, ptr noundef null) #5
  %17 = icmp eq i32 %16, 0
  br i1 %17, label %18, label %48

18:                                               ; preds = %15
  %19 = load i64, ptr %3, align 8, !tbaa !5
  %20 = call i32 @pthread_join(i64 noundef %19, ptr noundef null) #5
  %21 = load i64, ptr %4, align 8, !tbaa !5
  %22 = call i32 @pthread_join(i64 noundef %21, ptr noundef null) #5
  %23 = load i64, ptr %5, align 8, !tbaa !5
  %24 = call i32 @pthread_join(i64 noundef %23, ptr noundef null) #5
  %25 = load i64, ptr %6, align 8, !tbaa !5
  %26 = call i32 @pthread_join(i64 noundef %25, ptr noundef null) #5
  %27 = call i32 @pthread_create(ptr noundef nonnull %3, ptr noundef null, ptr noundef nonnull @decrement, ptr noundef null) #5
  %28 = icmp eq i32 %27, 0
  br i1 %28, label %29, label %48

29:                                               ; preds = %18
  %30 = call i32 @pthread_create(ptr noundef nonnull %4, ptr noundef null, ptr noundef nonnull @decrement, ptr noundef null) #5
  %31 = icmp eq i32 %30, 0
  br i1 %31, label %32, label %48

32:                                               ; preds = %29
  %33 = call i32 @pthread_create(ptr noundef nonnull %5, ptr noundef null, ptr noundef nonnull @decrement, ptr noundef null) #5
  %34 = icmp eq i32 %33, 0
  br i1 %34, label %35, label %48

35:                                               ; preds = %32
  %36 = call i32 @pthread_create(ptr noundef nonnull %6, ptr noundef null, ptr noundef nonnull @decrement, ptr noundef null) #5
  %37 = icmp eq i32 %36, 0
  br i1 %37, label %38, label %48

38:                                               ; preds = %35
  %39 = load i64, ptr %3, align 8, !tbaa !5
  %40 = call i32 @pthread_join(i64 noundef %39, ptr noundef null) #5
  %41 = load i64, ptr %4, align 8, !tbaa !5
  %42 = call i32 @pthread_join(i64 noundef %41, ptr noundef null) #5
  %43 = load i64, ptr %5, align 8, !tbaa !5
  %44 = call i32 @pthread_join(i64 noundef %43, ptr noundef null) #5
  %45 = load i64, ptr %6, align 8, !tbaa !5
  %46 = call i32 @pthread_join(i64 noundef %45, ptr noundef null) #5
  %47 = load i32, ptr @counter, align 4, !tbaa !9
  br label %48

48:                                               ; preds = %35, %32, %29, %18, %15, %12, %9, %2, %38
  %49 = phi i32 [ %47, %38 ], [ -1, %2 ], [ -1, %9 ], [ -1, %12 ], [ -1, %15 ], [ -1, %18 ], [ -1, %29 ], [ -1, %32 ], [ -1, %35 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %5) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %3) #5
  ret i32 %49
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) local_unnamed_addr #2

; Function Attrs: nofree noinline norecurse nounwind memory(readwrite, argmem: none, inaccessiblemem: none) uwtable
define internal noalias noundef ptr @increment(ptr nocapture readnone %0) #3 {
  br label %3

2:                                                ; preds = %3
  ret ptr null

3:                                                ; preds = %3, %1
  %4 = phi i32 [ 0, %1 ], [ %18, %3 ]
  %5 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %6 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %7 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %8 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %9 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %10 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %11 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %12 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %13 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %14 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %15 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %16 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %17 = atomicrmw add ptr @counter, i32 1 seq_cst, align 4
  %18 = add nuw nsw i32 %4, 13
  %19 = icmp eq i32 %18, 1001
  br i1 %19, label %2, label %3, !llvm.loop !11
}

declare i32 @pthread_join(i64 noundef, ptr noundef) local_unnamed_addr #4

; Function Attrs: nofree noinline norecurse nounwind memory(readwrite, argmem: none, inaccessiblemem: none) uwtable
define internal noalias noundef ptr @decrement(ptr nocapture readnone %0) #3 {
  br label %3

2:                                                ; preds = %3
  ret ptr null

3:                                                ; preds = %3, %1
  %4 = phi i32 [ 0, %1 ], [ %15, %3 ]
  %5 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %6 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %7 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %8 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %9 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %10 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %11 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %12 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %13 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %14 = atomicrmw sub ptr @counter, i32 1 seq_cst, align 4
  %15 = add nuw nsw i32 %4, 10
  %16 = icmp eq i32 %15, 1000
  br i1 %16, label %2, label %3, !llvm.loop !13
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #1

attributes #0 = { noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { nofree noinline norecurse nounwind memory(readwrite, argmem: none, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!5 = !{!6, !6, i64 0}
!6 = !{!"long", !7, i64 0}
!7 = !{!"omnipotent char", !8, i64 0}
!8 = !{!"Simple C/C++ TBAA"}
!9 = !{!10, !10, i64 0}
!10 = !{!"int", !7, i64 0}
!11 = distinct !{!11, !12}
!12 = !{!"llvm.loop.mustprogress"}
!13 = distinct !{!13, !12}
