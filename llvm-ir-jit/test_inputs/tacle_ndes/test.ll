; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.NDES_IMMENSE = type { i64, i64 }
%struct.NDES_GREAT = type { i64, i64, i64 }

@ndes_value = dso_local global i32 1, align 4
@ndes_init.ndes_ipc1_tmp = internal global [57 x i8] c"\0091)!\19\11\09\01:2*\22\1A\12\0A\02;3+#\1B\13\0B\03<4,$?7/'\1F\17\0F\07>6.&\1E\16\0E\06=5-%\1D\15\0D\05\1C\14\0C\04", align 16
@ndes_init.ndes_ipc2_tmp = internal global [49 x i8] c"\00\0E\11\0B\18\01\05\03\1C\0F\06\15\0A\17\13\0C\04\1A\08\10\07\1B\14\0D\02)4\1F%/7\1E(3-!0,1'8\225.*2$\1D ", align 16
@ndes_ipc1 = internal global [57 x i8] zeroinitializer, align 16
@ndes_ipc2 = internal global [49 x i8] zeroinitializer, align 16
@ndes_inp = dso_local global %struct.NDES_IMMENSE zeroinitializer, align 8
@ndes_key = dso_local global %struct.NDES_IMMENSE zeroinitializer, align 8
@ndes_newkey = dso_local global i32 0, align 4
@ndes_isw = dso_local global i32 0, align 4
@ndes_des.ip = internal global [65 x i8] c"\00:2*\22\1A\12\0A\02<4,$\1C\14\0C\04>6.&\1E\16\0E\06@80( \18\10\0891)!\19\11\09\01;3+#\1B\13\0B\03=5-%\1D\15\0D\05?7/'\1F\17\0F\07", align 16
@ndes_des.ipm = internal global [65 x i8] c"\00(\080\108\18@ '\07/\0F7\17?\1F&\06.\0E6\16>\1E%\05-\0D5\15=\1D$\04,\0C4\14<\1C#\03+\0B3\13;\1B\22\02*\0A2\12:\1A!\01)\091\119\19", align 16
@ndes_des.kns = internal global [17 x %struct.NDES_GREAT] zeroinitializer, align 16
@ndes_des.initflag = internal global i32 1, align 4
@ndes_bit = dso_local global [33 x i64] zeroinitializer, align 16
@ndes_icd = internal global %struct.NDES_IMMENSE zeroinitializer, align 8
@ndes_cyfun.iet = internal global [49 x i64] [i64 0, i64 32, i64 1, i64 2, i64 3, i64 4, i64 5, i64 4, i64 5, i64 6, i64 7, i64 8, i64 9, i64 8, i64 9, i64 10, i64 11, i64 12, i64 13, i64 12, i64 13, i64 14, i64 15, i64 16, i64 17, i64 16, i64 17, i64 18, i64 19, i64 20, i64 21, i64 20, i64 21, i64 22, i64 23, i64 24, i64 25, i64 24, i64 25, i64 26, i64 27, i64 28, i64 29, i64 28, i64 29, i64 30, i64 31, i64 32, i64 1], align 16
@ndes_cyfun.ipp = internal global [33 x i64] [i64 0, i64 16, i64 7, i64 20, i64 21, i64 29, i64 12, i64 28, i64 17, i64 1, i64 15, i64 23, i64 26, i64 5, i64 18, i64 31, i64 10, i64 2, i64 8, i64 24, i64 14, i64 32, i64 27, i64 3, i64 9, i64 19, i64 13, i64 30, i64 6, i64 22, i64 11, i64 4, i64 25], align 16
@ndes_cyfun.is = internal global [16 x [4 x [9 x i64]]] [[4 x [9 x i64]] [[9 x i64] [i64 0, i64 14, i64 15, i64 10, i64 7, i64 2, i64 12, i64 4, i64 13], [9 x i64] [i64 0, i64 0, i64 3, i64 13, i64 13, i64 14, i64 10, i64 13, i64 1], [9 x i64] [i64 0, i64 4, i64 0, i64 13, i64 10, i64 4, i64 9, i64 1, i64 7], [9 x i64] [i64 0, i64 15, i64 13, i64 1, i64 3, i64 11, i64 4, i64 6, i64 2]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 4, i64 1, i64 0, i64 13, i64 12, i64 1, i64 11, i64 2], [9 x i64] [i64 0, i64 15, i64 13, i64 7, i64 8, i64 11, i64 15, i64 0, i64 15], [9 x i64] [i64 0, i64 1, i64 14, i64 6, i64 6, i64 2, i64 14, i64 4, i64 11], [9 x i64] [i64 0, i64 12, i64 8, i64 10, i64 15, i64 8, i64 3, i64 11, i64 1]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 13, i64 8, i64 9, i64 14, i64 4, i64 10, i64 2, i64 8], [9 x i64] [i64 0, i64 7, i64 4, i64 0, i64 11, i64 2, i64 4, i64 11, i64 13], [9 x i64] [i64 0, i64 14, i64 7, i64 4, i64 9, i64 1, i64 15, i64 11, i64 4], [9 x i64] [i64 0, i64 8, i64 10, i64 13, i64 0, i64 12, i64 2, i64 13, i64 14]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 1, i64 14, i64 14, i64 3, i64 1, i64 15, i64 14, i64 4], [9 x i64] [i64 0, i64 4, i64 7, i64 9, i64 5, i64 12, i64 2, i64 7, i64 8], [9 x i64] [i64 0, i64 8, i64 11, i64 9, i64 0, i64 11, i64 5, i64 13, i64 1], [9 x i64] [i64 0, i64 2, i64 1, i64 0, i64 6, i64 7, i64 12, i64 8, i64 7]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 2, i64 6, i64 6, i64 0, i64 7, i64 9, i64 15, i64 6], [9 x i64] [i64 0, i64 14, i64 15, i64 3, i64 6, i64 4, i64 7, i64 4, i64 10], [9 x i64] [i64 0, i64 13, i64 10, i64 8, i64 12, i64 10, i64 2, i64 12, i64 9], [9 x i64] [i64 0, i64 4, i64 3, i64 6, i64 10, i64 1, i64 9, i64 1, i64 4]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 15, i64 11, i64 3, i64 6, i64 10, i64 2, i64 0, i64 15], [9 x i64] [i64 0, i64 2, i64 2, i64 4, i64 15, i64 7, i64 12, i64 9, i64 3], [9 x i64] [i64 0, i64 6, i64 4, i64 15, i64 11, i64 13, i64 8, i64 3, i64 12], [9 x i64] [i64 0, i64 9, i64 15, i64 9, i64 1, i64 14, i64 5, i64 4, i64 10]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 11, i64 3, i64 15, i64 9, i64 11, i64 6, i64 8, i64 11], [9 x i64] [i64 0, i64 13, i64 8, i64 6, i64 0, i64 13, i64 9, i64 1, i64 7], [9 x i64] [i64 0, i64 2, i64 13, i64 3, i64 7, i64 7, i64 12, i64 7, i64 14], [9 x i64] [i64 0, i64 1, i64 4, i64 8, i64 13, i64 2, i64 15, i64 10, i64 8]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 8, i64 4, i64 5, i64 10, i64 6, i64 8, i64 13, i64 1], [9 x i64] [i64 0, i64 1, i64 14, i64 10, i64 3, i64 1, i64 5, i64 10, i64 4], [9 x i64] [i64 0, i64 11, i64 1, i64 0, i64 13, i64 8, i64 3, i64 14, i64 2], [9 x i64] [i64 0, i64 7, i64 2, i64 7, i64 8, i64 13, i64 10, i64 7, i64 13]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 3, i64 9, i64 1, i64 1, i64 8, i64 0, i64 3, i64 10], [9 x i64] [i64 0, i64 10, i64 12, i64 2, i64 4, i64 5, i64 6, i64 14, i64 12], [9 x i64] [i64 0, i64 15, i64 5, i64 11, i64 15, i64 15, i64 7, i64 10, i64 0], [9 x i64] [i64 0, i64 5, i64 11, i64 4, i64 9, i64 6, i64 11, i64 9, i64 15]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 10, i64 7, i64 13, i64 2, i64 5, i64 13, i64 12, i64 9], [9 x i64] [i64 0, i64 6, i64 0, i64 8, i64 7, i64 0, i64 1, i64 3, i64 5], [9 x i64] [i64 0, i64 12, i64 8, i64 1, i64 1, i64 9, i64 0, i64 15, i64 6], [9 x i64] [i64 0, i64 11, i64 6, i64 15, i64 4, i64 15, i64 14, i64 5, i64 12]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 6, i64 2, i64 12, i64 8, i64 3, i64 3, i64 9, i64 3], [9 x i64] [i64 0, i64 12, i64 1, i64 5, i64 2, i64 15, i64 13, i64 5, i64 6], [9 x i64] [i64 0, i64 9, i64 12, i64 2, i64 3, i64 12, i64 4, i64 6, i64 10], [9 x i64] [i64 0, i64 3, i64 7, i64 14, i64 5, i64 0, i64 1, i64 0, i64 9]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 12, i64 13, i64 7, i64 5, i64 15, i64 4, i64 7, i64 14], [9 x i64] [i64 0, i64 11, i64 10, i64 14, i64 12, i64 10, i64 14, i64 12, i64 11], [9 x i64] [i64 0, i64 7, i64 6, i64 12, i64 14, i64 5, i64 10, i64 8, i64 13], [9 x i64] [i64 0, i64 14, i64 12, i64 3, i64 11, i64 9, i64 7, i64 15, i64 0]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 5, i64 12, i64 11, i64 11, i64 13, i64 14, i64 5, i64 5], [9 x i64] [i64 0, i64 9, i64 6, i64 12, i64 1, i64 3, i64 0, i64 2, i64 0], [9 x i64] [i64 0, i64 3, i64 9, i64 5, i64 5, i64 6, i64 1, i64 0, i64 15], [9 x i64] [i64 0, i64 10, i64 0, i64 11, i64 12, i64 10, i64 6, i64 14, i64 3]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 9, i64 0, i64 4, i64 12, i64 0, i64 7, i64 10, i64 0], [9 x i64] [i64 0, i64 5, i64 9, i64 11, i64 10, i64 9, i64 11, i64 15, i64 14], [9 x i64] [i64 0, i64 10, i64 3, i64 10, i64 2, i64 3, i64 13, i64 5, i64 3], [9 x i64] [i64 0, i64 0, i64 5, i64 5, i64 7, i64 4, i64 0, i64 2, i64 5]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 0, i64 5, i64 2, i64 4, i64 14, i64 5, i64 6, i64 12], [9 x i64] [i64 0, i64 3, i64 11, i64 15, i64 14, i64 8, i64 3, i64 8, i64 9], [9 x i64] [i64 0, i64 5, i64 2, i64 14, i64 8, i64 0, i64 11, i64 9, i64 5], [9 x i64] [i64 0, i64 6, i64 14, i64 2, i64 2, i64 5, i64 8, i64 3, i64 6]], [4 x [9 x i64]] [[9 x i64] [i64 0, i64 7, i64 10, i64 8, i64 15, i64 9, i64 11, i64 1, i64 7], [9 x i64] [i64 0, i64 8, i64 5, i64 1, i64 9, i64 6, i64 8, i64 6, i64 2], [9 x i64] [i64 0, i64 0, i64 15, i64 7, i64 4, i64 14, i64 6, i64 2, i64 8], [9 x i64] [i64 0, i64 13, i64 9, i64 12, i64 14, i64 3, i64 13, i64 12, i64 11]]], align 16
@__const.ndes_cyfun.ibin = private unnamed_addr constant [16 x i8] c"\00\08\04\0C\02\0A\06\0E\01\09\05\0D\03\0B\07\0F", align 16
@ndes_out = dso_local global %struct.NDES_IMMENSE zeroinitializer, align 8

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ndes_init() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  br label %2

