; ModuleID = 'atomic_add_sub/test.c'
source_filename = "atomic_add_sub/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@counter = internal global i32 0, align 4

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store i64 0, ptr %6, align 8
  store i64 0, ptr %7, align 8
  store i64 0, ptr %8, align 8
  store i64 0, ptr %9, align 8
  %10 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @increment, ptr noundef null) #3
  %11 = icmp ne i32 %10, 0
  br i1 %11, label %12, label %13

12:                                               ; preds = %2
  store i32 -1, ptr %3, align 4
  br label %59

13:                                               ; preds = %2
  %14 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @increment, ptr noundef null) #3
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %17

16:                                               ; preds = %13
  store i32 -1, ptr %3, align 4
  br label %59

17:                                               ; preds = %13
  %18 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @increment, ptr noundef null) #3
  %19 = icmp ne i32 %18, 0
  br i1 %19, label %20, label %21

20:                                               ; preds = %17
  store i32 -1, ptr %3, align 4
  br label %59

21:                                               ; preds = %17
  %22 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @increment, ptr noundef null) #3
  %23 = icmp ne i32 %22, 0
  br i1 %23, label %24, label %25

24:                                               ; preds = %21
  store i32 -1, ptr %3, align 4
  br label %59

25:                                               ; preds = %21
  %26 = load i64, ptr %6, align 8
  %27 = call i32 @pthread_join(i64 noundef %26, ptr noundef null)
  %28 = load i64, ptr %7, align 8
  %29 = call i32 @pthread_join(i64 noundef %28, ptr noundef null)
  %30 = load i64, ptr %8, align 8
  %31 = call i32 @pthread_join(i64 noundef %30, ptr noundef null)
  %32 = load i64, ptr %9, align 8
  %33 = call i32 @pthread_join(i64 noundef %32, ptr noundef null)
  %34 = call i32 @pthread_create(ptr noundef %6, ptr noundef null, ptr noundef @decrement, ptr noundef null) #3
  %35 = icmp ne i32 %34, 0
  br i1 %35, label %36, label %37

36:                                               ; preds = %25
  store i32 -1, ptr %3, align 4
  br label %59

37:                                               ; preds = %25
  %38 = call i32 @pthread_create(ptr noundef %7, ptr noundef null, ptr noundef @decrement, ptr noundef null) #3
  %39 = icmp ne i32 %38, 0
  br i1 %39, label %40, label %41

40:                                               ; preds = %37
  store i32 -1, ptr %3, align 4
  br label %59

41:                                               ; preds = %37
  %42 = call i32 @pthread_create(ptr noundef %8, ptr noundef null, ptr noundef @decrement, ptr noundef null) #3
  %43 = icmp ne i32 %42, 0
  br i1 %43, label %44, label %45

44:                                               ; preds = %41
  store i32 -1, ptr %3, align 4
  br label %59

45:                                               ; preds = %41
  %46 = call i32 @pthread_create(ptr noundef %9, ptr noundef null, ptr noundef @decrement, ptr noundef null) #3
  %47 = icmp ne i32 %46, 0
  br i1 %47, label %48, label %49

48:                                               ; preds = %45
  store i32 -1, ptr %3, align 4
  br label %59

49:                                               ; preds = %45
  %50 = load i64, ptr %6, align 8
  %51 = call i32 @pthread_join(i64 noundef %50, ptr noundef null)
  %52 = load i64, ptr %7, align 8
  %53 = call i32 @pthread_join(i64 noundef %52, ptr noundef null)
  %54 = load i64, ptr %8, align 8
  %55 = call i32 @pthread_join(i64 noundef %54, ptr noundef null)
  %56 = load i64, ptr %9, align 8
  %57 = call i32 @pthread_join(i64 noundef %56, ptr noundef null)
  %58 = load i32, ptr @counter, align 4
  store i32 %58, ptr %3, align 4
  br label %59

59:                                               ; preds = %49, %48, %44, %40, %36, %24, %20, %16, %12
  %60 = load i32, ptr %3, align 4
  ret i32 %60
}

; Function Attrs: nounwind
declare i32 @pthread_create(ptr noundef, ptr noundef, ptr noundef, ptr noundef) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @increment(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %3, align 4
  br label %6

6:                                                ; preds = %13, %1
  %7 = load i32, ptr %3, align 4
  %8 = icmp slt i32 %7, 1001
  br i1 %8, label %9, label %16

9:                                                ; preds = %6
  store i32 1, ptr %4, align 4
  %10 = load i32, ptr %4, align 4
  %11 = atomicrmw add ptr @counter, i32 %10 seq_cst, align 4
  store i32 %11, ptr %5, align 4
  %12 = load i32, ptr %5, align 4
  br label %13

13:                                               ; preds = %9
  %14 = load i32, ptr %3, align 4
  %15 = add nsw i32 %14, 1
  store i32 %15, ptr %3, align 4
  br label %6, !llvm.loop !6

16:                                               ; preds = %6
  ret ptr null
}

declare i32 @pthread_join(i64 noundef, ptr noundef) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @decrement(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %3, align 4
  br label %6

6:                                                ; preds = %13, %1
  %7 = load i32, ptr %3, align 4
  %8 = icmp slt i32 %7, 1000
  br i1 %8, label %9, label %16

9:                                                ; preds = %6
  store i32 1, ptr %4, align 4
  %10 = load i32, ptr %4, align 4
  %11 = atomicrmw sub ptr @counter, i32 %10 seq_cst, align 4
  store i32 %11, ptr %5, align 4
  %12 = load i32, ptr %5, align 4
  br label %13

13:                                               ; preds = %9
  %14 = load i32, ptr %3, align 4
  %15 = add nsw i32 %14, 1
  store i32 %15, ptr %3, align 4
  br label %6, !llvm.loop !8

16:                                               ; preds = %6
  ret ptr null
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #3 = { nounwind }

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
