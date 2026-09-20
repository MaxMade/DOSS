; ModuleID = 'main_bubble_sort/test.c'
source_filename = "main_bubble_sort/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@__const.main.a = private unnamed_addr constant [4 x i32] [i32 4, i32 3, i32 2, i32 1], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [4 x i32], align 16
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  %10 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.main.a, i64 16, i1 false)
  store i64 4, ptr %7, align 8
  store i64 0, ptr %8, align 8
  br label %11

11:                                               ; preds = %46, %2
  %12 = load i64, ptr %8, align 8
  %13 = load i64, ptr %7, align 8
  %14 = icmp slt i64 %12, %13
  br i1 %14, label %15, label %49

15:                                               ; preds = %11
  %16 = load i64, ptr %8, align 8
  store i64 %16, ptr %9, align 8
  br label %17

17:                                               ; preds = %42, %15
  %18 = load i64, ptr %9, align 8
  %19 = load i64, ptr %7, align 8
  %20 = icmp slt i64 %18, %19
  br i1 %20, label %21, label %45

21:                                               ; preds = %17
  %22 = load i64, ptr %8, align 8
  %23 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %22
  %24 = load i32, ptr %23, align 4
  %25 = load i64, ptr %9, align 8
  %26 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %25
  %27 = load i32, ptr %26, align 4
  %28 = icmp sgt i32 %24, %27
  br i1 %28, label %29, label %41

29:                                               ; preds = %21
  %30 = load i64, ptr %8, align 8
  %31 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %30
  %32 = load i32, ptr %31, align 4
  store i32 %32, ptr %10, align 4
  %33 = load i64, ptr %9, align 8
  %34 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %33
  %35 = load i32, ptr %34, align 4
  %36 = load i64, ptr %8, align 8
  %37 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %36
  store i32 %35, ptr %37, align 4
  %38 = load i32, ptr %10, align 4
  %39 = load i64, ptr %9, align 8
  %40 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 %39
  store i32 %38, ptr %40, align 4
  br label %41

41:                                               ; preds = %29, %21
  br label %42

42:                                               ; preds = %41
  %43 = load i64, ptr %9, align 8
  %44 = add nsw i64 %43, 1
  store i64 %44, ptr %9, align 8
  br label %17, !llvm.loop !6

45:                                               ; preds = %17
  br label %46

46:                                               ; preds = %45
  %47 = load i64, ptr %8, align 8
  %48 = add nsw i64 %47, 1
  store i64 %48, ptr %8, align 8
  br label %11, !llvm.loop !8

49:                                               ; preds = %11
  %50 = getelementptr inbounds [4 x i32], ptr %6, i64 0, i64 2
  %51 = load i32, ptr %50, align 8
  ret i32 %51
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

!llvm.module.flags = !{!0, !1, !2, !3, !4}
!llvm.ident = !{!5}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{i32 7, !"frame-pointer", i32 2}
!5 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!6 = distinct !{!6, !7}
!7 = !{!"llvm.loop.mustprogress"}
!8 = distinct !{!8, !7}
