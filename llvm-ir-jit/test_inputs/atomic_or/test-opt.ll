; ModuleID = 'atomic_or/test.c'
source_filename = "atomic_or/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.range = type { i32, i32 }

@counter = internal global i32 0, align 4

; Function Attrs: noinline nounwind uwtable
define dso_local i32 @main(i32 noundef %0, ptr nocapture noundef readnone %1) local_unnamed_addr #0 {
  %3 = alloca i64, align 8
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  %7 = alloca %struct.range, align 8
  %8 = alloca %struct.range, align 8
  %9 = alloca %struct.range, align 8
  %10 = alloca %struct.range, align 8
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %3) #5
  store i64 0, ptr %3, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %4) #5
  store i64 0, ptr %4, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %5) #5
  store i64 0, ptr %5, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %6) #5
  store i64 0, ptr %6, align 8, !tbaa !5
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %7) #5
  store i64 4294967296, ptr %7, align 8
  %11 = call i32 @pthread_create(ptr noundef nonnull %3, ptr noundef null, ptr noundef nonnull @or, ptr noundef nonnull %7) #5
  %12 = icmp eq i32 %11, 0
  br i1 %12, label %13, label %38

13:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %8) #5
  store i64 12884901890, ptr %8, align 8
  %14 = call i32 @pthread_create(ptr noundef nonnull %4, ptr noundef null, ptr noundef nonnull @or, ptr noundef nonnull %8) #5
  %15 = icmp eq i32 %14, 0
  br i1 %15, label %16, label %36

16:                                               ; preds = %13
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %9) #5
  store i64 21474836484, ptr %9, align 8
  %17 = call i32 @pthread_create(ptr noundef nonnull %5, ptr noundef null, ptr noundef nonnull @or, ptr noundef nonnull %9) #5
  %18 = icmp eq i32 %17, 0
  br i1 %18, label %19, label %34

19:                                               ; preds = %16
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %10) #5
  store i64 25769803782, ptr %10, align 8
  %20 = call i32 @pthread_create(ptr noundef nonnull %6, ptr noundef null, ptr noundef nonnull @or, ptr noundef nonnull %10) #5
  %21 = icmp eq i32 %20, 0
  br i1 %21, label %22, label %32

22:                                               ; preds = %19
  %23 = load i64, ptr %3, align 8, !tbaa !5
  %24 = call i32 @pthread_join(i64 noundef %23, ptr noundef null) #5
  %25 = load i64, ptr %4, align 8, !tbaa !5
  %26 = call i32 @pthread_join(i64 noundef %25, ptr noundef null) #5
  %27 = load i64, ptr %5, align 8, !tbaa !5
  %28 = call i32 @pthread_join(i64 noundef %27, ptr noundef null) #5
  %29 = load i64, ptr %6, align 8, !tbaa !5
  %30 = call i32 @pthread_join(i64 noundef %29, ptr noundef null) #5
  %31 = load volatile i32, ptr @counter, align 4, !tbaa !9
  br label %32

32:                                               ; preds = %19, %22
  %33 = phi i32 [ %31, %22 ], [ -1, %19 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %10) #5
  br label %34

34:                                               ; preds = %16, %32
  %35 = phi i32 [ %33, %32 ], [ -1, %16 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %9) #5
  br label %36

36:                                               ; preds = %13, %34
  %37 = phi i32 [ %35, %34 ], [ -1, %13 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %8) #5
  br label %38

38:                                               ; preds = %2, %36
  %39 = phi i32 [ %37, %36 ], [ -1, %2 ]
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %7) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %5) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %4) #5
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %3) #5
  ret i32 %39
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) local_unnamed_addr #2

; Function Attrs: nofree noinline norecurse nounwind memory(readwrite, argmem: read) uwtable
define internal noalias noundef ptr @or(ptr nocapture noundef readonly %0) #3 {
  %2 = load i32, ptr %0, align 4, !tbaa !11
  %3 = getelementptr inbounds %struct.range, ptr %0, i64 0, i32 1
  %4 = load i32, ptr %3, align 4, !tbaa !13
  %5 = icmp sgt i32 %2, %4
  br i1 %5, label %23, label %6

6:                                                ; preds = %1
  %7 = add i32 %4, 1
  %8 = sub i32 %7, %2
  %9 = sub i32 %4, %2
  %10 = and i32 %8, 7
  %11 = icmp eq i32 %10, 0
  br i1 %11, label %20, label %12

12:                                               ; preds = %6, %12
  %13 = phi i32 [ %17, %12 ], [ %2, %6 ]
  %14 = phi i32 [ %18, %12 ], [ 0, %6 ]
  %15 = shl nuw i32 1, %13
  %16 = atomicrmw volatile or ptr @counter, i32 %15 monotonic, align 4
  %17 = add i32 %13, 1
  %18 = add i32 %14, 1
  %19 = icmp eq i32 %18, %10
  br i1 %19, label %20, label %12, !llvm.loop !14

20:                                               ; preds = %12, %6
  %21 = phi i32 [ %2, %6 ], [ %17, %12 ]
  %22 = icmp ult i32 %9, 7
  br i1 %22, label %23, label %24

23:                                               ; preds = %20, %24, %1
  ret ptr null

24:                                               ; preds = %20, %24
  %25 = phi i32 [ %49, %24 ], [ %21, %20 ]
  %26 = shl nuw i32 1, %25
  %27 = atomicrmw volatile or ptr @counter, i32 %26 monotonic, align 4
  %28 = add i32 %25, 1
  %29 = shl nuw i32 1, %28
  %30 = atomicrmw volatile or ptr @counter, i32 %29 monotonic, align 4
  %31 = add i32 %25, 2
  %32 = shl nuw i32 1, %31
  %33 = atomicrmw volatile or ptr @counter, i32 %32 monotonic, align 4
  %34 = add i32 %25, 3
  %35 = shl nuw i32 1, %34
  %36 = atomicrmw volatile or ptr @counter, i32 %35 monotonic, align 4
  %37 = add i32 %25, 4
  %38 = shl nuw i32 1, %37
  %39 = atomicrmw volatile or ptr @counter, i32 %38 monotonic, align 4
  %40 = add i32 %25, 5
  %41 = shl nuw i32 1, %40
  %42 = atomicrmw volatile or ptr @counter, i32 %41 monotonic, align 4
  %43 = add i32 %25, 6
  %44 = shl nuw i32 1, %43
  %45 = atomicrmw volatile or ptr @counter, i32 %44 monotonic, align 4
  %46 = add i32 %25, 7
  %47 = shl nuw i32 1, %46
  %48 = atomicrmw volatile or ptr @counter, i32 %47 monotonic, align 4
  %49 = add i32 %25, 8
  %50 = icmp eq i32 %46, %4
  br i1 %50, label %23, label %24, !llvm.loop !16
}

declare i32 @pthread_join(i64 noundef, ptr noundef) local_unnamed_addr #4

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #1

attributes #0 = { noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { nofree noinline norecurse nounwind memory(readwrite, argmem: read) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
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
!11 = !{!12, !10, i64 0}
!12 = !{!"range", !10, i64 0, !10, i64 4}
!13 = !{!12, !10, i64 4}
!14 = distinct !{!14, !15}
!15 = !{!"llvm.loop.unroll.disable"}
!16 = distinct !{!16, !17}
!17 = !{!"llvm.loop.mustprogress"}