2:                                                ; preds = %13, %0
  %3 = load i32, ptr %1, align 4
  %4 = icmp ult i32 %3, 57
  br i1 %4, label %5, label %16

5:                                                ; preds = %2
  %6 = load i32, ptr %1, align 4
  %7 = zext i32 %6 to i64
  %8 = getelementptr inbounds [57 x i8], ptr @ndes_init.ndes_ipc1_tmp, i64 0, i64 %7
  %9 = load volatile i8, ptr %8, align 1
  %10 = load i32, ptr %1, align 4
  %11 = zext i32 %10 to i64
  %12 = getelementptr inbounds [57 x i8], ptr @ndes_ipc1, i64 0, i64 %11
  store i8 %9, ptr %12, align 1
  br label %13

13:                                               ; preds = %5
  %14 = load i32, ptr %1, align 4
  %15 = add i32 %14, 1
  store i32 %15, ptr %1, align 4
  br label %2, !llvm.loop !6

16:                                               ; preds = %2
  store i32 0, ptr %1, align 4
  br label %17

17:                                               ; preds = %28, %16
  %18 = load i32, ptr %1, align 4
  %19 = icmp ult i32 %18, 49
  br i1 %19, label %20, label %31

20:                                               ; preds = %17
  %21 = load i32, ptr %1, align 4
  %22 = zext i32 %21 to i64
  %23 = getelementptr inbounds [49 x i8], ptr @ndes_init.ndes_ipc2_tmp, i64 0, i64 %22
  %24 = load volatile i8, ptr %23, align 1
  %25 = load i32, ptr %1, align 4
  %26 = zext i32 %25 to i64
  %27 = getelementptr inbounds [49 x i8], ptr @ndes_ipc2, i64 0, i64 %26
  store i8 %24, ptr %27, align 1
  br label %28

