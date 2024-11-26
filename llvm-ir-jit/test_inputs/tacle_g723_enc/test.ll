; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.g723_enc_state_t = type { i64, i16, i16, i16, i16, [2 x i16], [6 x i16], [2 x i16], [6 x i16], [2 x i16], i8 }

@g723_enc_INPUT = dso_local global [256 x i32] [i32 51, i32 17, i32 31, i32 53, i32 95, i32 17, i32 70, i32 22, i32 49, i32 12, i32 8, i32 39, i32 28, i32 37, i32 99, i32 54, i32 77, i32 65, i32 77, i32 78, i32 83, i32 15, i32 63, i32 31, i32 35, i32 92, i32 52, i32 40, i32 61, i32 79, i32 94, i32 87, i32 87, i32 68, i32 76, i32 58, i32 39, i32 35, i32 20, i32 83, i32 42, i32 46, i32 98, i32 12, i32 21, i32 96, i32 74, i32 41, i32 78, i32 76, i32 96, i32 2, i32 32, i32 76, i32 24, i32 59, i32 4, i32 96, i32 32, i32 5, i32 44, i32 92, i32 57, i32 12, i32 57, i32 25, i32 50, i32 23, i32 48, i32 41, i32 88, i32 43, i32 36, i32 38, i32 4, i32 16, i32 52, i32 70, i32 9, i32 40, i32 78, i32 24, i32 34, i32 23, i32 30, i32 30, i32 89, i32 3, i32 65, i32 40, i32 68, i32 73, i32 94, i32 23, i32 84, i32 97, i32 78, i32 43, i32 68, i32 81, i32 16, i32 28, i32 13, i32 87, i32 75, i32 21, i32 14, i32 29, i32 81, i32 22, i32 56, i32 72, i32 19, i32 99, i32 25, i32 43, i32 76, i32 86, i32 90, i32 98, i32 39, i32 43, i32 12, i32 46, i32 24, i32 99, i32 65, i32 61, i32 24, i32 45, i32 79, i32 7, i32 48, i32 15, i32 24, i32 95, i32 62, i32 99, i32 48, i32 80, i32 75, i32 38, i32 48, i32 53, i32 9, i32 60, i32 35, i32 14, i32 78, i32 71, i32 45, i32 71, i32 9, i32 97, i32 55, i32 74, i32 58, i32 64, i32 78, i32 18, i32 30, i32 28, i32 69, i32 29, i32 57, i32 42, i32 30, i32 44, i32 57, i32 49, i32 61, i32 42, i32 13, i32 25, i32 3, i32 98, i32 11, i32 38, i32 65, i32 35, i32 55, i32 36, i32 57, i32 48, i32 16, i32 62, i32 17, i32 56, i32 29, i32 88, i32 84, i32 85, i32 90, i32 60, i32 54, i32 16, i32 66, i32 69, i32 26, i32 10, i32 82, i32 19, i32 42, i32 35, i32 84, i32 13, i32 26, i32 17, i32 48, i32 38, i32 50, i32 50, i32 35, i32 53, i32 12, i32 52, i32 61, i32 74, i32 56, i32 34, i32 80, i32 59, i32 26, i32 67, i32 55, i32 79, i32 89, i32 89, i32 6, i32 80, i32 91, i32 65, i32 16, i32 30, i32 16, i32 28, i32 85, i32 54, i32 3, i32 20, i32 2, i32 36, i32 62, i32 52, i32 55, i32 15, i32 83, i32 3, i32 2, i32 38, i32 62, i32 2, i32 63, i32 92, i32 37, i32 73], align 16
@g723_enc_power2 = dso_local global [15 x i16] [i16 1, i16 2, i16 4, i16 8, i16 16, i16 32, i16 64, i16 128, i16 256, i16 512, i16 1024, i16 2048, i16 4096, i16 8192, i16 16384], align 16
@g723_enc_qtab_723_24 = dso_local global [3 x i16] [i16 8, i16 218, i16 331], align 2
@g723_enc_dqlntab = dso_local global [16 x i16] [i16 -2048, i16 4, i16 135, i16 213, i16 273, i16 323, i16 373, i16 425, i16 425, i16 373, i16 323, i16 273, i16 213, i16 135, i16 4, i16 -2048], align 16
@g723_enc_witab = dso_local global [16 x i16] [i16 -12, i16 18, i16 41, i16 64, i16 112, i16 198, i16 355, i16 1122, i16 1122, i16 355, i16 198, i16 112, i16 64, i16 41, i16 18, i16 -12], align 16
@g723_enc_fitab = dso_local global [16 x i16] [i16 0, i16 0, i16 0, i16 512, i16 512, i16 512, i16 1536, i16 3584, i16 3584, i16 1536, i16 512, i16 512, i16 512, i16 0, i16 0, i16 0], align 16
@g723_enc_pack_output.out_buffer = internal global i32 0, align 4
@g723_enc_pack_output.out_bits = internal global i32 0, align 4
@g723_enc_pack_output.i = internal global i32 0, align 4
@g723_enc_OUTPUT = dso_local global [256 x i32] zeroinitializer, align 16
@g723_enc_state = dso_local global %struct.g723_enc_state_t zeroinitializer, align 8

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_fmult(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i16, align 2
  %6 = alloca i16, align 2
  %7 = alloca i16, align 2
  %8 = alloca i16, align 2
  %9 = alloca i16, align 2
  %10 = alloca i16, align 2
  store i32 %0, ptr %3, align 4
  store i32 %1, ptr %4, align 4
  %11 = load i32, ptr %3, align 4
  %12 = icmp sgt i32 %11, 0
  br i1 %12, label %13, label %15

13:                                               ; preds = %2
  %14 = load i32, ptr %3, align 4
  br label %19

15:                                               ; preds = %2
  %16 = load i32, ptr %3, align 4
  %17 = sub nsw i32 0, %16
  %18 = and i32 %17, 8191
  br label %19

19:                                               ; preds = %15, %13
  %20 = phi i32 [ %14, %13 ], [ %18, %15 ]
  %21 = trunc i32 %20 to i16
  store i16 %21, ptr %5, align 2
  %22 = load i16, ptr %5, align 2
  %23 = sext i16 %22 to i32
  %24 = call i32 @g723_enc_quan(i32 noundef %23, ptr noundef @g723_enc_power2, i32 noundef 3)
  %25 = sub nsw i32 %24, 6
  %26 = trunc i32 %25 to i16
  store i16 %26, ptr %6, align 2
  %27 = load i16, ptr %5, align 2
  %28 = sext i16 %27 to i32
  %29 = icmp eq i32 %28, 0
  br i1 %29, label %30, label %31

30:                                               ; preds = %19
  br label %50

31:                                               ; preds = %19
  %32 = load i16, ptr %6, align 2
  %33 = sext i16 %32 to i32
  %34 = icmp sge i32 %33, 0
  br i1 %34, label %35, label %41

35:                                               ; preds = %31
  %36 = load i16, ptr %5, align 2
  %37 = sext i16 %36 to i32
  %38 = load i16, ptr %6, align 2
  %39 = sext i16 %38 to i32
  %40 = ashr i32 %37, %39
  br label %48

41:                                               ; preds = %31
  %42 = load i16, ptr %5, align 2
  %43 = sext i16 %42 to i32
  %44 = load i16, ptr %6, align 2
  %45 = sext i16 %44 to i32
  %46 = sub nsw i32 0, %45
  %47 = shl i32 %43, %46
  br label %48

48:                                               ; preds = %41, %35
  %49 = phi i32 [ %40, %35 ], [ %47, %41 ]
  br label %50

50:                                               ; preds = %48, %30
  %51 = phi i32 [ 32, %30 ], [ %49, %48 ]
  %52 = trunc i32 %51 to i16
  store i16 %52, ptr %7, align 2
  %53 = load i16, ptr %6, align 2
  %54 = sext i16 %53 to i32
  %55 = load i32, ptr %4, align 4
  %56 = ashr i32 %55, 6
  %57 = and i32 %56, 15
  %58 = add nsw i32 %54, %57
  %59 = sub nsw i32 %58, 13
  %60 = trunc i32 %59 to i16
  store i16 %60, ptr %8, align 2
  %61 = load i16, ptr %7, align 2
  %62 = sext i16 %61 to i32
  %63 = load i32, ptr %4, align 4
  %64 = and i32 %63, 63
  %65 = mul nsw i32 %62, %64
  %66 = add nsw i32 %65, 48
  %67 = ashr i32 %66, 4
  %68 = trunc i32 %67 to i16
  store i16 %68, ptr %9, align 2
  %69 = load i16, ptr %8, align 2
  %70 = sext i16 %69 to i32
  %71 = icmp sge i32 %70, 0
  br i1 %71, label %72, label %79

72:                                               ; preds = %50
  %73 = load i16, ptr %9, align 2
  %74 = sext i16 %73 to i32
  %75 = load i16, ptr %8, align 2
  %76 = sext i16 %75 to i32
  %77 = shl i32 %74, %76
  %78 = and i32 %77, 32767
  br label %86

79:                                               ; preds = %50
  %80 = load i16, ptr %9, align 2
  %81 = sext i16 %80 to i32
  %82 = load i16, ptr %8, align 2
  %83 = sext i16 %82 to i32
  %84 = sub nsw i32 0, %83
  %85 = ashr i32 %81, %84
  br label %86

86:                                               ; preds = %79, %72
  %87 = phi i32 [ %78, %72 ], [ %85, %79 ]
  %88 = trunc i32 %87 to i16
  store i16 %88, ptr %10, align 2
  %89 = load i32, ptr %3, align 4
  %90 = load i32, ptr %4, align 4
  %91 = xor i32 %89, %90
  %92 = icmp slt i32 %91, 0
  br i1 %92, label %93, label %97

93:                                               ; preds = %86
  %94 = load i16, ptr %10, align 2
  %95 = sext i16 %94 to i32
  %96 = sub nsw i32 0, %95
  br label %100

97:                                               ; preds = %86
  %98 = load i16, ptr %10, align 2
  %99 = sext i16 %98 to i32
  br label %100

100:                                              ; preds = %97, %93
  %101 = phi i32 [ %96, %93 ], [ %99, %97 ]
  ret i32 %101
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_quan(i32 noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store i32 %2, ptr %6, align 4
  store i32 0, ptr %8, align 4
  store i32 1, ptr %9, align 4
  store i32 0, ptr %7, align 4
  br label %10

10:                                               ; preds = %28, %3
  %11 = load i32, ptr %7, align 4
  %12 = load i32, ptr %6, align 4
  %13 = icmp slt i32 %11, %12
  br i1 %13, label %14, label %31

14:                                               ; preds = %10
  %15 = load i32, ptr %9, align 4
  %16 = icmp ne i32 %15, 0
  br i1 %16, label %17, label %27

17:                                               ; preds = %14
  %18 = load i32, ptr %4, align 4
  %19 = load ptr, ptr %5, align 8
  %20 = getelementptr inbounds i16, ptr %19, i32 1
  store ptr %20, ptr %5, align 8
  %21 = load i16, ptr %19, align 2
  %22 = sext i16 %21 to i32
  %23 = icmp slt i32 %18, %22
  br i1 %23, label %24, label %26

24:                                               ; preds = %17
  %25 = load i32, ptr %7, align 4
  store i32 %25, ptr %8, align 4
  store i32 0, ptr %9, align 4
  br label %26

26:                                               ; preds = %24, %17
  br label %27

27:                                               ; preds = %26, %14
  br label %28

28:                                               ; preds = %27
  %29 = load i32, ptr %7, align 4
  %30 = add nsw i32 %29, 1
  store i32 %30, ptr %7, align 4
  br label %10, !llvm.loop !6

31:                                               ; preds = %10
  %32 = load i32, ptr %8, align 4
  ret i32 %32
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_abs(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  %3 = load i32, ptr %2, align 4
  %4 = icmp slt i32 %3, 0
  br i1 %4, label %5, label %8

5:                                                ; preds = %1
  %6 = load i32, ptr %2, align 4
  %7 = sub nsw i32 0, %6
  br label %10

8:                                                ; preds = %1
  %9 = load i32, ptr %2, align 4
  br label %10

10:                                               ; preds = %8, %5
  %11 = phi i32 [ %7, %5 ], [ %9, %8 ]
  ret i32 %11
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_predictor_zero(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  %5 = load ptr, ptr %2, align 8
  %6 = getelementptr inbounds %struct.g723_enc_state_t, ptr %5, i32 0, i32 6
  %7 = getelementptr inbounds [6 x i16], ptr %6, i64 0, i64 0
  %8 = load i16, ptr %7, align 4
  %9 = sext i16 %8 to i32
  %10 = ashr i32 %9, 2
  %11 = load ptr, ptr %2, align 8
  %12 = getelementptr inbounds %struct.g723_enc_state_t, ptr %11, i32 0, i32 8
  %13 = getelementptr inbounds [6 x i16], ptr %12, i64 0, i64 0
  %14 = load i16, ptr %13, align 4
  %15 = sext i16 %14 to i32
  %16 = call i32 @g723_enc_fmult(i32 noundef %10, i32 noundef %15)
  store i32 %16, ptr %4, align 4
  store i32 1, ptr %3, align 4
  br label %17

17:                                               ; preds = %39, %1
  %18 = load i32, ptr %3, align 4
  %19 = icmp slt i32 %18, 6
  br i1 %19, label %20, label %42

20:                                               ; preds = %17
  %21 = load ptr, ptr %2, align 8
  %22 = getelementptr inbounds %struct.g723_enc_state_t, ptr %21, i32 0, i32 6
  %23 = load i32, ptr %3, align 4
  %24 = sext i32 %23 to i64
  %25 = getelementptr inbounds [6 x i16], ptr %22, i64 0, i64 %24
  %26 = load i16, ptr %25, align 2
  %27 = sext i16 %26 to i32
  %28 = ashr i32 %27, 2
  %29 = load ptr, ptr %2, align 8
  %30 = getelementptr inbounds %struct.g723_enc_state_t, ptr %29, i32 0, i32 8
  %31 = load i32, ptr %3, align 4
  %32 = sext i32 %31 to i64
  %33 = getelementptr inbounds [6 x i16], ptr %30, i64 0, i64 %32
  %34 = load i16, ptr %33, align 2
  %35 = sext i16 %34 to i32
  %36 = call i32 @g723_enc_fmult(i32 noundef %28, i32 noundef %35)
  %37 = load i32, ptr %4, align 4
  %38 = add nsw i32 %37, %36
  store i32 %38, ptr %4, align 4
  br label %39

39:                                               ; preds = %20
  %40 = load i32, ptr %3, align 4
  %41 = add nsw i32 %40, 1
  store i32 %41, ptr %3, align 4
  br label %17, !llvm.loop !8

42:                                               ; preds = %17
  %43 = load i32, ptr %4, align 4
  ret i32 %43
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_predictor_pole(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  %3 = load ptr, ptr %2, align 8
  %4 = getelementptr inbounds %struct.g723_enc_state_t, ptr %3, i32 0, i32 5
  %5 = getelementptr inbounds [2 x i16], ptr %4, i64 0, i64 1
  %6 = load i16, ptr %5, align 2
  %7 = sext i16 %6 to i32
  %8 = ashr i32 %7, 2
  %9 = load ptr, ptr %2, align 8
  %10 = getelementptr inbounds %struct.g723_enc_state_t, ptr %9, i32 0, i32 9
  %11 = getelementptr inbounds [2 x i16], ptr %10, i64 0, i64 1
  %12 = load i16, ptr %11, align 2
  %13 = sext i16 %12 to i32
  %14 = call i32 @g723_enc_fmult(i32 noundef %8, i32 noundef %13)
  %15 = load ptr, ptr %2, align 8
  %16 = getelementptr inbounds %struct.g723_enc_state_t, ptr %15, i32 0, i32 5
  %17 = getelementptr inbounds [2 x i16], ptr %16, i64 0, i64 0
  %18 = load i16, ptr %17, align 8
  %19 = sext i16 %18 to i32
  %20 = ashr i32 %19, 2
  %21 = load ptr, ptr %2, align 8
  %22 = getelementptr inbounds %struct.g723_enc_state_t, ptr %21, i32 0, i32 9
  %23 = getelementptr inbounds [2 x i16], ptr %22, i64 0, i64 0
  %24 = load i16, ptr %23, align 8
  %25 = sext i16 %24 to i32
  %26 = call i32 @g723_enc_fmult(i32 noundef %20, i32 noundef %25)
  %27 = add nsw i32 %14, %26
  ret i32 %27
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_step_size(ptr noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %3, align 8
  %7 = load ptr, ptr %3, align 8
  %8 = getelementptr inbounds %struct.g723_enc_state_t, ptr %7, i32 0, i32 4
  %9 = load i16, ptr %8, align 2
  %10 = sext i16 %9 to i32
  %11 = icmp sge i32 %10, 256
  br i1 %11, label %12, label %17

12:                                               ; preds = %1
  %13 = load ptr, ptr %3, align 8
  %14 = getelementptr inbounds %struct.g723_enc_state_t, ptr %13, i32 0, i32 1
  %15 = load i16, ptr %14, align 8
  %16 = sext i16 %15 to i32
  store i32 %16, ptr %2, align 4
  br label %57

17:                                               ; preds = %1
  %18 = load ptr, ptr %3, align 8
  %19 = getelementptr inbounds %struct.g723_enc_state_t, ptr %18, i32 0, i32 0
  %20 = load i64, ptr %19, align 8
  %21 = ashr i64 %20, 6
  %22 = trunc i64 %21 to i32
  store i32 %22, ptr %4, align 4
  %23 = load ptr, ptr %3, align 8
  %24 = getelementptr inbounds %struct.g723_enc_state_t, ptr %23, i32 0, i32 1
  %25 = load i16, ptr %24, align 8
  %26 = sext i16 %25 to i32
  %27 = load i32, ptr %4, align 4
  %28 = sub nsw i32 %26, %27
  store i32 %28, ptr %5, align 4
  %29 = load ptr, ptr %3, align 8
  %30 = getelementptr inbounds %struct.g723_enc_state_t, ptr %29, i32 0, i32 4
  %31 = load i16, ptr %30, align 2
  %32 = sext i16 %31 to i32
  %33 = ashr i32 %32, 2
  store i32 %33, ptr %6, align 4
  %34 = load i32, ptr %5, align 4
  %35 = icmp sgt i32 %34, 0
  br i1 %35, label %36, label %43

36:                                               ; preds = %17
  %37 = load i32, ptr %5, align 4
  %38 = load i32, ptr %6, align 4
  %39 = mul nsw i32 %37, %38
  %40 = ashr i32 %39, 6
  %41 = load i32, ptr %4, align 4
  %42 = add nsw i32 %41, %40
  store i32 %42, ptr %4, align 4
  br label %55

43:                                               ; preds = %17
  %44 = load i32, ptr %5, align 4
  %45 = icmp slt i32 %44, 0
  br i1 %45, label %46, label %54

46:                                               ; preds = %43
  %47 = load i32, ptr %5, align 4
  %48 = load i32, ptr %6, align 4
  %49 = mul nsw i32 %47, %48
  %50 = add nsw i32 %49, 63
  %51 = ashr i32 %50, 6
  %52 = load i32, ptr %4, align 4
  %53 = add nsw i32 %52, %51
  store i32 %53, ptr %4, align 4
  br label %54

54:                                               ; preds = %46, %43
  br label %55

55:                                               ; preds = %54, %36
  %56 = load i32, ptr %4, align 4
  store i32 %56, ptr %2, align 4
  br label %57

57:                                               ; preds = %55, %12
  %58 = load i32, ptr %2, align 4
  ret i32 %58
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_quantize(i32 noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i16, align 2
  %11 = alloca i16, align 2
  %12 = alloca i16, align 2
  %13 = alloca i16, align 2
  %14 = alloca i16, align 2
  %15 = alloca i32, align 4
  store i32 %0, ptr %6, align 4
  store i32 %1, ptr %7, align 4
  store ptr %2, ptr %8, align 8
  store i32 %3, ptr %9, align 4
  %16 = load i32, ptr %6, align 4
  %17 = call i32 @g723_enc_abs(i32 noundef %16)
  %18 = trunc i32 %17 to i16
  store i16 %18, ptr %10, align 2
  %19 = load i16, ptr %10, align 2
  %20 = sext i16 %19 to i32
  %21 = ashr i32 %20, 1
  %22 = call i32 @g723_enc_quan(i32 noundef %21, ptr noundef @g723_enc_power2, i32 noundef 15)
  %23 = trunc i32 %22 to i16
  store i16 %23, ptr %11, align 2
  %24 = load i16, ptr %10, align 2
  %25 = sext i16 %24 to i32
  %26 = shl i32 %25, 7
  %27 = load i16, ptr %11, align 2
  %28 = sext i16 %27 to i32
  %29 = ashr i32 %26, %28
  %30 = and i32 %29, 127
  %31 = trunc i32 %30 to i16
  store i16 %31, ptr %12, align 2
  %32 = load i16, ptr %11, align 2
  %33 = sext i16 %32 to i32
  %34 = shl i32 %33, 7
  %35 = load i16, ptr %12, align 2
  %36 = sext i16 %35 to i32
  %37 = add nsw i32 %34, %36
  %38 = trunc i32 %37 to i16
  store i16 %38, ptr %13, align 2
  %39 = load i16, ptr %13, align 2
  %40 = sext i16 %39 to i32
  %41 = load i32, ptr %7, align 4
  %42 = ashr i32 %41, 2
  %43 = sub nsw i32 %40, %42
  %44 = trunc i32 %43 to i16
  store i16 %44, ptr %14, align 2
  %45 = load i16, ptr %14, align 2
  %46 = sext i16 %45 to i32
  %47 = load ptr, ptr %8, align 8
  %48 = load i32, ptr %9, align 4
  %49 = call i32 @g723_enc_quan(i32 noundef %46, ptr noundef %47, i32 noundef %48)
  store i32 %49, ptr %15, align 4
  %50 = load i32, ptr %6, align 4
  %51 = icmp slt i32 %50, 0
  br i1 %51, label %52, label %58

52:                                               ; preds = %4
  %53 = load i32, ptr %9, align 4
  %54 = shl i32 %53, 1
  %55 = add nsw i32 %54, 1
  %56 = load i32, ptr %15, align 4
  %57 = sub nsw i32 %55, %56
  store i32 %57, ptr %5, align 4
  br label %67

58:                                               ; preds = %4
  %59 = load i32, ptr %15, align 4
  %60 = icmp eq i32 %59, 0
  br i1 %60, label %61, label %65

61:                                               ; preds = %58
  %62 = load i32, ptr %9, align 4
  %63 = shl i32 %62, 1
  %64 = add nsw i32 %63, 1
  store i32 %64, ptr %5, align 4
  br label %67

65:                                               ; preds = %58
  %66 = load i32, ptr %15, align 4
  store i32 %66, ptr %5, align 4
  br label %67

67:                                               ; preds = %65, %61, %52
  %68 = load i32, ptr %5, align 4
  ret i32 %68
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_reconstruct(i32 noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i16, align 2
  %9 = alloca i16, align 2
  %10 = alloca i16, align 2
  %11 = alloca i16, align 2
  store i32 %0, ptr %5, align 4
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  %12 = load i32, ptr %6, align 4
  %13 = load i32, ptr %7, align 4
  %14 = ashr i32 %13, 2
  %15 = add nsw i32 %12, %14
  %16 = trunc i32 %15 to i16
  store i16 %16, ptr %8, align 2
  %17 = load i16, ptr %8, align 2
  %18 = sext i16 %17 to i32
  %19 = icmp slt i32 %18, 0
  br i1 %19, label %20, label %25

20:                                               ; preds = %3
  %21 = load i32, ptr %5, align 4
  %22 = icmp ne i32 %21, 0
  %23 = zext i1 %22 to i64
  %24 = select i1 %22, i32 -32768, i32 0
  store i32 %24, ptr %4, align 4
  br label %55

25:                                               ; preds = %3
  %26 = load i16, ptr %8, align 2
  %27 = sext i16 %26 to i32
  %28 = ashr i32 %27, 7
  %29 = and i32 %28, 15
  %30 = trunc i32 %29 to i16
  store i16 %30, ptr %9, align 2
  %31 = load i16, ptr %8, align 2
  %32 = sext i16 %31 to i32
  %33 = and i32 %32, 127
  %34 = add nsw i32 128, %33
  %35 = trunc i32 %34 to i16
  store i16 %35, ptr %10, align 2
  %36 = load i16, ptr %10, align 2
  %37 = sext i16 %36 to i32
  %38 = shl i32 %37, 7
  %39 = load i16, ptr %9, align 2
  %40 = sext i16 %39 to i32
  %41 = sub nsw i32 14, %40
  %42 = ashr i32 %38, %41
  %43 = trunc i32 %42 to i16
  store i16 %43, ptr %11, align 2
  %44 = load i32, ptr %5, align 4
  %45 = icmp ne i32 %44, 0
  br i1 %45, label %46, label %50

46:                                               ; preds = %25
  %47 = load i16, ptr %11, align 2
  %48 = sext i16 %47 to i32
  %49 = sub nsw i32 %48, 32768
  br label %53

50:                                               ; preds = %25
  %51 = load i16, ptr %11, align 2
  %52 = sext i16 %51 to i32
  br label %53

53:                                               ; preds = %50, %46
  %54 = phi i32 [ %49, %46 ], [ %52, %50 ]
  store i32 %54, ptr %4, align 4
  br label %55

55:                                               ; preds = %53, %20
  %56 = load i32, ptr %4, align 4
  ret i32 %56
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @g723_enc_update(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3, i32 noundef %4, i32 noundef %5, i32 noundef %6, ptr noundef %7) #0 {
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca ptr, align 8
  %17 = alloca i32, align 4
  %18 = alloca i16, align 2
  %19 = alloca i16, align 2
  %20 = alloca i16, align 2
  %21 = alloca i16, align 2
  %22 = alloca i16, align 2
  %23 = alloca i16, align 2
  %24 = alloca i8, align 1
  %25 = alloca i16, align 2
  %26 = alloca i16, align 2
  %27 = alloca i16, align 2
  %28 = alloca i16, align 2
  %29 = alloca i16, align 2
  %30 = alloca i16, align 2
  store i32 %0, ptr %9, align 4
  store i32 %1, ptr %10, align 4
  store i32 %2, ptr %11, align 4
  store i32 %3, ptr %12, align 4
  store i32 %4, ptr %13, align 4
  store i32 %5, ptr %14, align 4
  store i32 %6, ptr %15, align 4
  store ptr %7, ptr %16, align 8
  %31 = load i32, ptr %15, align 4
  %32 = icmp slt i32 %31, 0
  %33 = zext i1 %32 to i64
  %34 = select i1 %32, i32 1, i32 0
  %35 = trunc i32 %34 to i16
  store i16 %35, ptr %30, align 2
  %36 = load i32, ptr %13, align 4
  %37 = and i32 %36, 32767
  %38 = trunc i32 %37 to i16
  store i16 %38, ptr %18, align 2
  %39 = load ptr, ptr %16, align 8
  %40 = getelementptr inbounds %struct.g723_enc_state_t, ptr %39, i32 0, i32 0
  %41 = load i64, ptr %40, align 8
  %42 = ashr i64 %41, 15
  %43 = trunc i64 %42 to i16
  store i16 %43, ptr %25, align 2
  %44 = load ptr, ptr %16, align 8
  %45 = getelementptr inbounds %struct.g723_enc_state_t, ptr %44, i32 0, i32 0
  %46 = load i64, ptr %45, align 8
  %47 = ashr i64 %46, 10
  %48 = and i64 %47, 31
  %49 = trunc i64 %48 to i16
  store i16 %49, ptr %28, align 2
  %50 = load i16, ptr %28, align 2
  %51 = sext i16 %50 to i32
  %52 = add nsw i32 32, %51
  %53 = load i16, ptr %25, align 2
  %54 = sext i16 %53 to i32
  %55 = shl i32 %52, %54
  %56 = trunc i32 %55 to i16
  store i16 %56, ptr %29, align 2
  %57 = load i16, ptr %25, align 2
  %58 = sext i16 %57 to i32
  %59 = icmp sgt i32 %58, 9
  br i1 %59, label %60, label %61

60:                                               ; preds = %8
  br label %64

61:                                               ; preds = %8
  %62 = load i16, ptr %29, align 2
  %63 = sext i16 %62 to i32
  br label %64

64:                                               ; preds = %61, %60
  %65 = phi i32 [ 31744, %60 ], [ %63, %61 ]
  %66 = trunc i32 %65 to i16
  store i16 %66, ptr %26, align 2
  %67 = load i16, ptr %26, align 2
  %68 = sext i16 %67 to i32
  %69 = load i16, ptr %26, align 2
  %70 = sext i16 %69 to i32
  %71 = ashr i32 %70, 1
  %72 = add nsw i32 %68, %71
  %73 = ashr i32 %72, 1
  %74 = trunc i32 %73 to i16
  store i16 %74, ptr %27, align 2
  %75 = load ptr, ptr %16, align 8
  %76 = getelementptr inbounds %struct.g723_enc_state_t, ptr %75, i32 0, i32 10
  %77 = load i8, ptr %76, align 4
  %78 = sext i8 %77 to i32
  %79 = icmp eq i32 %78, 0
  br i1 %79, label %80, label %81

80:                                               ; preds = %64
  store i8 0, ptr %24, align 1
  br label %90

81:                                               ; preds = %64
  %82 = load i16, ptr %18, align 2
  %83 = sext i16 %82 to i32
  %84 = load i16, ptr %27, align 2
  %85 = sext i16 %84 to i32
  %86 = icmp sle i32 %83, %85
  br i1 %86, label %87, label %88

87:                                               ; preds = %81
  store i8 0, ptr %24, align 1
  br label %89

88:                                               ; preds = %81
  store i8 1, ptr %24, align 1
  br label %89

89:                                               ; preds = %88, %87
  br label %90

90:                                               ; preds = %89, %80
  %91 = load i32, ptr %10, align 4
  %92 = load i32, ptr %11, align 4
  %93 = load i32, ptr %10, align 4
  %94 = sub nsw i32 %92, %93
  %95 = ashr i32 %94, 5
  %96 = add nsw i32 %91, %95
  %97 = trunc i32 %96 to i16
  %98 = load ptr, ptr %16, align 8
  %99 = getelementptr inbounds %struct.g723_enc_state_t, ptr %98, i32 0, i32 1
  store i16 %97, ptr %99, align 8
  %100 = load ptr, ptr %16, align 8
  %101 = getelementptr inbounds %struct.g723_enc_state_t, ptr %100, i32 0, i32 1
  %102 = load i16, ptr %101, align 8
  %103 = sext i16 %102 to i32
  %104 = icmp slt i32 %103, 544
  br i1 %104, label %105, label %108

105:                                              ; preds = %90
  %106 = load ptr, ptr %16, align 8
  %107 = getelementptr inbounds %struct.g723_enc_state_t, ptr %106, i32 0, i32 1
  store i16 544, ptr %107, align 8
  br label %118

108:                                              ; preds = %90
  %109 = load ptr, ptr %16, align 8
  %110 = getelementptr inbounds %struct.g723_enc_state_t, ptr %109, i32 0, i32 1
  %111 = load i16, ptr %110, align 8
  %112 = sext i16 %111 to i32
  %113 = icmp sgt i32 %112, 5120
  br i1 %113, label %114, label %117

114:                                              ; preds = %108
  %115 = load ptr, ptr %16, align 8
  %116 = getelementptr inbounds %struct.g723_enc_state_t, ptr %115, i32 0, i32 1
  store i16 5120, ptr %116, align 8
  br label %117

117:                                              ; preds = %114, %108
  br label %118

118:                                              ; preds = %117, %105
  %119 = load ptr, ptr %16, align 8
  %120 = getelementptr inbounds %struct.g723_enc_state_t, ptr %119, i32 0, i32 1
  %121 = load i16, ptr %120, align 8
  %122 = sext i16 %121 to i64
  %123 = load ptr, ptr %16, align 8
  %124 = getelementptr inbounds %struct.g723_enc_state_t, ptr %123, i32 0, i32 0
  %125 = load i64, ptr %124, align 8
  %126 = sub nsw i64 0, %125
  %127 = ashr i64 %126, 6
  %128 = add nsw i64 %122, %127
  %129 = load ptr, ptr %16, align 8
  %130 = getelementptr inbounds %struct.g723_enc_state_t, ptr %129, i32 0, i32 0
  %131 = load i64, ptr %130, align 8
  %132 = add nsw i64 %131, %128
  store i64 %132, ptr %130, align 8
  %133 = load i8, ptr %24, align 1
  %134 = sext i8 %133 to i32
  %135 = icmp eq i32 %134, 1
  br i1 %135, label %136, label %161

136:                                              ; preds = %118
  %137 = load ptr, ptr %16, align 8
  %138 = getelementptr inbounds %struct.g723_enc_state_t, ptr %137, i32 0, i32 5
  %139 = getelementptr inbounds [2 x i16], ptr %138, i64 0, i64 0
  store i16 0, ptr %139, align 8
  %140 = load ptr, ptr %16, align 8
  %141 = getelementptr inbounds %struct.g723_enc_state_t, ptr %140, i32 0, i32 5
  %142 = getelementptr inbounds [2 x i16], ptr %141, i64 0, i64 1
  store i16 0, ptr %142, align 2
  %143 = load ptr, ptr %16, align 8
  %144 = getelementptr inbounds %struct.g723_enc_state_t, ptr %143, i32 0, i32 6
  %145 = getelementptr inbounds [6 x i16], ptr %144, i64 0, i64 0
  store i16 0, ptr %145, align 4
  %146 = load ptr, ptr %16, align 8
  %147 = getelementptr inbounds %struct.g723_enc_state_t, ptr %146, i32 0, i32 6
  %148 = getelementptr inbounds [6 x i16], ptr %147, i64 0, i64 1
  store i16 0, ptr %148, align 2
  %149 = load ptr, ptr %16, align 8
  %150 = getelementptr inbounds %struct.g723_enc_state_t, ptr %149, i32 0, i32 6
  %151 = getelementptr inbounds [6 x i16], ptr %150, i64 0, i64 2
  store i16 0, ptr %151, align 4
  %152 = load ptr, ptr %16, align 8
  %153 = getelementptr inbounds %struct.g723_enc_state_t, ptr %152, i32 0, i32 6
  %154 = getelementptr inbounds [6 x i16], ptr %153, i64 0, i64 3
  store i16 0, ptr %154, align 2
  %155 = load ptr, ptr %16, align 8
  %156 = getelementptr inbounds %struct.g723_enc_state_t, ptr %155, i32 0, i32 6
  %157 = getelementptr inbounds [6 x i16], ptr %156, i64 0, i64 4
  store i16 0, ptr %157, align 4
  %158 = load ptr, ptr %16, align 8
  %159 = getelementptr inbounds %struct.g723_enc_state_t, ptr %158, i32 0, i32 6
  %160 = getelementptr inbounds [6 x i16], ptr %159, i64 0, i64 5
  store i16 0, ptr %160, align 2
  br label %439

161:                                              ; preds = %118
  %162 = load i16, ptr %30, align 2
  %163 = sext i16 %162 to i32
  %164 = load ptr, ptr %16, align 8
  %165 = getelementptr inbounds %struct.g723_enc_state_t, ptr %164, i32 0, i32 7
  %166 = getelementptr inbounds [2 x i16], ptr %165, i64 0, i64 0
  %167 = load i16, ptr %166, align 8
  %168 = sext i16 %167 to i32
  %169 = xor i32 %163, %168
  %170 = trunc i32 %169 to i16
  store i16 %170, ptr %22, align 2
  %171 = load ptr, ptr %16, align 8
  %172 = getelementptr inbounds %struct.g723_enc_state_t, ptr %171, i32 0, i32 5
  %173 = getelementptr inbounds [2 x i16], ptr %172, i64 0, i64 1
  %174 = load i16, ptr %173, align 2
  %175 = sext i16 %174 to i32
  %176 = load ptr, ptr %16, align 8
  %177 = getelementptr inbounds %struct.g723_enc_state_t, ptr %176, i32 0, i32 5
  %178 = getelementptr inbounds [2 x i16], ptr %177, i64 0, i64 1
  %179 = load i16, ptr %178, align 2
  %180 = sext i16 %179 to i32
  %181 = ashr i32 %180, 7
  %182 = sub nsw i32 %175, %181
  %183 = trunc i32 %182 to i16
  store i16 %183, ptr %20, align 2
  %184 = load i32, ptr %15, align 4
  %185 = icmp ne i32 %184, 0
  br i1 %185, label %186, label %277

186:                                              ; preds = %161
  %187 = load i16, ptr %22, align 2
  %188 = sext i16 %187 to i32
  %189 = icmp ne i32 %188, 0
  br i1 %189, label %190, label %196

190:                                              ; preds = %186
  %191 = load ptr, ptr %16, align 8
  %192 = getelementptr inbounds %struct.g723_enc_state_t, ptr %191, i32 0, i32 5
  %193 = getelementptr inbounds [2 x i16], ptr %192, i64 0, i64 0
  %194 = load i16, ptr %193, align 8
  %195 = sext i16 %194 to i32
  br label %203

196:                                              ; preds = %186
  %197 = load ptr, ptr %16, align 8
  %198 = getelementptr inbounds %struct.g723_enc_state_t, ptr %197, i32 0, i32 5
  %199 = getelementptr inbounds [2 x i16], ptr %198, i64 0, i64 0
  %200 = load i16, ptr %199, align 8
  %201 = sext i16 %200 to i32
  %202 = sub nsw i32 0, %201
  br label %203

203:                                              ; preds = %196, %190
  %204 = phi i32 [ %195, %190 ], [ %202, %196 ]
  %205 = trunc i32 %204 to i16
  store i16 %205, ptr %23, align 2
  %206 = load i16, ptr %23, align 2
  %207 = sext i16 %206 to i32
  %208 = icmp slt i32 %207, -8191
  br i1 %208, label %209, label %214

209:                                              ; preds = %203
  %210 = load i16, ptr %20, align 2
  %211 = sext i16 %210 to i32
  %212 = sub nsw i32 %211, 256
  %213 = trunc i32 %212 to i16
  store i16 %213, ptr %20, align 2
  br label %232

214:                                              ; preds = %203
  %215 = load i16, ptr %23, align 2
  %216 = sext i16 %215 to i32
  %217 = icmp sgt i32 %216, 8191
  br i1 %217, label %218, label %223

218:                                              ; preds = %214
  %219 = load i16, ptr %20, align 2
  %220 = sext i16 %219 to i32
  %221 = add nsw i32 %220, 255
  %222 = trunc i32 %221 to i16
  store i16 %222, ptr %20, align 2
  br label %231

223:                                              ; preds = %214
  %224 = load i16, ptr %23, align 2
  %225 = sext i16 %224 to i32
  %226 = ashr i32 %225, 5
  %227 = load i16, ptr %20, align 2
  %228 = sext i16 %227 to i32
  %229 = add nsw i32 %228, %226
  %230 = trunc i32 %229 to i16
  store i16 %230, ptr %20, align 2
  br label %231

231:                                              ; preds = %223, %218
  br label %232

232:                                              ; preds = %231, %209
  %233 = load i16, ptr %30, align 2
  %234 = sext i16 %233 to i32
  %235 = load ptr, ptr %16, align 8
  %236 = getelementptr inbounds %struct.g723_enc_state_t, ptr %235, i32 0, i32 7
  %237 = getelementptr inbounds [2 x i16], ptr %236, i64 0, i64 1
  %238 = load i16, ptr %237, align 2
  %239 = sext i16 %238 to i32
  %240 = xor i32 %234, %239
  %241 = icmp ne i32 %240, 0
  br i1 %241, label %242, label %259

242:                                              ; preds = %232
  %243 = load i16, ptr %20, align 2
  %244 = sext i16 %243 to i32
  %245 = icmp sle i32 %244, -12160
  br i1 %245, label %246, label %247

246:                                              ; preds = %242
  store i16 -12288, ptr %20, align 2
  br label %258

247:                                              ; preds = %242
  %248 = load i16, ptr %20, align 2
  %249 = sext i16 %248 to i32
  %250 = icmp sge i32 %249, 12416
  br i1 %250, label %251, label %252

251:                                              ; preds = %247
  store i16 12288, ptr %20, align 2
  br label %257

252:                                              ; preds = %247
  %253 = load i16, ptr %20, align 2
  %254 = sext i16 %253 to i32
  %255 = sub nsw i32 %254, 128
  %256 = trunc i32 %255 to i16
  store i16 %256, ptr %20, align 2
  br label %257

257:                                              ; preds = %252, %251
  br label %258

258:                                              ; preds = %257, %246
  br label %276

259:                                              ; preds = %232
  %260 = load i16, ptr %20, align 2
  %261 = sext i16 %260 to i32
  %262 = icmp sle i32 %261, -12416
  br i1 %262, label %263, label %264

263:                                              ; preds = %259
  store i16 -12288, ptr %20, align 2
  br label %275

264:                                              ; preds = %259
  %265 = load i16, ptr %20, align 2
  %266 = sext i16 %265 to i32
  %267 = icmp sge i32 %266, 12160
  br i1 %267, label %268, label %269

268:                                              ; preds = %264
  store i16 12288, ptr %20, align 2
  br label %274

269:                                              ; preds = %264
  %270 = load i16, ptr %20, align 2
  %271 = sext i16 %270 to i32
  %272 = add nsw i32 %271, 128
  %273 = trunc i32 %272 to i16
  store i16 %273, ptr %20, align 2
  br label %274

274:                                              ; preds = %269, %268
  br label %275

275:                                              ; preds = %274, %263
  br label %276

276:                                              ; preds = %275, %258
  br label %277

277:                                              ; preds = %276, %161
  %278 = load i16, ptr %20, align 2
  %279 = load ptr, ptr %16, align 8
  %280 = getelementptr inbounds %struct.g723_enc_state_t, ptr %279, i32 0, i32 5
  %281 = getelementptr inbounds [2 x i16], ptr %280, i64 0, i64 1
  store i16 %278, ptr %281, align 2
  %282 = load ptr, ptr %16, align 8
  %283 = getelementptr inbounds %struct.g723_enc_state_t, ptr %282, i32 0, i32 5
  %284 = getelementptr inbounds [2 x i16], ptr %283, i64 0, i64 0
  %285 = load i16, ptr %284, align 8
  %286 = sext i16 %285 to i32
  %287 = ashr i32 %286, 8
  %288 = load ptr, ptr %16, align 8
  %289 = getelementptr inbounds %struct.g723_enc_state_t, ptr %288, i32 0, i32 5
  %290 = getelementptr inbounds [2 x i16], ptr %289, i64 0, i64 0
  %291 = load i16, ptr %290, align 8
  %292 = sext i16 %291 to i32
  %293 = sub nsw i32 %292, %287
  %294 = trunc i32 %293 to i16
  store i16 %294, ptr %290, align 8
  %295 = load i32, ptr %15, align 4
  %296 = icmp ne i32 %295, 0
  br i1 %296, label %297, label %318

297:                                              ; preds = %277
  %298 = load i16, ptr %22, align 2
  %299 = sext i16 %298 to i32
  %300 = icmp eq i32 %299, 0
  br i1 %300, label %301, label %309

301:                                              ; preds = %297
  %302 = load ptr, ptr %16, align 8
  %303 = getelementptr inbounds %struct.g723_enc_state_t, ptr %302, i32 0, i32 5
  %304 = getelementptr inbounds [2 x i16], ptr %303, i64 0, i64 0
  %305 = load i16, ptr %304, align 8
  %306 = sext i16 %305 to i32
  %307 = add nsw i32 %306, 192
  %308 = trunc i32 %307 to i16
  store i16 %308, ptr %304, align 8
  br label %317

309:                                              ; preds = %297
  %310 = load ptr, ptr %16, align 8
  %311 = getelementptr inbounds %struct.g723_enc_state_t, ptr %310, i32 0, i32 5
  %312 = getelementptr inbounds [2 x i16], ptr %311, i64 0, i64 0
  %313 = load i16, ptr %312, align 8
  %314 = sext i16 %313 to i32
  %315 = sub nsw i32 %314, 192
  %316 = trunc i32 %315 to i16
  store i16 %316, ptr %312, align 8
  br label %317

317:                                              ; preds = %309, %301
  br label %318

318:                                              ; preds = %317, %277
  %319 = load i16, ptr %20, align 2
  %320 = sext i16 %319 to i32
  %321 = sub nsw i32 15360, %320
  %322 = trunc i32 %321 to i16
  store i16 %322, ptr %21, align 2
  %323 = load ptr, ptr %16, align 8
  %324 = getelementptr inbounds %struct.g723_enc_state_t, ptr %323, i32 0, i32 5
  %325 = getelementptr inbounds [2 x i16], ptr %324, i64 0, i64 0
  %326 = load i16, ptr %325, align 8
  %327 = sext i16 %326 to i32
  %328 = load i16, ptr %21, align 2
  %329 = sext i16 %328 to i32
  %330 = sub nsw i32 0, %329
  %331 = icmp slt i32 %327, %330
  br i1 %331, label %332, label %340

332:                                              ; preds = %318
  %333 = load i16, ptr %21, align 2
  %334 = sext i16 %333 to i32
  %335 = sub nsw i32 0, %334
  %336 = trunc i32 %335 to i16
  %337 = load ptr, ptr %16, align 8
  %338 = getelementptr inbounds %struct.g723_enc_state_t, ptr %337, i32 0, i32 5
  %339 = getelementptr inbounds [2 x i16], ptr %338, i64 0, i64 0
  store i16 %336, ptr %339, align 8
  br label %355

340:                                              ; preds = %318
  %341 = load ptr, ptr %16, align 8
  %342 = getelementptr inbounds %struct.g723_enc_state_t, ptr %341, i32 0, i32 5
  %343 = getelementptr inbounds [2 x i16], ptr %342, i64 0, i64 0
  %344 = load i16, ptr %343, align 8
  %345 = sext i16 %344 to i32
  %346 = load i16, ptr %21, align 2
  %347 = sext i16 %346 to i32
  %348 = icmp sgt i32 %345, %347
  br i1 %348, label %349, label %354

349:                                              ; preds = %340
  %350 = load i16, ptr %21, align 2
  %351 = load ptr, ptr %16, align 8
  %352 = getelementptr inbounds %struct.g723_enc_state_t, ptr %351, i32 0, i32 5
  %353 = getelementptr inbounds [2 x i16], ptr %352, i64 0, i64 0
  store i16 %350, ptr %353, align 8
  br label %354

354:                                              ; preds = %349, %340
  br label %355

355:                                              ; preds = %354, %332
  store i32 0, ptr %17, align 4
  br label %356

356:                                              ; preds = %435, %355
  %357 = load i32, ptr %17, align 4
  %358 = icmp slt i32 %357, 6
  br i1 %358, label %359, label %438

359:                                              ; preds = %356
  %360 = load i32, ptr %9, align 4
  %361 = icmp eq i32 %360, 5
  br i1 %361, label %362, label %380

362:                                              ; preds = %359
  %363 = load ptr, ptr %16, align 8
  %364 = getelementptr inbounds %struct.g723_enc_state_t, ptr %363, i32 0, i32 6
  %365 = load i32, ptr %17, align 4
  %366 = sext i32 %365 to i64
  %367 = getelementptr inbounds [6 x i16], ptr %364, i64 0, i64 %366
  %368 = load i16, ptr %367, align 2
  %369 = sext i16 %368 to i32
  %370 = ashr i32 %369, 9
  %371 = load ptr, ptr %16, align 8
  %372 = getelementptr inbounds %struct.g723_enc_state_t, ptr %371, i32 0, i32 6
  %373 = load i32, ptr %17, align 4
  %374 = sext i32 %373 to i64
  %375 = getelementptr inbounds [6 x i16], ptr %372, i64 0, i64 %374
  %376 = load i16, ptr %375, align 2
  %377 = sext i16 %376 to i32
  %378 = sub nsw i32 %377, %370
  %379 = trunc i32 %378 to i16
  store i16 %379, ptr %375, align 2
  br label %398

380:                                              ; preds = %359
  %381 = load ptr, ptr %16, align 8
  %382 = getelementptr inbounds %struct.g723_enc_state_t, ptr %381, i32 0, i32 6
  %383 = load i32, ptr %17, align 4
  %384 = sext i32 %383 to i64
  %385 = getelementptr inbounds [6 x i16], ptr %382, i64 0, i64 %384
  %386 = load i16, ptr %385, align 2
  %387 = sext i16 %386 to i32
  %388 = ashr i32 %387, 8
  %389 = load ptr, ptr %16, align 8
  %390 = getelementptr inbounds %struct.g723_enc_state_t, ptr %389, i32 0, i32 6
  %391 = load i32, ptr %17, align 4
  %392 = sext i32 %391 to i64
  %393 = getelementptr inbounds [6 x i16], ptr %390, i64 0, i64 %392
  %394 = load i16, ptr %393, align 2
  %395 = sext i16 %394 to i32
  %396 = sub nsw i32 %395, %388
  %397 = trunc i32 %396 to i16
  store i16 %397, ptr %393, align 2
  br label %398

398:                                              ; preds = %380, %362
  %399 = load i32, ptr %13, align 4
  %400 = and i32 %399, 32767
  %401 = icmp ne i32 %400, 0
  br i1 %401, label %402, label %434

402:                                              ; preds = %398
  %403 = load i32, ptr %13, align 4
  %404 = load ptr, ptr %16, align 8
  %405 = getelementptr inbounds %struct.g723_enc_state_t, ptr %404, i32 0, i32 8
  %406 = load i32, ptr %17, align 4
  %407 = sext i32 %406 to i64
  %408 = getelementptr inbounds [6 x i16], ptr %405, i64 0, i64 %407
  %409 = load i16, ptr %408, align 2
  %410 = sext i16 %409 to i32
  %411 = xor i32 %403, %410
  %412 = icmp sge i32 %411, 0
  br i1 %412, label %413, label %423

413:                                              ; preds = %402
  %414 = load ptr, ptr %16, align 8
  %415 = getelementptr inbounds %struct.g723_enc_state_t, ptr %414, i32 0, i32 6
  %416 = load i32, ptr %17, align 4
  %417 = sext i32 %416 to i64
  %418 = getelementptr inbounds [6 x i16], ptr %415, i64 0, i64 %417
  %419 = load i16, ptr %418, align 2
  %420 = sext i16 %419 to i32
  %421 = add nsw i32 %420, 128
  %422 = trunc i32 %421 to i16
  store i16 %422, ptr %418, align 2
  br label %433

423:                                              ; preds = %402
  %424 = load ptr, ptr %16, align 8
  %425 = getelementptr inbounds %struct.g723_enc_state_t, ptr %424, i32 0, i32 6
  %426 = load i32, ptr %17, align 4
  %427 = sext i32 %426 to i64
  %428 = getelementptr inbounds [6 x i16], ptr %425, i64 0, i64 %427
  %429 = load i16, ptr %428, align 2
  %430 = sext i16 %429 to i32
  %431 = sub nsw i32 %430, 128
  %432 = trunc i32 %431 to i16
  store i16 %432, ptr %428, align 2
  br label %433

433:                                              ; preds = %423, %413
  br label %434

434:                                              ; preds = %433, %398
  br label %435

435:                                              ; preds = %434
  %436 = load i32, ptr %17, align 4
  %437 = add nsw i32 %436, 1
  store i32 %437, ptr %17, align 4
  br label %356, !llvm.loop !9

438:                                              ; preds = %356
  br label %439

439:                                              ; preds = %438, %136
  store i32 5, ptr %17, align 4
  br label %440

440:                                              ; preds = %456, %439
  %441 = load i32, ptr %17, align 4
  %442 = icmp sgt i32 %441, 0
  br i1 %442, label %443, label %459

443:                                              ; preds = %440
  %444 = load ptr, ptr %16, align 8
  %445 = getelementptr inbounds %struct.g723_enc_state_t, ptr %444, i32 0, i32 8
  %446 = load i32, ptr %17, align 4
  %447 = sub nsw i32 %446, 1
  %448 = sext i32 %447 to i64
  %449 = getelementptr inbounds [6 x i16], ptr %445, i64 0, i64 %448
  %450 = load i16, ptr %449, align 2
  %451 = load ptr, ptr %16, align 8
  %452 = getelementptr inbounds %struct.g723_enc_state_t, ptr %451, i32 0, i32 8
  %453 = load i32, ptr %17, align 4
  %454 = sext i32 %453 to i64
  %455 = getelementptr inbounds [6 x i16], ptr %452, i64 0, i64 %454
  store i16 %450, ptr %455, align 2
  br label %456

456:                                              ; preds = %443
  %457 = load i32, ptr %17, align 4
  %458 = add nsw i32 %457, -1
  store i32 %458, ptr %17, align 4
  br label %440, !llvm.loop !10

459:                                              ; preds = %440
  %460 = load i16, ptr %18, align 2
  %461 = sext i16 %460 to i32
  %462 = icmp eq i32 %461, 0
  br i1 %462, label %463, label %472

463:                                              ; preds = %459
  %464 = load i32, ptr %13, align 4
  %465 = icmp sge i32 %464, 0
  %466 = zext i1 %465 to i64
  %467 = select i1 %465, i32 32, i32 64544
  %468 = trunc i32 %467 to i16
  %469 = load ptr, ptr %16, align 8
  %470 = getelementptr inbounds %struct.g723_enc_state_t, ptr %469, i32 0, i32 8
  %471 = getelementptr inbounds [6 x i16], ptr %470, i64 0, i64 0
  store i16 %468, ptr %471, align 4
  br label %508

472:                                              ; preds = %459
  %473 = load i16, ptr %18, align 2
  %474 = sext i16 %473 to i32
  %475 = call i32 @g723_enc_quan(i32 noundef %474, ptr noundef @g723_enc_power2, i32 noundef 15)
  %476 = trunc i32 %475 to i16
  store i16 %476, ptr %19, align 2
  %477 = load i32, ptr %13, align 4
  %478 = icmp sge i32 %477, 0
  br i1 %478, label %479, label %490

479:                                              ; preds = %472
  %480 = load i16, ptr %19, align 2
  %481 = sext i16 %480 to i32
  %482 = shl i32 %481, 6
  %483 = load i16, ptr %18, align 2
  %484 = sext i16 %483 to i32
  %485 = shl i32 %484, 6
  %486 = load i16, ptr %19, align 2
  %487 = sext i16 %486 to i32
  %488 = ashr i32 %485, %487
  %489 = add nsw i32 %482, %488
  br label %502

490:                                              ; preds = %472
  %491 = load i16, ptr %19, align 2
  %492 = sext i16 %491 to i32
  %493 = shl i32 %492, 6
  %494 = load i16, ptr %18, align 2
  %495 = sext i16 %494 to i32
  %496 = shl i32 %495, 6
  %497 = load i16, ptr %19, align 2
  %498 = sext i16 %497 to i32
  %499 = ashr i32 %496, %498
  %500 = add nsw i32 %493, %499
  %501 = sub nsw i32 %500, 1024
  br label %502

502:                                              ; preds = %490, %479
  %503 = phi i32 [ %489, %479 ], [ %501, %490 ]
  %504 = trunc i32 %503 to i16
  %505 = load ptr, ptr %16, align 8
  %506 = getelementptr inbounds %struct.g723_enc_state_t, ptr %505, i32 0, i32 8
  %507 = getelementptr inbounds [6 x i16], ptr %506, i64 0, i64 0
  store i16 %504, ptr %507, align 4
  br label %508

508:                                              ; preds = %502, %463
  %509 = load ptr, ptr %16, align 8
  %510 = getelementptr inbounds %struct.g723_enc_state_t, ptr %509, i32 0, i32 9
  %511 = getelementptr inbounds [2 x i16], ptr %510, i64 0, i64 0
  %512 = load i16, ptr %511, align 8
  %513 = load ptr, ptr %16, align 8
  %514 = getelementptr inbounds %struct.g723_enc_state_t, ptr %513, i32 0, i32 9
  %515 = getelementptr inbounds [2 x i16], ptr %514, i64 0, i64 1
  store i16 %512, ptr %515, align 2
  %516 = load i32, ptr %14, align 4
  %517 = icmp eq i32 %516, 0
  br i1 %517, label %518, label %522

518:                                              ; preds = %508
  %519 = load ptr, ptr %16, align 8
  %520 = getelementptr inbounds %struct.g723_enc_state_t, ptr %519, i32 0, i32 9
  %521 = getelementptr inbounds [2 x i16], ptr %520, i64 0, i64 0
  store i16 32, ptr %521, align 8
  br label %574

522:                                              ; preds = %508
  %523 = load i32, ptr %14, align 4
  %524 = icmp sgt i32 %523, 0
  br i1 %524, label %525, label %542

525:                                              ; preds = %522
  %526 = load i32, ptr %14, align 4
  %527 = call i32 @g723_enc_quan(i32 noundef %526, ptr noundef @g723_enc_power2, i32 noundef 15)
  %528 = trunc i32 %527 to i16
  store i16 %528, ptr %19, align 2
  %529 = load i16, ptr %19, align 2
  %530 = sext i16 %529 to i32
  %531 = shl i32 %530, 6
  %532 = load i32, ptr %14, align 4
  %533 = shl i32 %532, 6
  %534 = load i16, ptr %19, align 2
  %535 = sext i16 %534 to i32
  %536 = ashr i32 %533, %535
  %537 = add nsw i32 %531, %536
  %538 = trunc i32 %537 to i16
  %539 = load ptr, ptr %16, align 8
  %540 = getelementptr inbounds %struct.g723_enc_state_t, ptr %539, i32 0, i32 9
  %541 = getelementptr inbounds [2 x i16], ptr %540, i64 0, i64 0
  store i16 %538, ptr %541, align 8
  br label %573

542:                                              ; preds = %522
  %543 = load i32, ptr %14, align 4
  %544 = icmp sgt i32 %543, -32768
  br i1 %544, label %545, label %568

545:                                              ; preds = %542
  %546 = load i32, ptr %14, align 4
  %547 = sub nsw i32 0, %546
  %548 = trunc i32 %547 to i16
  store i16 %548, ptr %18, align 2
  %549 = load i16, ptr %18, align 2
  %550 = sext i16 %549 to i32
  %551 = call i32 @g723_enc_quan(i32 noundef %550, ptr noundef @g723_enc_power2, i32 noundef 15)
  %552 = trunc i32 %551 to i16
  store i16 %552, ptr %19, align 2
  %553 = load i16, ptr %19, align 2
  %554 = sext i16 %553 to i32
  %555 = shl i32 %554, 6
  %556 = load i16, ptr %18, align 2
  %557 = sext i16 %556 to i32
  %558 = shl i32 %557, 6
  %559 = load i16, ptr %19, align 2
  %560 = sext i16 %559 to i32
  %561 = ashr i32 %558, %560
  %562 = add nsw i32 %555, %561
  %563 = sub nsw i32 %562, 1024
  %564 = trunc i32 %563 to i16
  %565 = load ptr, ptr %16, align 8
  %566 = getelementptr inbounds %struct.g723_enc_state_t, ptr %565, i32 0, i32 9
  %567 = getelementptr inbounds [2 x i16], ptr %566, i64 0, i64 0
  store i16 %564, ptr %567, align 8
  br label %572

568:                                              ; preds = %542
  %569 = load ptr, ptr %16, align 8
  %570 = getelementptr inbounds %struct.g723_enc_state_t, ptr %569, i32 0, i32 9
  %571 = getelementptr inbounds [2 x i16], ptr %570, i64 0, i64 0
  store i16 -992, ptr %571, align 8
  br label %572

572:                                              ; preds = %568, %545
  br label %573

573:                                              ; preds = %572, %525
  br label %574

574:                                              ; preds = %573, %518
  %575 = load ptr, ptr %16, align 8
  %576 = getelementptr inbounds %struct.g723_enc_state_t, ptr %575, i32 0, i32 7
  %577 = getelementptr inbounds [2 x i16], ptr %576, i64 0, i64 0
  %578 = load i16, ptr %577, align 8
  %579 = load ptr, ptr %16, align 8
  %580 = getelementptr inbounds %struct.g723_enc_state_t, ptr %579, i32 0, i32 7
  %581 = getelementptr inbounds [2 x i16], ptr %580, i64 0, i64 1
  store i16 %578, ptr %581, align 2
  %582 = load i16, ptr %30, align 2
  %583 = load ptr, ptr %16, align 8
  %584 = getelementptr inbounds %struct.g723_enc_state_t, ptr %583, i32 0, i32 7
  %585 = getelementptr inbounds [2 x i16], ptr %584, i64 0, i64 0
  store i16 %582, ptr %585, align 8
  %586 = load i8, ptr %24, align 1
  %587 = sext i8 %586 to i32
  %588 = icmp eq i32 %587, 1
  br i1 %588, label %589, label %592

589:                                              ; preds = %574
  %590 = load ptr, ptr %16, align 8
  %591 = getelementptr inbounds %struct.g723_enc_state_t, ptr %590, i32 0, i32 10
  store i8 0, ptr %591, align 4
  br label %603

592:                                              ; preds = %574
  %593 = load i16, ptr %20, align 2
  %594 = sext i16 %593 to i32
  %595 = icmp slt i32 %594, -11776
  br i1 %595, label %596, label %599

596:                                              ; preds = %592
  %597 = load ptr, ptr %16, align 8
  %598 = getelementptr inbounds %struct.g723_enc_state_t, ptr %597, i32 0, i32 10
  store i8 1, ptr %598, align 4
  br label %602

599:                                              ; preds = %592
  %600 = load ptr, ptr %16, align 8
  %601 = getelementptr inbounds %struct.g723_enc_state_t, ptr %600, i32 0, i32 10
  store i8 0, ptr %601, align 4
  br label %602

602:                                              ; preds = %599, %596
  br label %603

603:                                              ; preds = %602, %589
  %604 = load i32, ptr %12, align 4
  %605 = load ptr, ptr %16, align 8
  %606 = getelementptr inbounds %struct.g723_enc_state_t, ptr %605, i32 0, i32 2
  %607 = load i16, ptr %606, align 2
  %608 = sext i16 %607 to i32
  %609 = sub nsw i32 %604, %608
  %610 = ashr i32 %609, 5
  %611 = load ptr, ptr %16, align 8
  %612 = getelementptr inbounds %struct.g723_enc_state_t, ptr %611, i32 0, i32 2
  %613 = load i16, ptr %612, align 2
  %614 = sext i16 %613 to i32
  %615 = add nsw i32 %614, %610
  %616 = trunc i32 %615 to i16
  store i16 %616, ptr %612, align 2
  %617 = load i32, ptr %12, align 4
  %618 = shl i32 %617, 2
  %619 = load ptr, ptr %16, align 8
  %620 = getelementptr inbounds %struct.g723_enc_state_t, ptr %619, i32 0, i32 3
  %621 = load i16, ptr %620, align 4
  %622 = sext i16 %621 to i32
  %623 = sub nsw i32 %618, %622
  %624 = ashr i32 %623, 7
  %625 = load ptr, ptr %16, align 8
  %626 = getelementptr inbounds %struct.g723_enc_state_t, ptr %625, i32 0, i32 3
  %627 = load i16, ptr %626, align 4
  %628 = sext i16 %627 to i32
  %629 = add nsw i32 %628, %624
  %630 = trunc i32 %629 to i16
  store i16 %630, ptr %626, align 4
  %631 = load i8, ptr %24, align 1
  %632 = sext i8 %631 to i32
  %633 = icmp eq i32 %632, 1
  br i1 %633, label %634, label %637

634:                                              ; preds = %603
  %635 = load ptr, ptr %16, align 8
  %636 = getelementptr inbounds %struct.g723_enc_state_t, ptr %635, i32 0, i32 4
  store i16 256, ptr %636, align 2
  br label %719

637:                                              ; preds = %603
  %638 = load i32, ptr %10, align 4
  %639 = icmp slt i32 %638, 1536
  br i1 %639, label %640, label %653

640:                                              ; preds = %637
  %641 = load ptr, ptr %16, align 8
  %642 = getelementptr inbounds %struct.g723_enc_state_t, ptr %641, i32 0, i32 4
  %643 = load i16, ptr %642, align 2
  %644 = sext i16 %643 to i32
  %645 = sub nsw i32 512, %644
  %646 = ashr i32 %645, 4
  %647 = load ptr, ptr %16, align 8
  %648 = getelementptr inbounds %struct.g723_enc_state_t, ptr %647, i32 0, i32 4
  %649 = load i16, ptr %648, align 2
  %650 = sext i16 %649 to i32
  %651 = add nsw i32 %650, %646
  %652 = trunc i32 %651 to i16
  store i16 %652, ptr %648, align 2
  br label %718

653:                                              ; preds = %637
  %654 = load ptr, ptr %16, align 8
  %655 = getelementptr inbounds %struct.g723_enc_state_t, ptr %654, i32 0, i32 10
  %656 = load i8, ptr %655, align 4
  %657 = sext i8 %656 to i32
  %658 = icmp eq i32 %657, 1
  br i1 %658, label %659, label %672

659:                                              ; preds = %653
  %660 = load ptr, ptr %16, align 8
  %661 = getelementptr inbounds %struct.g723_enc_state_t, ptr %660, i32 0, i32 4
  %662 = load i16, ptr %661, align 2
  %663 = sext i16 %662 to i32
  %664 = sub nsw i32 512, %663
  %665 = ashr i32 %664, 4
  %666 = load ptr, ptr %16, align 8
  %667 = getelementptr inbounds %struct.g723_enc_state_t, ptr %666, i32 0, i32 4
  %668 = load i16, ptr %667, align 2
  %669 = sext i16 %668 to i32
  %670 = add nsw i32 %669, %665
  %671 = trunc i32 %670 to i16
  store i16 %671, ptr %667, align 2
  br label %717

672:                                              ; preds = %653
  %673 = load ptr, ptr %16, align 8
  %674 = getelementptr inbounds %struct.g723_enc_state_t, ptr %673, i32 0, i32 2
  %675 = load i16, ptr %674, align 2
  %676 = sext i16 %675 to i32
  %677 = shl i32 %676, 2
  %678 = load ptr, ptr %16, align 8
  %679 = getelementptr inbounds %struct.g723_enc_state_t, ptr %678, i32 0, i32 3
  %680 = load i16, ptr %679, align 4
  %681 = sext i16 %680 to i32
  %682 = sub nsw i32 %677, %681
  %683 = call i32 @g723_enc_abs(i32 noundef %682)
  %684 = load ptr, ptr %16, align 8
  %685 = getelementptr inbounds %struct.g723_enc_state_t, ptr %684, i32 0, i32 3
  %686 = load i16, ptr %685, align 4
  %687 = sext i16 %686 to i32
  %688 = ashr i32 %687, 3
  %689 = icmp sge i32 %683, %688
  br i1 %689, label %690, label %703

690:                                              ; preds = %672
  %691 = load ptr, ptr %16, align 8
  %692 = getelementptr inbounds %struct.g723_enc_state_t, ptr %691, i32 0, i32 4
  %693 = load i16, ptr %692, align 2
  %694 = sext i16 %693 to i32
  %695 = sub nsw i32 512, %694
  %696 = ashr i32 %695, 4
  %697 = load ptr, ptr %16, align 8
  %698 = getelementptr inbounds %struct.g723_enc_state_t, ptr %697, i32 0, i32 4
  %699 = load i16, ptr %698, align 2
  %700 = sext i16 %699 to i32
  %701 = add nsw i32 %700, %696
  %702 = trunc i32 %701 to i16
  store i16 %702, ptr %698, align 2
  br label %716

703:                                              ; preds = %672
  %704 = load ptr, ptr %16, align 8
  %705 = getelementptr inbounds %struct.g723_enc_state_t, ptr %704, i32 0, i32 4
  %706 = load i16, ptr %705, align 2
  %707 = sext i16 %706 to i32
  %708 = sub nsw i32 0, %707
  %709 = ashr i32 %708, 4
  %710 = load ptr, ptr %16, align 8
  %711 = getelementptr inbounds %struct.g723_enc_state_t, ptr %710, i32 0, i32 4
  %712 = load i16, ptr %711, align 2
  %713 = sext i16 %712 to i32
  %714 = add nsw i32 %713, %709
  %715 = trunc i32 %714 to i16
  store i16 %715, ptr %711, align 2
  br label %716

716:                                              ; preds = %703, %690
  br label %717

717:                                              ; preds = %716, %659
  br label %718

718:                                              ; preds = %717, %640
  br label %719

719:                                              ; preds = %718, %634
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_alaw2linear(i8 noundef zeroext %0) #0 {
  %2 = alloca i8, align 1
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i8 %0, ptr %2, align 1
  %5 = load i8, ptr %2, align 1
  %6 = zext i8 %5 to i32
  %7 = xor i32 %6, 85
  %8 = trunc i32 %7 to i8
  store i8 %8, ptr %2, align 1
  %9 = load i8, ptr %2, align 1
  %10 = zext i8 %9 to i32
  %11 = and i32 %10, 15
  %12 = shl i32 %11, 4
  store i32 %12, ptr %3, align 4
  %13 = load i8, ptr %2, align 1
  %14 = zext i8 %13 to i32
  %15 = and i32 %14, 112
  %16 = lshr i32 %15, 4
  store i32 %16, ptr %4, align 4
  %17 = load i32, ptr %4, align 4
  switch i32 %17, label %24 [
    i32 0, label %18
    i32 1, label %21
  ]

18:                                               ; preds = %1
  %19 = load i32, ptr %3, align 4
  %20 = add nsw i32 %19, 8
  store i32 %20, ptr %3, align 4
  br label %31

21:                                               ; preds = %1
  %22 = load i32, ptr %3, align 4
  %23 = add nsw i32 %22, 264
  store i32 %23, ptr %3, align 4
  br label %31

24:                                               ; preds = %1
  %25 = load i32, ptr %3, align 4
  %26 = add nsw i32 %25, 264
  store i32 %26, ptr %3, align 4
  %27 = load i32, ptr %4, align 4
  %28 = sub nsw i32 %27, 1
  %29 = load i32, ptr %3, align 4
  %30 = shl i32 %29, %28
  store i32 %30, ptr %3, align 4
  br label %31

31:                                               ; preds = %24, %21, %18
  %32 = load i8, ptr %2, align 1
  %33 = zext i8 %32 to i32
  %34 = and i32 %33, 128
  %35 = icmp ne i32 %34, 0
  br i1 %35, label %36, label %38

36:                                               ; preds = %31
  %37 = load i32, ptr %3, align 4
  br label %41

38:                                               ; preds = %31
  %39 = load i32, ptr %3, align 4
  %40 = sub nsw i32 0, %39
  br label %41

41:                                               ; preds = %38, %36
  %42 = phi i32 [ %37, %36 ], [ %40, %38 ]
  ret i32 %42
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_ulaw2linear(i8 noundef zeroext %0) #0 {
  %2 = alloca i8, align 1
  %3 = alloca i32, align 4
  store i8 %0, ptr %2, align 1
  %4 = load i8, ptr %2, align 1
  %5 = zext i8 %4 to i32
  %6 = xor i32 %5, -1
  %7 = trunc i32 %6 to i8
  store i8 %7, ptr %2, align 1
  %8 = load i8, ptr %2, align 1
  %9 = zext i8 %8 to i32
  %10 = and i32 %9, 15
  %11 = shl i32 %10, 3
  %12 = add nsw i32 %11, 132
  store i32 %12, ptr %3, align 4
  %13 = load i8, ptr %2, align 1
  %14 = zext i8 %13 to i32
  %15 = and i32 %14, 112
  %16 = lshr i32 %15, 4
  %17 = load i32, ptr %3, align 4
  %18 = shl i32 %17, %16
  store i32 %18, ptr %3, align 4
  %19 = load i8, ptr %2, align 1
  %20 = zext i8 %19 to i32
  %21 = and i32 %20, 128
  %22 = icmp ne i32 %21, 0
  br i1 %22, label %23, label %26

23:                                               ; preds = %1
  %24 = load i32, ptr %3, align 4
  %25 = sub nsw i32 132, %24
  br label %29

26:                                               ; preds = %1
  %27 = load i32, ptr %3, align 4
  %28 = sub nsw i32 %27, 132
  br label %29

29:                                               ; preds = %26, %23
  %30 = phi i32 [ %25, %23 ], [ %28, %26 ]
  ret i32 %30
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_g723_24_encoder(i32 noundef %0, i32 noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca i16, align 2
  %9 = alloca i16, align 2
  %10 = alloca i16, align 2
  %11 = alloca i16, align 2
  %12 = alloca i16, align 2
  %13 = alloca i16, align 2
  %14 = alloca i16, align 2
  %15 = alloca i16, align 2
  %16 = alloca i16, align 2
  %17 = alloca i16, align 2
  store i32 %0, ptr %5, align 4
  store i32 %1, ptr %6, align 4
  store ptr %2, ptr %7, align 8
  %18 = load i32, ptr %6, align 4
  switch i32 %18, label %32 [
    i32 2, label %19
    i32 1, label %24
    i32 3, label %29
  ]

19:                                               ; preds = %3
  %20 = load i32, ptr %5, align 4
  %21 = trunc i32 %20 to i8
  %22 = call i32 @g723_enc_alaw2linear(i8 noundef zeroext %21)
  %23 = ashr i32 %22, 2
  store i32 %23, ptr %5, align 4
  br label %33

24:                                               ; preds = %3
  %25 = load i32, ptr %5, align 4
  %26 = trunc i32 %25 to i8
  %27 = call i32 @g723_enc_ulaw2linear(i8 noundef zeroext %26)
  %28 = ashr i32 %27, 2
  store i32 %28, ptr %5, align 4
  br label %33

29:                                               ; preds = %3
  %30 = load i32, ptr %5, align 4
  %31 = ashr i32 %30, 2
  store i32 %31, ptr %5, align 4
  br label %33

32:                                               ; preds = %3
  store i32 -1, ptr %4, align 4
  br label %126

33:                                               ; preds = %29, %24, %19
  %34 = load ptr, ptr %7, align 8
  %35 = call i32 @g723_enc_predictor_zero(ptr noundef %34)
  %36 = trunc i32 %35 to i16
  store i16 %36, ptr %9, align 2
  %37 = load i16, ptr %9, align 2
  %38 = sext i16 %37 to i32
  %39 = ashr i32 %38, 1
  %40 = trunc i32 %39 to i16
  store i16 %40, ptr %11, align 2
  %41 = load i16, ptr %9, align 2
  %42 = sext i16 %41 to i32
  %43 = load ptr, ptr %7, align 8
  %44 = call i32 @g723_enc_predictor_pole(ptr noundef %43)
  %45 = add nsw i32 %42, %44
  %46 = trunc i32 %45 to i16
  store i16 %46, ptr %8, align 2
  %47 = load i16, ptr %8, align 2
  %48 = sext i16 %47 to i32
  %49 = ashr i32 %48, 1
  %50 = trunc i32 %49 to i16
  store i16 %50, ptr %10, align 2
  %51 = load i32, ptr %5, align 4
  %52 = load i16, ptr %10, align 2
  %53 = sext i16 %52 to i32
  %54 = sub nsw i32 %51, %53
  %55 = trunc i32 %54 to i16
  store i16 %55, ptr %12, align 2
  %56 = load ptr, ptr %7, align 8
  %57 = call i32 @g723_enc_step_size(ptr noundef %56)
  %58 = trunc i32 %57 to i16
  store i16 %58, ptr %13, align 2
  %59 = load i16, ptr %12, align 2
  %60 = sext i16 %59 to i32
  %61 = load i16, ptr %13, align 2
  %62 = sext i16 %61 to i32
  %63 = call i32 @g723_enc_quantize(i32 noundef %60, i32 noundef %62, ptr noundef @g723_enc_qtab_723_24, i32 noundef 3)
  %64 = trunc i32 %63 to i16
  store i16 %64, ptr %17, align 2
  %65 = load i16, ptr %17, align 2
  %66 = sext i16 %65 to i32
  %67 = and i32 %66, 4
  %68 = load i16, ptr %17, align 2
  %69 = sext i16 %68 to i64
  %70 = getelementptr inbounds [16 x i16], ptr @g723_enc_dqlntab, i64 0, i64 %69
  %71 = load i16, ptr %70, align 2
  %72 = sext i16 %71 to i32
  %73 = load i16, ptr %13, align 2
  %74 = sext i16 %73 to i32
  %75 = call i32 @g723_enc_reconstruct(i32 noundef %67, i32 noundef %72, i32 noundef %74)
  %76 = trunc i32 %75 to i16
  store i16 %76, ptr %16, align 2
  %77 = load i16, ptr %16, align 2
  %78 = sext i16 %77 to i32
  %79 = icmp slt i32 %78, 0
  br i1 %79, label %80, label %87

80:                                               ; preds = %33
  %81 = load i16, ptr %10, align 2
  %82 = sext i16 %81 to i32
  %83 = load i16, ptr %16, align 2
  %84 = sext i16 %83 to i32
  %85 = and i32 %84, 16383
  %86 = sub nsw i32 %82, %85
  br label %93

87:                                               ; preds = %33
  %88 = load i16, ptr %10, align 2
  %89 = sext i16 %88 to i32
  %90 = load i16, ptr %16, align 2
  %91 = sext i16 %90 to i32
  %92 = add nsw i32 %89, %91
  br label %93

93:                                               ; preds = %87, %80
  %94 = phi i32 [ %86, %80 ], [ %92, %87 ]
  %95 = trunc i32 %94 to i16
  store i16 %95, ptr %14, align 2
  %96 = load i16, ptr %14, align 2
  %97 = sext i16 %96 to i32
  %98 = load i16, ptr %11, align 2
  %99 = sext i16 %98 to i32
  %100 = add nsw i32 %97, %99
  %101 = load i16, ptr %10, align 2
  %102 = sext i16 %101 to i32
  %103 = sub nsw i32 %100, %102
  %104 = trunc i32 %103 to i16
  store i16 %104, ptr %15, align 2
  %105 = load i16, ptr %13, align 2
  %106 = sext i16 %105 to i32
  %107 = load i16, ptr %17, align 2
  %108 = sext i16 %107 to i64
  %109 = getelementptr inbounds [16 x i16], ptr @g723_enc_witab, i64 0, i64 %108
  %110 = load i16, ptr %109, align 2
  %111 = sext i16 %110 to i32
  %112 = load i16, ptr %17, align 2
  %113 = sext i16 %112 to i64
  %114 = getelementptr inbounds [16 x i16], ptr @g723_enc_fitab, i64 0, i64 %113
  %115 = load i16, ptr %114, align 2
  %116 = sext i16 %115 to i32
  %117 = load i16, ptr %16, align 2
  %118 = sext i16 %117 to i32
  %119 = load i16, ptr %14, align 2
  %120 = sext i16 %119 to i32
  %121 = load i16, ptr %15, align 2
  %122 = sext i16 %121 to i32
  %123 = load ptr, ptr %7, align 8
  call void @g723_enc_update(i32 noundef 3, i32 noundef %106, i32 noundef %111, i32 noundef %116, i32 noundef %118, i32 noundef %120, i32 noundef %122, ptr noundef %123)
  %124 = load i16, ptr %17, align 2
  %125 = sext i16 %124 to i32
  store i32 %125, ptr %4, align 4
  br label %126

126:                                              ; preds = %93, %32
  %127 = load i32, ptr %4, align 4
  ret i32 %127
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_pack_output(i8 noundef zeroext %0, i32 noundef %1) #0 {
  %3 = alloca i8, align 1
  %4 = alloca i32, align 4
  %5 = alloca i8, align 1
  store i8 %0, ptr %3, align 1
  store i32 %1, ptr %4, align 4
  %6 = load i8, ptr %3, align 1
  %7 = zext i8 %6 to i32
  %8 = load i32, ptr @g723_enc_pack_output.out_bits, align 4
  %9 = shl i32 %7, %8
  %10 = load i32, ptr @g723_enc_pack_output.out_buffer, align 4
  %11 = or i32 %10, %9
  store i32 %11, ptr @g723_enc_pack_output.out_buffer, align 4
  %12 = load i32, ptr %4, align 4
  %13 = load i32, ptr @g723_enc_pack_output.out_bits, align 4
  %14 = add nsw i32 %13, %12
  store i32 %14, ptr @g723_enc_pack_output.out_bits, align 4
  %15 = load i32, ptr @g723_enc_pack_output.out_bits, align 4
  %16 = icmp sge i32 %15, 8
  br i1 %16, label %17, label %32

17:                                               ; preds = %2
  %18 = load i32, ptr @g723_enc_pack_output.out_buffer, align 4
  %19 = and i32 %18, 255
  %20 = trunc i32 %19 to i8
  store i8 %20, ptr %5, align 1
  %21 = load i32, ptr @g723_enc_pack_output.out_bits, align 4
  %22 = sub nsw i32 %21, 8
  store i32 %22, ptr @g723_enc_pack_output.out_bits, align 4
  %23 = load i32, ptr @g723_enc_pack_output.out_buffer, align 4
  %24 = lshr i32 %23, 8
  store i32 %24, ptr @g723_enc_pack_output.out_buffer, align 4
  %25 = load i8, ptr %5, align 1
  %26 = zext i8 %25 to i32
  %27 = load i32, ptr @g723_enc_pack_output.i, align 4
  %28 = sext i32 %27 to i64
  %29 = getelementptr inbounds [256 x i32], ptr @g723_enc_OUTPUT, i64 0, i64 %28
  store i32 %26, ptr %29, align 4
  %30 = load i32, ptr @g723_enc_pack_output.i, align 4
  %31 = add nsw i32 %30, 1
  store i32 %31, ptr @g723_enc_pack_output.i, align 4
  br label %32

32:                                               ; preds = %17, %2
  %33 = load i32, ptr @g723_enc_pack_output.out_bits, align 4
  %34 = icmp sgt i32 %33, 0
  %35 = zext i1 %34 to i32
  ret i32 %35
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @g723_enc_init_state(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  %4 = load ptr, ptr %2, align 8
  %5 = getelementptr inbounds %struct.g723_enc_state_t, ptr %4, i32 0, i32 0
  store i64 34816, ptr %5, align 8
  %6 = load ptr, ptr %2, align 8
  %7 = getelementptr inbounds %struct.g723_enc_state_t, ptr %6, i32 0, i32 1
  store i16 544, ptr %7, align 8
  %8 = load ptr, ptr %2, align 8
  %9 = getelementptr inbounds %struct.g723_enc_state_t, ptr %8, i32 0, i32 2
  store i16 0, ptr %9, align 2
  %10 = load ptr, ptr %2, align 8
  %11 = getelementptr inbounds %struct.g723_enc_state_t, ptr %10, i32 0, i32 3
  store i16 0, ptr %11, align 4
  %12 = load ptr, ptr %2, align 8
  %13 = getelementptr inbounds %struct.g723_enc_state_t, ptr %12, i32 0, i32 4
  store i16 0, ptr %13, align 2
  store i32 0, ptr %3, align 4
  br label %14

14:                                               ; preds = %33, %1
  %15 = load i32, ptr %3, align 4
  %16 = icmp slt i32 %15, 2
  br i1 %16, label %17, label %36

17:                                               ; preds = %14
  %18 = load ptr, ptr %2, align 8
  %19 = getelementptr inbounds %struct.g723_enc_state_t, ptr %18, i32 0, i32 5
  %20 = load i32, ptr %3, align 4
  %21 = sext i32 %20 to i64
  %22 = getelementptr inbounds [2 x i16], ptr %19, i64 0, i64 %21
  store i16 0, ptr %22, align 2
  %23 = load ptr, ptr %2, align 8
  %24 = getelementptr inbounds %struct.g723_enc_state_t, ptr %23, i32 0, i32 7
  %25 = load i32, ptr %3, align 4
  %26 = sext i32 %25 to i64
  %27 = getelementptr inbounds [2 x i16], ptr %24, i64 0, i64 %26
  store i16 0, ptr %27, align 2
  %28 = load ptr, ptr %2, align 8
  %29 = getelementptr inbounds %struct.g723_enc_state_t, ptr %28, i32 0, i32 9
  %30 = load i32, ptr %3, align 4
  %31 = sext i32 %30 to i64
  %32 = getelementptr inbounds [2 x i16], ptr %29, i64 0, i64 %31
  store i16 32, ptr %32, align 2
  br label %33

33:                                               ; preds = %17
  %34 = load i32, ptr %3, align 4
  %35 = add nsw i32 %34, 1
  store i32 %35, ptr %3, align 4
  br label %14, !llvm.loop !11

36:                                               ; preds = %14
  store i32 0, ptr %3, align 4
  br label %37

37:                                               ; preds = %51, %36
  %38 = load i32, ptr %3, align 4
  %39 = icmp slt i32 %38, 6
  br i1 %39, label %40, label %54

40:                                               ; preds = %37
  %41 = load ptr, ptr %2, align 8
  %42 = getelementptr inbounds %struct.g723_enc_state_t, ptr %41, i32 0, i32 6
  %43 = load i32, ptr %3, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds [6 x i16], ptr %42, i64 0, i64 %44
  store i16 0, ptr %45, align 2
  %46 = load ptr, ptr %2, align 8
  %47 = getelementptr inbounds %struct.g723_enc_state_t, ptr %46, i32 0, i32 8
  %48 = load i32, ptr %3, align 4
  %49 = sext i32 %48 to i64
  %50 = getelementptr inbounds [6 x i16], ptr %47, i64 0, i64 %49
  store i16 32, ptr %50, align 2
  br label %51

51:                                               ; preds = %40
  %52 = load i32, ptr %3, align 4
  %53 = add nsw i32 %52, 1
  store i32 %53, ptr %3, align 4
  br label %37, !llvm.loop !12

54:                                               ; preds = %37
  %55 = load ptr, ptr %2, align 8
  %56 = getelementptr inbounds %struct.g723_enc_state_t, ptr %55, i32 0, i32 10
  store i8 0, ptr %56, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @g723_enc_init() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store volatile i32 0, ptr %2, align 4
  call void @g723_enc_init_state(ptr noundef @g723_enc_state)
  store i32 0, ptr %1, align 4
  br label %3

3:                                                ; preds = %13, %0
  %4 = load i32, ptr %1, align 4
  %5 = icmp slt i32 %4, 256
  br i1 %5, label %6, label %16

6:                                                ; preds = %3
  %7 = load volatile i32, ptr %2, align 4
  %8 = load i32, ptr %1, align 4
  %9 = sext i32 %8 to i64
  %10 = getelementptr inbounds [256 x i32], ptr @g723_enc_INPUT, i64 0, i64 %9
  %11 = load i32, ptr %10, align 4
  %12 = add i32 %11, %7
  store i32 %12, ptr %10, align 4
  br label %13

13:                                               ; preds = %6
  %14 = load i32, ptr %1, align 4
  %15 = add nsw i32 %14, 1
  store i32 %15, ptr %1, align 4
  br label %3, !llvm.loop !13

16:                                               ; preds = %3
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @g723_enc_return() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %2, align 4
  store i32 0, ptr %1, align 4
  br label %3

3:                                                ; preds = %13, %0
  %4 = load i32, ptr %1, align 4
  %5 = icmp slt i32 %4, 256
  br i1 %5, label %6, label %16

6:                                                ; preds = %3
  %7 = load i32, ptr %1, align 4
  %8 = sext i32 %7 to i64
  %9 = getelementptr inbounds [256 x i32], ptr @g723_enc_OUTPUT, i64 0, i64 %8
  %10 = load i32, ptr %9, align 4
  %11 = load i32, ptr %2, align 4
  %12 = add i32 %11, %10
  store i32 %12, ptr %2, align 4
  br label %13

13:                                               ; preds = %6
  %14 = load i32, ptr %1, align 4
  %15 = add nsw i32 %14, 1
  store i32 %15, ptr %1, align 4
  br label %3, !llvm.loop !14

16:                                               ; preds = %3
  %17 = load i32, ptr %2, align 4
  %18 = icmp ne i32 %17, 24284
  %19 = zext i1 %18 to i32
  ret i32 %19
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @g723_enc_main() #0 {
  %1 = alloca i16, align 2
  %2 = alloca i8, align 1
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store i32 0, ptr %7, align 4
  store i32 3, ptr %6, align 4
  store i32 2, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store i32 0, ptr %7, align 4
  br label %8

8:                                                ; preds = %26, %0
  %9 = load i32, ptr %7, align 4
  %10 = icmp slt i32 %9, 256
  br i1 %10, label %11, label %29

11:                                               ; preds = %8
  %12 = load i32, ptr %7, align 4
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [256 x i32], ptr @g723_enc_INPUT, i64 0, i64 %13
  %15 = load i32, ptr %14, align 4
  %16 = trunc i32 %15 to i16
  %17 = load ptr, ptr %5, align 8
  store i16 %16, ptr %17, align 2
  %18 = load i16, ptr %1, align 2
  %19 = sext i16 %18 to i32
  %20 = load i32, ptr %4, align 4
  %21 = call i32 @g723_enc_g723_24_encoder(i32 noundef %19, i32 noundef %20, ptr noundef @g723_enc_state)
  %22 = trunc i32 %21 to i8
  store i8 %22, ptr %2, align 1
  %23 = load i8, ptr %2, align 1
  %24 = load i32, ptr %6, align 4
  %25 = call i32 @g723_enc_pack_output(i8 noundef zeroext %23, i32 noundef %24)
  store i32 %25, ptr %3, align 4
  br label %26

26:                                               ; preds = %11
  %27 = load i32, ptr %7, align 4
  %28 = add nsw i32 %27, 1
  store i32 %28, ptr %7, align 4
  br label %8, !llvm.loop !15

29:                                               ; preds = %8
  br label %30

30:                                               ; preds = %33, %29
  %31 = load i32, ptr %3, align 4
  %32 = icmp ne i32 %31, 0
  br i1 %32, label %33, label %36

33:                                               ; preds = %30
  %34 = load i32, ptr %6, align 4
  %35 = call i32 @g723_enc_pack_output(i8 noundef zeroext 0, i32 noundef %34)
  store i32 %35, ptr %3, align 4
  br label %30, !llvm.loop !16

36:                                               ; preds = %30
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @g723_enc_init()
  call void @g723_enc_main()
  %2 = call i32 @g723_enc_return()
  ret i32 %2
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

!llvm.ident = !{!0}
!llvm.module.flags = !{!1, !2, !3, !4, !5}

!0 = !{!"clang version 16.0.6 (https://github.com/llvm/llvm-project.git 7cbf1a2591520c2491aa35339f227775f4d3adf6)"}
!1 = !{i32 1, !"wchar_size", i32 4}
!2 = !{i32 8, !"PIC Level", i32 2}
!3 = !{i32 7, !"PIE Level", i32 2}
!4 = !{i32 7, !"uwtable", i32 2}
!5 = !{i32 7, !"frame-pointer", i32 2}
!6 = distinct !{!6, !7}
!7 = !{!"llvm.loop.mustprogress"}
!8 = distinct !{!8, !7}
!9 = distinct !{!9, !7}
!10 = distinct !{!10, !7}
!11 = distinct !{!11, !7}
!12 = distinct !{!12, !7}
!13 = distinct !{!13, !7}
!14 = distinct !{!14, !7}
!15 = distinct !{!15, !7}
!16 = distinct !{!16, !7}