28:                                               ; preds = %20
  %29 = load i32, ptr %1, align 4
  %30 = add i32 %29, 1
  store i32 %30, ptr %1, align 4
  br label %17, !llvm.loop !8

31:                                               ; preds = %17
  store i64 35, ptr @ndes_inp, align 8
  store i64 26, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_inp, i32 0, i32 1), align 8
  store i64 2, ptr @ndes_key, align 8
  store i64 16, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_key, i32 0, i32 1), align 8
  %32 = load i32, ptr @ndes_value, align 4
  store i32 %32, ptr @ndes_newkey, align 4
  %33 = load i32, ptr @ndes_value, align 4
  store i32 %33, ptr @ndes_isw, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ndes_des(i64 %0, i64 %1, i64 %2, i64 %3, ptr noundef %4, i32 noundef %5, ptr noundef %6) #0 {
  %8 = alloca %struct.NDES_IMMENSE, align 8
  %9 = alloca %struct.NDES_IMMENSE, align 8
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca ptr, align 8
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  %17 = alloca i64, align 8
  %18 = alloca i64, align 8
  %19 = alloca %struct.NDES_IMMENSE, align 8
  %20 = alloca %struct.NDES_GREAT, align 8
  %21 = getelementptr inbounds { i64, i64 }, ptr %8, i32 0, i32 0
  store i64 %0, ptr %21, align 8
  %22 = getelementptr inbounds { i64, i64 }, ptr %8, i32 0, i32 1
  store i64 %1, ptr %22, align 8
  %23 = getelementptr inbounds { i64, i64 }, ptr %9, i32 0, i32 0
  store i64 %2, ptr %23, align 8
  %24 = getelementptr inbounds { i64, i64 }, ptr %9, i32 0, i32 1
  store i64 %3, ptr %24, align 8
  store ptr %4, ptr %10, align 8
  store i32 %5, ptr %11, align 4
  store ptr %6, ptr %12, align 8
  %25 = load i32, ptr @ndes_des.initflag, align 4
  %26 = icmp ne i32 %25, 0
  br i1 %26, label %27, label %41

27:                                               ; preds = %7
  store i32 0, ptr @ndes_des.initflag, align 4
  store i64 1, ptr %18, align 8
  store i64 1, ptr getelementptr inbounds ([33 x i64], ptr @ndes_bit, i64 0, i64 1), align 8
  store i32 2, ptr %15, align 4
  br label %28

28:                                               ; preds = %37, %27
  %29 = load i32, ptr %15, align 4
  %30 = icmp sle i32 %29, 32
  br i1 %30, label %31, label %40

31:                                               ; preds = %28
  %32 = load i64, ptr %18, align 8
  %33 = shl i64 %32, 1
  store i64 %33, ptr %18, align 8
  %34 = load i32, ptr %15, align 4
  %35 = sext i32 %34 to i64
  %36 = getelementptr inbounds [33 x i64], ptr @ndes_bit, i64 0, i64 %35
  store i64 %33, ptr %36, align 8
  br label %37

37:                                               ; preds = %31
  %38 = load i32, ptr %15, align 4
  %39 = add nsw i32 %38, 1
  store i32 %39, ptr %15, align 4
  br label %28, !llvm.loop !9

40:                                               ; preds = %28
  br label %41

41:                                               ; preds = %40, %7
  %42 = load ptr, ptr %10, align 8
  %43 = load i32, ptr %42, align 4
  %44 = icmp ne i32 %43, 0
  br i1 %44, label %45, label %99

45:                                               ; preds = %41
  %46 = load ptr, ptr %10, align 8
  store i32 0, ptr %46, align 4
  store i64 0, ptr @ndes_icd, align 8
  store i64 0, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  store i32 28, ptr %15, align 4
  store i32 56, ptr %16, align 4
  br label %47

47:                                               ; preds = %78, %45
  %48 = load i32, ptr %15, align 4
  %49 = icmp sge i32 %48, 1
  br i1 %49, label %50, label %83

50:                                               ; preds = %47
  %51 = load i64, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %52 = shl i64 %51, 1
  %53 = load i32, ptr %15, align 4
  %54 = sext i32 %53 to i64
  %55 = getelementptr inbounds [57 x i8], ptr @ndes_ipc1, i64 0, i64 %54
  %56 = load i8, ptr %55, align 1
  %57 = sext i8 %56 to i32
  %58 = getelementptr inbounds { i64, i64 }, ptr %9, i32 0, i32 0
  %59 = load i64, ptr %58, align 8
  %60 = getelementptr inbounds { i64, i64 }, ptr %9, i32 0, i32 1
  %61 = load i64, ptr %60, align 8
  %62 = call i64 @ndes_getbit(i64 %59, i64 %61, i32 noundef %57, i32 noundef 32)
  %63 = or i64 %52, %62
  store i64 %63, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %64 = load i64, ptr @ndes_icd, align 8
  %65 = shl i64 %64, 1
  store i64 %65, ptr @ndes_icd, align 8
  %66 = load i64, ptr @ndes_icd, align 8
  %67 = load i32, ptr %16, align 4
  %68 = sext i32 %67 to i64
  %69 = getelementptr inbounds [57 x i8], ptr @ndes_ipc1, i64 0, i64 %68
  %70 = load i8, ptr %69, align 1
  %71 = sext i8 %70 to i32
  %72 = getelementptr inbounds { i64, i64 }, ptr %9, i32 0, i32 0
  %73 = load i64, ptr %72, align 8
  %74 = getelementptr inbounds { i64, i64 }, ptr %9, i32 0, i32 1
  %75 = load i64, ptr %74, align 8
  %76 = call i64 @ndes_getbit(i64 %73, i64 %75, i32 noundef %71, i32 noundef 32)
  %77 = or i64 %66, %76
  store i64 %77, ptr @ndes_icd, align 8
  br label %78

78:                                               ; preds = %50
  %79 = load i32, ptr %15, align 4
  %80 = add nsw i32 %79, -1
  store i32 %80, ptr %15, align 4
  %81 = load i32, ptr %16, align 4
  %82 = add nsw i32 %81, -1
  store i32 %82, ptr %16, align 4
  br label %47, !llvm.loop !10

83:                                               ; preds = %47
  store i32 1, ptr %14, align 4
  br label %84

84:                                               ; preds = %95, %83
  %85 = load i32, ptr %14, align 4
  %86 = icmp sle i32 %85, 16
  br i1 %86, label %87, label %98

87:                                               ; preds = %84
  %88 = load i32, ptr %14, align 4
  %89 = sext i32 %88 to i64
  %90 = getelementptr inbounds [17 x %struct.NDES_GREAT], ptr @ndes_des.kns, i64 0, i64 %89
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %20, ptr align 8 %90, i64 24, i1 false)
  %91 = load i32, ptr %14, align 4
  call void @ndes_ks(i32 noundef %91, ptr noundef %20)
  %92 = load i32, ptr %14, align 4
  %93 = sext i32 %92 to i64
  %94 = getelementptr inbounds [17 x %struct.NDES_GREAT], ptr @ndes_des.kns, i64 0, i64 %93
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %94, ptr align 8 %20, i64 24, i1 false)
  br label %95

95:                                               ; preds = %87
  %96 = load i32, ptr %14, align 4
  %97 = add nsw i32 %96, 1
  store i32 %97, ptr %14, align 4
  br label %84, !llvm.loop !11

98:                                               ; preds = %84
  br label %99

99:                                               ; preds = %98, %41
  %100 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  store i64 0, ptr %100, align 8
  %101 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  store i64 0, ptr %101, align 8
  store i32 32, ptr %15, align 4
  store i32 64, ptr %16, align 4
  br label %102

102:                                              ; preds = %142, %99
  %103 = load i32, ptr %15, align 4
  %104 = icmp sge i32 %103, 1
  br i1 %104, label %105, label %147

105:                                              ; preds = %102
  %106 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  %107 = load i64, ptr %106, align 8
  %108 = shl i64 %107, 1
  %109 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  store i64 %108, ptr %109, align 8
  %110 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  %111 = load i64, ptr %110, align 8
  %112 = load i32, ptr %15, align 4
  %113 = sext i32 %112 to i64
  %114 = getelementptr inbounds [65 x i8], ptr @ndes_des.ip, i64 0, i64 %113
  %115 = load volatile i8, ptr %114, align 1
  %116 = sext i8 %115 to i32
  %117 = getelementptr inbounds { i64, i64 }, ptr %8, i32 0, i32 0
  %118 = load i64, ptr %117, align 8
  %119 = getelementptr inbounds { i64, i64 }, ptr %8, i32 0, i32 1
  %120 = load i64, ptr %119, align 8
  %121 = call i64 @ndes_getbit(i64 %118, i64 %120, i32 noundef %116, i32 noundef 32)
  %122 = or i64 %111, %121
  %123 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  store i64 %122, ptr %123, align 8
  %124 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  %125 = load i64, ptr %124, align 8
  %126 = shl i64 %125, 1
  %127 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  store i64 %126, ptr %127, align 8
  %128 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  %129 = load i64, ptr %128, align 8
  %130 = load i32, ptr %16, align 4
  %131 = sext i32 %130 to i64
  %132 = getelementptr inbounds [65 x i8], ptr @ndes_des.ip, i64 0, i64 %131
  %133 = load volatile i8, ptr %132, align 1
  %134 = sext i8 %133 to i32
  %135 = getelementptr inbounds { i64, i64 }, ptr %8, i32 0, i32 0
  %136 = load i64, ptr %135, align 8
  %137 = getelementptr inbounds { i64, i64 }, ptr %8, i32 0, i32 1
  %138 = load i64, ptr %137, align 8
  %139 = call i64 @ndes_getbit(i64 %136, i64 %138, i32 noundef %134, i32 noundef 32)
  %140 = or i64 %129, %139
  %141 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  store i64 %140, ptr %141, align 8
  br label %142

142:                                              ; preds = %105
  %143 = load i32, ptr %15, align 4
  %144 = add nsw i32 %143, -1
  store i32 %144, ptr %15, align 4
  %145 = load i32, ptr %16, align 4
  %146 = add nsw i32 %145, -1
  store i32 %146, ptr %16, align 4
  br label %102, !llvm.loop !12

147:                                              ; preds = %102
  store i32 1, ptr %14, align 4
  br label %148

148:                                              ; preds = %175, %147
  %149 = load i32, ptr %14, align 4
  %150 = icmp sle i32 %149, 16
  br i1 %150, label %151, label %178

151:                                              ; preds = %148
  %152 = load i32, ptr %11, align 4
  %153 = icmp eq i32 %152, 1
  br i1 %153, label %154, label %157

154:                                              ; preds = %151
  %155 = load i32, ptr %14, align 4
  %156 = sub nsw i32 17, %155
  br label %159

157:                                              ; preds = %151
  %158 = load i32, ptr %14, align 4
  br label %159

159:                                              ; preds = %157, %154
  %160 = phi i32 [ %156, %154 ], [ %158, %157 ]
  store i32 %160, ptr %13, align 4
  %161 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  %162 = load i64, ptr %161, align 8
  %163 = load i32, ptr %13, align 4
  %164 = sext i32 %163 to i64
  %165 = getelementptr inbounds [17 x %struct.NDES_GREAT], ptr @ndes_des.kns, i64 0, i64 %164
  call void @ndes_cyfun(i64 noundef %162, ptr noundef byval(%struct.NDES_GREAT) align 8 %165, ptr noundef %17)
  %166 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  %167 = load i64, ptr %166, align 8
  %168 = load i64, ptr %17, align 8
  %169 = xor i64 %168, %167
  store i64 %169, ptr %17, align 8
  %170 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  %171 = load i64, ptr %170, align 8
  %172 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  store i64 %171, ptr %172, align 8
  %173 = load i64, ptr %17, align 8
  %174 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  store i64 %173, ptr %174, align 8
  br label %175

175:                                              ; preds = %159
  %176 = load i32, ptr %14, align 4
  %177 = add nsw i32 %176, 1
  store i32 %177, ptr %14, align 4
  br label %148, !llvm.loop !13

178:                                              ; preds = %148
  %179 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  %180 = load i64, ptr %179, align 8
  store i64 %180, ptr %17, align 8
  %181 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  %182 = load i64, ptr %181, align 8
  %183 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 1
  store i64 %182, ptr %183, align 8
  %184 = load i64, ptr %17, align 8
  %185 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %19, i32 0, i32 0
  store i64 %184, ptr %185, align 8
  %186 = load ptr, ptr %12, align 8
  %187 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %186, i32 0, i32 0
  store i64 0, ptr %187, align 8
  %188 = load ptr, ptr %12, align 8
  %189 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %188, i32 0, i32 1
  store i64 0, ptr %189, align 8
  store i32 32, ptr %15, align 4
  store i32 64, ptr %16, align 4
  br label %190

190:                                              ; preds = %238, %178
  %191 = load i32, ptr %15, align 4
  %192 = icmp sge i32 %191, 1
  br i1 %192, label %193, label %243

193:                                              ; preds = %190
  %194 = load ptr, ptr %12, align 8
  %195 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %194, i32 0, i32 1
  %196 = load i64, ptr %195, align 8
  %197 = shl i64 %196, 1
  %198 = load ptr, ptr %12, align 8
  %199 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %198, i32 0, i32 1
  store i64 %197, ptr %199, align 8
  %200 = load ptr, ptr %12, align 8
  %201 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %200, i32 0, i32 1
  %202 = load i64, ptr %201, align 8
  %203 = load i32, ptr %15, align 4
  %204 = sext i32 %203 to i64
  %205 = getelementptr inbounds [65 x i8], ptr @ndes_des.ipm, i64 0, i64 %204
  %206 = load volatile i8, ptr %205, align 1
  %207 = sext i8 %206 to i32
  %208 = getelementptr inbounds { i64, i64 }, ptr %19, i32 0, i32 0
  %209 = load i64, ptr %208, align 8
  %210 = getelementptr inbounds { i64, i64 }, ptr %19, i32 0, i32 1
  %211 = load i64, ptr %210, align 8
  %212 = call i64 @ndes_getbit(i64 %209, i64 %211, i32 noundef %207, i32 noundef 32)
  %213 = or i64 %202, %212
  %214 = load ptr, ptr %12, align 8
  %215 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %214, i32 0, i32 1
  store i64 %213, ptr %215, align 8
  %216 = load ptr, ptr %12, align 8
  %217 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %216, i32 0, i32 0
  %218 = load i64, ptr %217, align 8
  %219 = shl i64 %218, 1
  %220 = load ptr, ptr %12, align 8
  %221 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %220, i32 0, i32 0
  store i64 %219, ptr %221, align 8
  %222 = load ptr, ptr %12, align 8
  %223 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %222, i32 0, i32 0
  %224 = load i64, ptr %223, align 8
  %225 = load i32, ptr %16, align 4
  %226 = sext i32 %225 to i64
  %227 = getelementptr inbounds [65 x i8], ptr @ndes_des.ipm, i64 0, i64 %226
  %228 = load volatile i8, ptr %227, align 1
  %229 = sext i8 %228 to i32
  %230 = getelementptr inbounds { i64, i64 }, ptr %19, i32 0, i32 0
  %231 = load i64, ptr %230, align 8
  %232 = getelementptr inbounds { i64, i64 }, ptr %19, i32 0, i32 1
  %233 = load i64, ptr %232, align 8
  %234 = call i64 @ndes_getbit(i64 %231, i64 %233, i32 noundef %229, i32 noundef 32)
  %235 = or i64 %224, %234
  %236 = load ptr, ptr %12, align 8
  %237 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %236, i32 0, i32 0
  store i64 %235, ptr %237, align 8
  br label %238

238:                                              ; preds = %193
  %239 = load i32, ptr %15, align 4
  %240 = add nsw i32 %239, -1
  store i32 %240, ptr %15, align 4
  %241 = load i32, ptr %16, align 4
  %242 = add nsw i32 %241, -1
  store i32 %242, ptr %16, align 4
  br label %190, !llvm.loop !14

243:                                              ; preds = %190
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i64 @ndes_getbit(i64 %0, i64 %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca i64, align 8
  %6 = alloca %struct.NDES_IMMENSE, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = getelementptr inbounds { i64, i64 }, ptr %6, i32 0, i32 0
  store i64 %0, ptr %9, align 8
  %10 = getelementptr inbounds { i64, i64 }, ptr %6, i32 0, i32 1
  store i64 %1, ptr %10, align 8
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %11 = load i32, ptr %7, align 4
  %12 = load i32, ptr %8, align 4
  %13 = icmp sle i32 %11, %12
  br i1 %13, label %14, label %25

14:                                               ; preds = %4
  %15 = load i32, ptr %7, align 4
  %16 = sext i32 %15 to i64
  %17 = getelementptr inbounds [33 x i64], ptr @ndes_bit, i64 0, i64 %16
  %18 = load i64, ptr %17, align 8
  %19 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %6, i32 0, i32 1
  %20 = load i64, ptr %19, align 8
  %21 = and i64 %18, %20
  %22 = icmp ne i64 %21, 0
  %23 = zext i1 %22 to i64
  %24 = select i1 %22, i64 1, i64 0
  store i64 %24, ptr %5, align 8
  br label %38

25:                                               ; preds = %4
  %26 = load i32, ptr %7, align 4
  %27 = load i32, ptr %8, align 4
  %28 = sub nsw i32 %26, %27
  %29 = sext i32 %28 to i64
  %30 = getelementptr inbounds [33 x i64], ptr @ndes_bit, i64 0, i64 %29
  %31 = load i64, ptr %30, align 8
  %32 = getelementptr inbounds %struct.NDES_IMMENSE, ptr %6, i32 0, i32 0
  %33 = load i64, ptr %32, align 8
  %34 = and i64 %31, %33
  %35 = icmp ne i64 %34, 0
  %36 = zext i1 %35 to i64
  %37 = select i1 %35, i64 1, i64 0
  store i64 %37, ptr %5, align 8
  br label %38

38:                                               ; preds = %25, %14
  %39 = load i64, ptr %5, align 8
  ret i64 %39
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ndes_ks(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  store ptr %1, ptr %4, align 8
  %9 = load i32, ptr %3, align 4
  %10 = icmp eq i32 %9, 1
  br i1 %10, label %20, label %11

11:                                               ; preds = %2
  %12 = load i32, ptr %3, align 4
  %13 = icmp eq i32 %12, 2
  br i1 %13, label %20, label %14

14:                                               ; preds = %11
  %15 = load i32, ptr %3, align 4
  %16 = icmp eq i32 %15, 9
  br i1 %16, label %20, label %17

17:                                               ; preds = %14
  %18 = load i32, ptr %3, align 4
  %19 = icmp eq i32 %18, 16
  br i1 %19, label %20, label %33

20:                                               ; preds = %17, %14, %11, %2
  %21 = load i64, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %22 = load i64, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %23 = and i64 %22, 1
  %24 = shl i64 %23, 28
  %25 = or i64 %21, %24
  %26 = lshr i64 %25, 1
  store i64 %26, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %27 = load i64, ptr @ndes_icd, align 8
  %28 = load i64, ptr @ndes_icd, align 8
  %29 = and i64 %28, 1
  %30 = shl i64 %29, 28
  %31 = or i64 %27, %30
  %32 = lshr i64 %31, 1
  store i64 %32, ptr @ndes_icd, align 8
  br label %54

33:                                               ; preds = %17
  store i32 1, ptr %5, align 4
  br label %34

34:                                               ; preds = %50, %33
  %35 = load i32, ptr %5, align 4
  %36 = icmp sle i32 %35, 2
  br i1 %36, label %37, label %53

37:                                               ; preds = %34
  %38 = load i64, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %39 = load i64, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %40 = and i64 %39, 1
  %41 = shl i64 %40, 28
  %42 = or i64 %38, %41
  %43 = lshr i64 %42, 1
  store i64 %43, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %44 = load i64, ptr @ndes_icd, align 8
  %45 = load i64, ptr @ndes_icd, align 8
  %46 = and i64 %45, 1
  %47 = shl i64 %46, 28
  %48 = or i64 %44, %47
  %49 = lshr i64 %48, 1
  store i64 %49, ptr @ndes_icd, align 8
  br label %50

50:                                               ; preds = %37
  %51 = load i32, ptr %5, align 4
  %52 = add nsw i32 %51, 1
  store i32 %52, ptr %5, align 4
  br label %34, !llvm.loop !15

53:                                               ; preds = %34
  br label %54

54:                                               ; preds = %53, %20
  %55 = load ptr, ptr %4, align 8
  %56 = getelementptr inbounds %struct.NDES_GREAT, ptr %55, i32 0, i32 0
  store i64 0, ptr %56, align 8
  %57 = load ptr, ptr %4, align 8
  %58 = getelementptr inbounds %struct.NDES_GREAT, ptr %57, i32 0, i32 1
  store i64 0, ptr %58, align 8
  %59 = load ptr, ptr %4, align 8
  %60 = getelementptr inbounds %struct.NDES_GREAT, ptr %59, i32 0, i32 2
  store i64 0, ptr %60, align 8
  store i32 16, ptr %6, align 4
  store i32 32, ptr %7, align 4
  store i32 48, ptr %8, align 4
  br label %61

61:                                               ; preds = %131, %54
  %62 = load i32, ptr %6, align 4
  %63 = icmp sge i32 %62, 1
  br i1 %63, label %64, label %138

64:                                               ; preds = %61
  %65 = load ptr, ptr %4, align 8
  %66 = getelementptr inbounds %struct.NDES_GREAT, ptr %65, i32 0, i32 2
  %67 = load i64, ptr %66, align 8
  %68 = shl i64 %67, 1
  %69 = load ptr, ptr %4, align 8
  %70 = getelementptr inbounds %struct.NDES_GREAT, ptr %69, i32 0, i32 2
  store i64 %68, ptr %70, align 8
  %71 = load ptr, ptr %4, align 8
  %72 = getelementptr inbounds %struct.NDES_GREAT, ptr %71, i32 0, i32 2
  %73 = load i64, ptr %72, align 8
  %74 = load i32, ptr %6, align 4
  %75 = sext i32 %74 to i64
  %76 = getelementptr inbounds [49 x i8], ptr @ndes_ipc2, i64 0, i64 %75
  %77 = load i8, ptr %76, align 1
  %78 = sext i8 %77 to i32
  %79 = load i64, ptr @ndes_icd, align 8
  %80 = load i64, ptr getelementptr inbounds ({ i64, i64 }, ptr @ndes_icd, i32 0, i32 1), align 8
  %81 = call i64 @ndes_getbit(i64 %79, i64 %80, i32 noundef %78, i32 noundef 28)
  %82 = trunc i64 %81 to i16
  %83 = zext i16 %82 to i64
  %84 = or i64 %73, %83
  %85 = load ptr, ptr %4, align 8
  %86 = getelementptr inbounds %struct.NDES_GREAT, ptr %85, i32 0, i32 2
  store i64 %84, ptr %86, align 8
  %87 = load ptr, ptr %4, align 8
  %88 = getelementptr inbounds %struct.NDES_GREAT, ptr %87, i32 0, i32 1
  %89 = load i64, ptr %88, align 8
  %90 = shl i64 %89, 1
  %91 = load ptr, ptr %4, align 8
  %92 = getelementptr inbounds %struct.NDES_GREAT, ptr %91, i32 0, i32 1
  store i64 %90, ptr %92, align 8
  %93 = load ptr, ptr %4, align 8
  %94 = getelementptr inbounds %struct.NDES_GREAT, ptr %93, i32 0, i32 1
  %95 = load i64, ptr %94, align 8
  %96 = load i32, ptr %7, align 4
  %97 = sext i32 %96 to i64
  %98 = getelementptr inbounds [49 x i8], ptr @ndes_ipc2, i64 0, i64 %97
  %99 = load i8, ptr %98, align 1
  %100 = sext i8 %99 to i32
  %101 = load i64, ptr @ndes_icd, align 8
  %102 = load i64, ptr getelementptr inbounds ({ i64, i64 }, ptr @ndes_icd, i32 0, i32 1), align 8
  %103 = call i64 @ndes_getbit(i64 %101, i64 %102, i32 noundef %100, i32 noundef 28)
  %104 = trunc i64 %103 to i16
  %105 = zext i16 %104 to i64
  %106 = or i64 %95, %105
  %107 = load ptr, ptr %4, align 8
  %108 = getelementptr inbounds %struct.NDES_GREAT, ptr %107, i32 0, i32 1
  store i64 %106, ptr %108, align 8
  %109 = load ptr, ptr %4, align 8
  %110 = getelementptr inbounds %struct.NDES_GREAT, ptr %109, i32 0, i32 0
  %111 = load i64, ptr %110, align 8
  %112 = shl i64 %111, 1
  %113 = load ptr, ptr %4, align 8
  %114 = getelementptr inbounds %struct.NDES_GREAT, ptr %113, i32 0, i32 0
  store i64 %112, ptr %114, align 8
  %115 = load ptr, ptr %4, align 8
  %116 = getelementptr inbounds %struct.NDES_GREAT, ptr %115, i32 0, i32 0
  %117 = load i64, ptr %116, align 8
  %118 = load i32, ptr %8, align 4
  %119 = sext i32 %118 to i64
  %120 = getelementptr inbounds [49 x i8], ptr @ndes_ipc2, i64 0, i64 %119
  %121 = load i8, ptr %120, align 1
  %122 = sext i8 %121 to i32
  %123 = load i64, ptr @ndes_icd, align 8
  %124 = load i64, ptr getelementptr inbounds ({ i64, i64 }, ptr @ndes_icd, i32 0, i32 1), align 8
  %125 = call i64 @ndes_getbit(i64 %123, i64 %124, i32 noundef %122, i32 noundef 28)
  %126 = trunc i64 %125 to i16
  %127 = zext i16 %126 to i64
  %128 = or i64 %117, %127
  %129 = load ptr, ptr %4, align 8
  %130 = getelementptr inbounds %struct.NDES_GREAT, ptr %129, i32 0, i32 0
  store i64 %128, ptr %130, align 8
  br label %131

131:                                              ; preds = %64
  %132 = load i32, ptr %6, align 4
  %133 = add nsw i32 %132, -1
  store i32 %133, ptr %6, align 4
  %134 = load i32, ptr %7, align 4
  %135 = add nsw i32 %134, -1
  store i32 %135, ptr %7, align 4
  %136 = load i32, ptr %8, align 4
  %137 = add nsw i32 %136, -1
  store i32 %137, ptr %8, align 4
  br label %61, !llvm.loop !16

138:                                              ; preds = %61
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ndes_cyfun(i64 noundef %0, ptr noundef byval(%struct.NDES_GREAT) align 8 %1, ptr noundef %2) #0 {
  %4 = alloca i64, align 8
  %5 = alloca ptr, align 8
  %6 = alloca [16 x i8], align 16
  %7 = alloca %struct.NDES_GREAT, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  %10 = alloca i64, align 8
  %11 = alloca [9 x i8], align 1
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  %17 = alloca i32, align 4
  %18 = alloca i32, align 4
  %19 = alloca ptr, align 8
  store i64 %0, ptr %4, align 8
  store ptr %2, ptr %5, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %6, ptr align 16 @__const.ndes_cyfun.ibin, i64 16, i1 true)
  store ptr @ndes_bit, ptr %19, align 8
  %20 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 0
  store i64 0, ptr %20, align 8
  %21 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 1
  store i64 0, ptr %21, align 8
  %22 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 2
  store i64 0, ptr %22, align 8
  store volatile i32 16, ptr %17, align 4
  store i32 32, ptr %15, align 4
  store i32 48, ptr %16, align 4
  br label %23

23:                                               ; preds = %81, %3
  %24 = load volatile i32, ptr %17, align 4
  %25 = icmp sge i32 %24, 1
  br i1 %25, label %26, label %88

26:                                               ; preds = %23
  %27 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 2
  %28 = load i64, ptr %27, align 8
  %29 = shl i64 %28, 1
  %30 = load ptr, ptr %19, align 8
  %31 = load volatile i32, ptr %17, align 4
  %32 = sext i32 %31 to i64
  %33 = getelementptr inbounds [49 x i64], ptr @ndes_cyfun.iet, i64 0, i64 %32
  %34 = load volatile i64, ptr %33, align 8
  %35 = getelementptr inbounds i64, ptr %30, i64 %34
  %36 = load i64, ptr %35, align 8
  %37 = load i64, ptr %4, align 8
  %38 = and i64 %36, %37
  %39 = icmp ne i64 %38, 0
  %40 = zext i1 %39 to i64
  %41 = select i1 %39, i32 1, i32 0
  %42 = sext i32 %41 to i64
  %43 = or i64 %29, %42
  %44 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 2
  store i64 %43, ptr %44, align 8
  %45 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 1
  %46 = load i64, ptr %45, align 8
  %47 = shl i64 %46, 1
  %48 = load ptr, ptr %19, align 8
  %49 = load i32, ptr %15, align 4
  %50 = sext i32 %49 to i64
  %51 = getelementptr inbounds [49 x i64], ptr @ndes_cyfun.iet, i64 0, i64 %50
  %52 = load volatile i64, ptr %51, align 8
  %53 = getelementptr inbounds i64, ptr %48, i64 %52
  %54 = load i64, ptr %53, align 8
  %55 = load i64, ptr %4, align 8
  %56 = and i64 %54, %55
  %57 = icmp ne i64 %56, 0
  %58 = zext i1 %57 to i64
  %59 = select i1 %57, i32 1, i32 0
  %60 = sext i32 %59 to i64
  %61 = or i64 %47, %60
  %62 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 1
  store i64 %61, ptr %62, align 8
  %63 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 0
  %64 = load i64, ptr %63, align 8
  %65 = shl i64 %64, 1
  %66 = load ptr, ptr %19, align 8
  %67 = load i32, ptr %16, align 4
  %68 = sext i32 %67 to i64
  %69 = getelementptr inbounds [49 x i64], ptr @ndes_cyfun.iet, i64 0, i64 %68
  %70 = load volatile i64, ptr %69, align 8
  %71 = getelementptr inbounds i64, ptr %66, i64 %70
  %72 = load i64, ptr %71, align 8
  %73 = load i64, ptr %4, align 8
  %74 = and i64 %72, %73
  %75 = icmp ne i64 %74, 0
  %76 = zext i1 %75 to i64
  %77 = select i1 %75, i32 1, i32 0
  %78 = sext i32 %77 to i64
  %79 = or i64 %65, %78
  %80 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 0
  store i64 %79, ptr %80, align 8
  br label %81

81:                                               ; preds = %26
  %82 = load volatile i32, ptr %17, align 4
  %83 = add nsw i32 %82, -1
  store volatile i32 %83, ptr %17, align 4
  %84 = load i32, ptr %15, align 4
  %85 = add nsw i32 %84, -1
  store i32 %85, ptr %15, align 4
  %86 = load i32, ptr %16, align 4
  %87 = add nsw i32 %86, -1
  store i32 %87, ptr %16, align 4
  br label %23, !llvm.loop !17

88:                                               ; preds = %23
  %89 = getelementptr inbounds %struct.NDES_GREAT, ptr %1, i32 0, i32 2
  %90 = load i64, ptr %89, align 8
  %91 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 2
  %92 = load i64, ptr %91, align 8
  %93 = xor i64 %92, %90
  store i64 %93, ptr %91, align 8
  %94 = getelementptr inbounds %struct.NDES_GREAT, ptr %1, i32 0, i32 1
  %95 = load i64, ptr %94, align 8
  %96 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 1
  %97 = load i64, ptr %96, align 8
  %98 = xor i64 %97, %95
  store i64 %98, ptr %96, align 8
  %99 = getelementptr inbounds %struct.NDES_GREAT, ptr %1, i32 0, i32 0
  %100 = load i64, ptr %99, align 8
  %101 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 0
  %102 = load i64, ptr %101, align 8
  %103 = xor i64 %102, %100
  store i64 %103, ptr %101, align 8
  %104 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 1
  %105 = load i64, ptr %104, align 8
  %106 = shl i64 %105, 16
  %107 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 2
  %108 = load i64, ptr %107, align 8
  %109 = add i64 %106, %108
  store i64 %109, ptr %9, align 8
  %110 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 0
  %111 = load i64, ptr %110, align 8
  %112 = shl i64 %111, 8
  %113 = getelementptr inbounds %struct.NDES_GREAT, ptr %7, i32 0, i32 1
  %114 = load i64, ptr %113, align 8
  %115 = lshr i64 %114, 8
  %116 = add i64 %112, %115
  store i64 %116, ptr %10, align 8
  store volatile i32 1, ptr %17, align 4
  store i32 5, ptr %16, align 4
  br label %117

117:                                              ; preds = %137, %88
  %118 = load volatile i32, ptr %17, align 4
  %119 = icmp sle i32 %118, 4
  br i1 %119, label %120, label %142

120:                                              ; preds = %117
  %121 = load i64, ptr %9, align 8
  %122 = and i64 %121, 63
  %123 = trunc i64 %122 to i8
  %124 = load volatile i32, ptr %17, align 4
  %125 = sext i32 %124 to i64
  %126 = getelementptr inbounds [9 x i8], ptr %11, i64 0, i64 %125
  store i8 %123, ptr %126, align 1
  %127 = load i64, ptr %10, align 8
  %128 = and i64 %127, 63
  %129 = trunc i64 %128 to i8
  %130 = load i32, ptr %16, align 4
  %131 = sext i32 %130 to i64
  %132 = getelementptr inbounds [9 x i8], ptr %11, i64 0, i64 %131
  store i8 %129, ptr %132, align 1
  %133 = load i64, ptr %9, align 8
  %134 = lshr i64 %133, 6
  store i64 %134, ptr %9, align 8
  %135 = load i64, ptr %10, align 8
  %136 = lshr i64 %135, 6
  store i64 %136, ptr %10, align 8
  br label %137

137:                                              ; preds = %120
  %138 = load volatile i32, ptr %17, align 4
  %139 = add nsw i32 %138, 1
  store volatile i32 %139, ptr %17, align 4
  %140 = load i32, ptr %16, align 4
  %141 = add nsw i32 %140, 1
  store i32 %141, ptr %16, align 4
  br label %117, !llvm.loop !18

142:                                              ; preds = %117
  store i64 0, ptr %8, align 8
  store volatile i32 8, ptr %18, align 4
  br label %143

143:                                              ; preds = %192, %142
  %144 = load volatile i32, ptr %18, align 4
  %145 = icmp sge i32 %144, 1
  br i1 %145, label %146, label %195

146:                                              ; preds = %143
  %147 = load volatile i32, ptr %18, align 4
  %148 = sext i32 %147 to i64
  %149 = getelementptr inbounds [9 x i8], ptr %11, i64 0, i64 %148
  %150 = load i8, ptr %149, align 1
  %151 = sext i8 %150 to i32
  store volatile i32 %151, ptr %17, align 4
  %152 = load volatile i32, ptr %17, align 4
  %153 = and i32 %152, 1
  %154 = shl i32 %153, 1
  %155 = load volatile i32, ptr %17, align 4
  %156 = and i32 %155, 32
  %157 = ashr i32 %156, 5
  %158 = add nsw i32 %154, %157
  store i32 %158, ptr %12, align 4
  %159 = load volatile i32, ptr %17, align 4
  %160 = and i32 %159, 2
  %161 = shl i32 %160, 2
  %162 = load volatile i32, ptr %17, align 4
  %163 = and i32 %162, 4
  %164 = add nsw i32 %161, %163
  %165 = load volatile i32, ptr %17, align 4
  %166 = and i32 %165, 8
  %167 = ashr i32 %166, 2
  %168 = add nsw i32 %164, %167
  %169 = load volatile i32, ptr %17, align 4
  %170 = and i32 %169, 16
  %171 = ashr i32 %170, 4
  %172 = add nsw i32 %168, %171
  store i32 %172, ptr %13, align 4
  %173 = load i32, ptr %13, align 4
  %174 = sext i32 %173 to i64
  %175 = getelementptr inbounds [16 x [4 x [9 x i64]]], ptr @ndes_cyfun.is, i64 0, i64 %174
  %176 = load i32, ptr %12, align 4
  %177 = sext i32 %176 to i64
  %178 = getelementptr inbounds [4 x [9 x i64]], ptr %175, i64 0, i64 %177
  %179 = load volatile i32, ptr %18, align 4
  %180 = sext i32 %179 to i64
  %181 = getelementptr inbounds [9 x i64], ptr %178, i64 0, i64 %180
  %182 = load volatile i64, ptr %181, align 8
  %183 = trunc i64 %182 to i32
  store i32 %183, ptr %14, align 4
  %184 = load i64, ptr %8, align 8
  %185 = shl i64 %184, 4
  %186 = load i32, ptr %14, align 4
  %187 = sext i32 %186 to i64
  %188 = getelementptr inbounds [16 x i8], ptr %6, i64 0, i64 %187
  %189 = load volatile i8, ptr %188, align 1
  %190 = sext i8 %189 to i64
  %191 = or i64 %185, %190
  store i64 %191, ptr %8, align 8
  br label %192

192:                                              ; preds = %146
  %193 = load volatile i32, ptr %18, align 4
  %194 = add nsw i32 %193, -1
  store volatile i32 %194, ptr %18, align 4
  br label %143, !llvm.loop !19

195:                                              ; preds = %143
  %196 = load ptr, ptr %5, align 8
  store i64 0, ptr %196, align 8
  store ptr @ndes_bit, ptr %19, align 8
  store volatile i32 32, ptr %17, align 4
  br label %197

197:                                              ; preds = %205, %195
  %198 = load volatile i32, ptr %17, align 4
  %199 = icmp sge i32 %198, 1
  br i1 %199, label %200, label %208

200:                                              ; preds = %197
  %201 = load ptr, ptr %5, align 8
  %202 = load i64, ptr %201, align 8
  %203 = shl i64 %202, 1
  %204 = load ptr, ptr %5, align 8
  store i64 %203, ptr %204, align 8
  br label %205

205:                                              ; preds = %200
  %206 = load volatile i32, ptr %17, align 4
  %207 = add nsw i32 %206, -1
  store volatile i32 %207, ptr %17, align 4
  br label %197, !llvm.loop !20

208:                                              ; preds = %197
  %209 = load ptr, ptr %19, align 8
  %210 = load volatile i32, ptr %17, align 4
  %211 = sext i32 %210 to i64
  %212 = getelementptr inbounds [33 x i64], ptr @ndes_cyfun.ipp, i64 0, i64 %211
  %213 = load volatile i64, ptr %212, align 8
  %214 = getelementptr inbounds i64, ptr %209, i64 %213
  %215 = load i64, ptr %214, align 8
  %216 = load i64, ptr %8, align 8
  %217 = and i64 %215, %216
  %218 = icmp ne i64 %217, 0
  %219 = zext i1 %218 to i64
  %220 = select i1 %218, i32 1, i32 0
  %221 = sext i32 %220 to i64
  %222 = load ptr, ptr %5, align 8
  %223 = load i64, ptr %222, align 8
  %224 = or i64 %223, %221
  store i64 %224, ptr %222, align 8
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ndes_return() #0 {
  %1 = load i64, ptr getelementptr inbounds (%struct.NDES_IMMENSE, ptr @ndes_icd, i32 0, i32 1), align 8
  %2 = load i64, ptr @ndes_icd, align 8
  %3 = add i64 %1, %2
  %4 = add i64 %3, -8390656
  %5 = icmp ne i64 %4, 0
  %6 = zext i1 %5 to i32
  ret i32 %6
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ndes_main() #0 {
  %1 = load i32, ptr @ndes_isw, align 4
  %2 = load i64, ptr @ndes_inp, align 8
  %3 = load i64, ptr getelementptr inbounds ({ i64, i64 }, ptr @ndes_inp, i32 0, i32 1), align 8
  %4 = load i64, ptr @ndes_key, align 8
  %5 = load i64, ptr getelementptr inbounds ({ i64, i64 }, ptr @ndes_key, i32 0, i32 1), align 8
  call void @ndes_des(i64 %2, i64 %3, i64 %4, i64 %5, ptr noundef @ndes_newkey, i32 noundef %1, ptr noundef @ndes_out)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @ndes_init()
  call void @ndes_main()
  %2 = call i32 @ndes_return()
  ret i32 %2
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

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
!17 = distinct !{!17, !7}
!18 = distinct !{!18, !7}
!19 = distinct !{!19, !7}
!20 = distinct !{!20, !7}
