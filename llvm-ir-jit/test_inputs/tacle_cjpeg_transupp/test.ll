; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.jpeg_compress_struct = type { ptr, ptr, ptr, ptr, i32, i32, ptr, i32, i32, i32, i32, double, i32, i32, i32, ptr, [4 x ptr], [4 x ptr], [4 x ptr], [16 x i8], [16 x i8], [16 x i8], i32, ptr, i32, i32, i32, i32, i32, i32, i32, i32, i32, i8, i8, i8, i16, i16, i32, i32, i32, i32, i32, i32, i32, [4 x ptr], i32, i32, i32, [10 x i32], i32, i32, i32, i32, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, i32 }

@cjpeg_transupp_seed = dso_local global i32 0, align 4
@cjpeg_transupp_dstinfo = dso_local global %struct.jpeg_compress_struct zeroinitializer, align 8
@cjpeg_transupp_input = dso_local global [256 x i8] zeroinitializer, align 16
@cjpeg_transupp_input2 = dso_local global [80 x i8] zeroinitializer, align 16
@cjpeg_transupp_input3 = dso_local global [65 x i8] zeroinitializer, align 16
@cjpeg_transupp_input3_2 = dso_local global [65 x i8] zeroinitializer, align 16
@cjpeg_transupp_input4 = dso_local global [64 x i8] zeroinitializer, align 16
@cjpeg_transupp_input5 = dso_local global [65 x i8] zeroinitializer, align 16
@cjpeg_transupp_input5_2 = dso_local global [65 x i8] zeroinitializer, align 16
@cjpeg_transupp_output_data = dso_local global [512 x i8] zeroinitializer, align 16
@cjpeg_transupp_output_data2 = dso_local global [512 x i8] zeroinitializer, align 16
@cjpeg_transupp_output_data3 = dso_local global [512 x i8] zeroinitializer, align 16
@cjpeg_transupp_output_data4 = dso_local global [512 x i8] zeroinitializer, align 16
@cjpeg_transupp_output_data5 = dso_local global [512 x i8] zeroinitializer, align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_initSeed() #0 {
  store volatile i32 0, ptr @cjpeg_transupp_seed, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local signext i8 @cjpeg_transupp_randomInteger() #0 {
  %1 = load volatile i32, ptr @cjpeg_transupp_seed, align 4
  %2 = mul nsw i32 %1, 133
  %3 = add nsw i32 %2, 81
  %4 = srem i32 %3, 256
  %5 = sub nsw i32 %4, 128
  store volatile i32 %5, ptr @cjpeg_transupp_seed, align 4
  %6 = load volatile i32, ptr @cjpeg_transupp_seed, align 4
  %7 = trunc i32 %6 to i8
  ret i8 %7
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_init() #0 {
  %1 = alloca i32, align 4
  store i32 2, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 41), align 8
  store i32 2, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 42), align 4
  store i32 3, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 13), align 4
  call void @cjpeg_transupp_initSeed()
  store i32 0, ptr %1, align 4
  br label %2

2:                                                ; preds = %10, %0
  %3 = load i32, ptr %1, align 4
  %4 = icmp slt i32 %3, 256
  br i1 %4, label %5, label %13

5:                                                ; preds = %2
  %6 = call signext i8 @cjpeg_transupp_randomInteger()
  %7 = load i32, ptr %1, align 4
  %8 = sext i32 %7 to i64
  %9 = getelementptr inbounds [256 x i8], ptr @cjpeg_transupp_input, i64 0, i64 %8
  store i8 %6, ptr %9, align 1
  br label %10

10:                                               ; preds = %5
  %11 = load i32, ptr %1, align 4
  %12 = add nsw i32 %11, 1
  store i32 %12, ptr %1, align 4
  br label %2, !llvm.loop !6

13:                                               ; preds = %2
  store i32 0, ptr %1, align 4
  br label %14

14:                                               ; preds = %22, %13
  %15 = load i32, ptr %1, align 4
  %16 = icmp slt i32 %15, 80
  br i1 %16, label %17, label %25

17:                                               ; preds = %14
  %18 = call signext i8 @cjpeg_transupp_randomInteger()
  %19 = load i32, ptr %1, align 4
  %20 = sext i32 %19 to i64
  %21 = getelementptr inbounds [80 x i8], ptr @cjpeg_transupp_input2, i64 0, i64 %20
  store i8 %18, ptr %21, align 1
  br label %22

22:                                               ; preds = %17
  %23 = load i32, ptr %1, align 4
  %24 = add nsw i32 %23, 1
  store i32 %24, ptr %1, align 4
  br label %14, !llvm.loop !8

25:                                               ; preds = %14
  store i32 0, ptr %1, align 4
  br label %26

26:                                               ; preds = %34, %25
  %27 = load i32, ptr %1, align 4
  %28 = icmp slt i32 %27, 65
  br i1 %28, label %29, label %37

29:                                               ; preds = %26
  %30 = call signext i8 @cjpeg_transupp_randomInteger()
  %31 = load i32, ptr %1, align 4
  %32 = sext i32 %31 to i64
  %33 = getelementptr inbounds [65 x i8], ptr @cjpeg_transupp_input3, i64 0, i64 %32
  store i8 %30, ptr %33, align 1
  br label %34

34:                                               ; preds = %29
  %35 = load i32, ptr %1, align 4
  %36 = add nsw i32 %35, 1
  store i32 %36, ptr %1, align 4
  br label %26, !llvm.loop !9

37:                                               ; preds = %26
  store i32 0, ptr %1, align 4
  br label %38

38:                                               ; preds = %46, %37
  %39 = load i32, ptr %1, align 4
  %40 = icmp slt i32 %39, 65
  br i1 %40, label %41, label %49

41:                                               ; preds = %38
  %42 = call signext i8 @cjpeg_transupp_randomInteger()
  %43 = load i32, ptr %1, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds [65 x i8], ptr @cjpeg_transupp_input3_2, i64 0, i64 %44
  store i8 %42, ptr %45, align 1
  br label %46

46:                                               ; preds = %41
  %47 = load i32, ptr %1, align 4
  %48 = add nsw i32 %47, 1
  store i32 %48, ptr %1, align 4
  br label %38, !llvm.loop !10

49:                                               ; preds = %38
  store i32 0, ptr %1, align 4
  br label %50

50:                                               ; preds = %58, %49
  %51 = load i32, ptr %1, align 4
  %52 = icmp slt i32 %51, 64
  br i1 %52, label %53, label %61

53:                                               ; preds = %50
  %54 = call signext i8 @cjpeg_transupp_randomInteger()
  %55 = load i32, ptr %1, align 4
  %56 = sext i32 %55 to i64
  %57 = getelementptr inbounds [64 x i8], ptr @cjpeg_transupp_input4, i64 0, i64 %56
  store i8 %54, ptr %57, align 1
  br label %58

58:                                               ; preds = %53
  %59 = load i32, ptr %1, align 4
  %60 = add nsw i32 %59, 1
  store i32 %60, ptr %1, align 4
  br label %50, !llvm.loop !11

61:                                               ; preds = %50
  store i32 0, ptr %1, align 4
  br label %62

62:                                               ; preds = %70, %61
  %63 = load i32, ptr %1, align 4
  %64 = icmp slt i32 %63, 65
  br i1 %64, label %65, label %73

65:                                               ; preds = %62
  %66 = call signext i8 @cjpeg_transupp_randomInteger()
  %67 = load i32, ptr %1, align 4
  %68 = sext i32 %67 to i64
  %69 = getelementptr inbounds [65 x i8], ptr @cjpeg_transupp_input5, i64 0, i64 %68
  store i8 %66, ptr %69, align 1
  br label %70

70:                                               ; preds = %65
  %71 = load i32, ptr %1, align 4
  %72 = add nsw i32 %71, 1
  store i32 %72, ptr %1, align 4
  br label %62, !llvm.loop !12

73:                                               ; preds = %62
  store i32 0, ptr %1, align 4
  br label %74

74:                                               ; preds = %82, %73
  %75 = load i32, ptr %1, align 4
  %76 = icmp slt i32 %75, 65
  br i1 %76, label %77, label %85

77:                                               ; preds = %74
  %78 = call signext i8 @cjpeg_transupp_randomInteger()
  %79 = load i32, ptr %1, align 4
  %80 = sext i32 %79 to i64
  %81 = getelementptr inbounds [65 x i8], ptr @cjpeg_transupp_input5_2, i64 0, i64 %80
  store i8 %78, ptr %81, align 1
  br label %82

82:                                               ; preds = %77
  %83 = load i32, ptr %1, align 4
  %84 = add nsw i32 %83, 1
  store i32 %84, ptr %1, align 4
  br label %74, !llvm.loop !13

85:                                               ; preds = %74
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @cjpeg_transupp_return() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  store i32 0, ptr %2, align 4
  br label %3

3:                                                ; preds = %14, %0
  %4 = load i32, ptr %2, align 4
  %5 = icmp ult i32 %4, 512
  br i1 %5, label %6, label %17

6:                                                ; preds = %3
  %7 = load i32, ptr %2, align 4
  %8 = zext i32 %7 to i64
  %9 = getelementptr inbounds [512 x i8], ptr @cjpeg_transupp_output_data, i64 0, i64 %8
  %10 = load i8, ptr %9, align 1
  %11 = sext i8 %10 to i32
  %12 = load i32, ptr %1, align 4
  %13 = add nsw i32 %12, %11
  store i32 %13, ptr %1, align 4
  br label %14

14:                                               ; preds = %6
  %15 = load i32, ptr %2, align 4
  %16 = add i32 %15, 1
  store i32 %16, ptr %2, align 4
  br label %3, !llvm.loop !14

17:                                               ; preds = %3
  store i32 0, ptr %2, align 4
  br label %18

18:                                               ; preds = %29, %17
  %19 = load i32, ptr %2, align 4
  %20 = icmp ult i32 %19, 512
  br i1 %20, label %21, label %32

21:                                               ; preds = %18
  %22 = load i32, ptr %2, align 4
  %23 = zext i32 %22 to i64
  %24 = getelementptr inbounds [512 x i8], ptr @cjpeg_transupp_output_data2, i64 0, i64 %23
  %25 = load i8, ptr %24, align 1
  %26 = sext i8 %25 to i32
  %27 = load i32, ptr %1, align 4
  %28 = add nsw i32 %27, %26
  store i32 %28, ptr %1, align 4
  br label %29

29:                                               ; preds = %21
  %30 = load i32, ptr %2, align 4
  %31 = add i32 %30, 1
  store i32 %31, ptr %2, align 4
  br label %18, !llvm.loop !15

32:                                               ; preds = %18
  store i32 0, ptr %2, align 4
  br label %33

33:                                               ; preds = %44, %32
  %34 = load i32, ptr %2, align 4
  %35 = icmp ult i32 %34, 512
  br i1 %35, label %36, label %47

36:                                               ; preds = %33
  %37 = load i32, ptr %2, align 4
  %38 = zext i32 %37 to i64
  %39 = getelementptr inbounds [512 x i8], ptr @cjpeg_transupp_output_data3, i64 0, i64 %38
  %40 = load i8, ptr %39, align 1
  %41 = sext i8 %40 to i32
  %42 = load i32, ptr %1, align 4
  %43 = add nsw i32 %42, %41
  store i32 %43, ptr %1, align 4
  br label %44

44:                                               ; preds = %36
  %45 = load i32, ptr %2, align 4
  %46 = add i32 %45, 1
  store i32 %46, ptr %2, align 4
  br label %33, !llvm.loop !16

47:                                               ; preds = %33
  store i32 0, ptr %2, align 4
  br label %48

48:                                               ; preds = %59, %47
  %49 = load i32, ptr %2, align 4
  %50 = icmp ult i32 %49, 512
  br i1 %50, label %51, label %62

51:                                               ; preds = %48
  %52 = load i32, ptr %2, align 4
  %53 = zext i32 %52 to i64
  %54 = getelementptr inbounds [512 x i8], ptr @cjpeg_transupp_output_data4, i64 0, i64 %53
  %55 = load i8, ptr %54, align 1
  %56 = sext i8 %55 to i32
  %57 = load i32, ptr %1, align 4
  %58 = add nsw i32 %57, %56
  store i32 %58, ptr %1, align 4
  br label %59

59:                                               ; preds = %51
  %60 = load i32, ptr %2, align 4
  %61 = add i32 %60, 1
  store i32 %61, ptr %2, align 4
  br label %48, !llvm.loop !17

62:                                               ; preds = %48
  store i32 0, ptr %2, align 4
  br label %63

63:                                               ; preds = %74, %62
  %64 = load i32, ptr %2, align 4
  %65 = icmp ult i32 %64, 512
  br i1 %65, label %66, label %77

66:                                               ; preds = %63
  %67 = load i32, ptr %2, align 4
  %68 = zext i32 %67 to i64
  %69 = getelementptr inbounds [512 x i8], ptr @cjpeg_transupp_output_data5, i64 0, i64 %68
  %70 = load i8, ptr %69, align 1
  %71 = sext i8 %70 to i32
  %72 = load i32, ptr %1, align 4
  %73 = add nsw i32 %72, %71
  store i32 %73, ptr %1, align 4
  br label %74

74:                                               ; preds = %66
  %75 = load i32, ptr %2, align 4
  %76 = add i32 %75, 1
  store i32 %76, ptr %2, align 4
  br label %63, !llvm.loop !18

77:                                               ; preds = %63
  %78 = load i32, ptr %1, align 4
  ret i32 %78
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_do_flip_v(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  %16 = load ptr, ptr %2, align 8
  %17 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %16, i32 0, i32 8
  %18 = load i32, ptr %17, align 4
  %19 = load ptr, ptr %2, align 8
  %20 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %19, i32 0, i32 42
  %21 = load i32, ptr %20, align 4
  %22 = mul nsw i32 %21, 8
  %23 = udiv i32 %18, %22
  store i32 %23, ptr %3, align 4
  store i32 8, ptr %13, align 4
  store i32 19, ptr %14, align 4
  store i32 29, ptr %15, align 4
  store i32 0, ptr %7, align 4
  br label %24

24:                                               ; preds = %112, %1
  %25 = load i32, ptr %7, align 4
  %26 = load ptr, ptr %2, align 8
  %27 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %26, i32 0, i32 13
  %28 = load i32, ptr %27, align 4
  %29 = icmp slt i32 %25, %28
  br i1 %29, label %30, label %115

30:                                               ; preds = %24
  %31 = load i32, ptr %3, align 4
  %32 = load i32, ptr %13, align 4
  %33 = mul i32 %31, %32
  store i32 %33, ptr %4, align 4
  store i32 10, ptr %14, align 4
  store i32 0, ptr %6, align 4
  br label %34

34:                                               ; preds = %107, %30
  %35 = load i32, ptr %6, align 4
  %36 = load i32, ptr %14, align 4
  %37 = icmp ult i32 %35, %36
  br i1 %37, label %38, label %111

38:                                               ; preds = %34
  store i32 0, ptr %10, align 4
  br label %39

39:                                               ; preds = %103, %38
  %40 = load i32, ptr %10, align 4
  %41 = load i32, ptr %13, align 4
  %42 = icmp slt i32 %40, %41
  br i1 %42, label %43, label %106

43:                                               ; preds = %39
  %44 = load i32, ptr %6, align 4
  %45 = load i32, ptr %4, align 4
  %46 = icmp ult i32 %44, %45
  br i1 %46, label %47, label %102

47:                                               ; preds = %43
  store i32 0, ptr %5, align 4
  br label %48

48:                                               ; preds = %98, %47
  %49 = load i32, ptr %5, align 4
  %50 = load i32, ptr %15, align 4
  %51 = icmp ult i32 %49, %50
  br i1 %51, label %52, label %101

52:                                               ; preds = %48
  store ptr @cjpeg_transupp_input, ptr %11, align 8
  store ptr @cjpeg_transupp_output_data, ptr %12, align 8
  store i32 0, ptr %8, align 4
  br label %53

53:                                               ; preds = %94, %52
  %54 = load i32, ptr %8, align 4
  %55 = icmp slt i32 %54, 8
  br i1 %55, label %56, label %97

56:                                               ; preds = %53
  store i32 0, ptr %9, align 4
  br label %57

57:                                               ; preds = %70, %56
  %58 = load i32, ptr %5, align 4
  %59 = load i32, ptr %4, align 4
  %60 = icmp ult i32 %58, %59
  br i1 %60, label %61, label %67

61:                                               ; preds = %57
  %62 = load ptr, ptr %11, align 8
  %63 = getelementptr inbounds i8, ptr %62, i32 1
  store ptr %63, ptr %11, align 8
  %64 = load i8, ptr %62, align 1
  %65 = load ptr, ptr %12, align 8
  %66 = getelementptr inbounds i8, ptr %65, i32 1
  store ptr %66, ptr %12, align 8
  store i8 %64, ptr %65, align 1
  br label %67

67:                                               ; preds = %61, %57
  %68 = load i32, ptr %9, align 4
  %69 = add nsw i32 %68, 1
  store i32 %69, ptr %9, align 4
  br label %70

70:                                               ; preds = %67
  %71 = load i32, ptr %9, align 4
  %72 = icmp slt i32 %71, 8
  br i1 %72, label %57, label %73, !llvm.loop !19

73:                                               ; preds = %70
  store i32 0, ptr %9, align 4
  br label %74

74:                                               ; preds = %90, %73
  %75 = load i32, ptr %5, align 4
  %76 = load i32, ptr %4, align 4
  %77 = icmp ult i32 %75, %76
  br i1 %77, label %78, label %87

78:                                               ; preds = %74
  %79 = load ptr, ptr %11, align 8
  %80 = getelementptr inbounds i8, ptr %79, i32 1
  store ptr %80, ptr %11, align 8
  %81 = load i8, ptr %79, align 1
  %82 = sext i8 %81 to i32
  %83 = sub nsw i32 0, %82
  %84 = trunc i32 %83 to i8
  %85 = load ptr, ptr %12, align 8
  %86 = getelementptr inbounds i8, ptr %85, i32 1
  store ptr %86, ptr %12, align 8
  store i8 %84, ptr %85, align 1
  br label %87

87:                                               ; preds = %78, %74
  %88 = load i32, ptr %9, align 4
  %89 = add nsw i32 %88, 1
  store i32 %89, ptr %9, align 4
  br label %90

90:                                               ; preds = %87
  %91 = load i32, ptr %9, align 4
  %92 = icmp slt i32 %91, 8
  br i1 %92, label %74, label %93, !llvm.loop !20

93:                                               ; preds = %90
  br label %94

94:                                               ; preds = %93
  %95 = load i32, ptr %8, align 4
  %96 = add nsw i32 %95, 2
  store i32 %96, ptr %8, align 4
  br label %53, !llvm.loop !21

97:                                               ; preds = %53
  br label %98

98:                                               ; preds = %97
  %99 = load i32, ptr %5, align 4
  %100 = add i32 %99, 1
  store i32 %100, ptr %5, align 4
  br label %48, !llvm.loop !22

101:                                              ; preds = %48
  br label %102

102:                                              ; preds = %101, %43
  br label %103

103:                                              ; preds = %102
  %104 = load i32, ptr %10, align 4
  %105 = add nsw i32 %104, 1
  store i32 %105, ptr %10, align 4
  br label %39, !llvm.loop !23

106:                                              ; preds = %39
  br label %107

107:                                              ; preds = %106
  %108 = load i32, ptr %13, align 4
  %109 = load i32, ptr %6, align 4
  %110 = add i32 %109, %108
  store i32 %110, ptr %6, align 4
  br label %34, !llvm.loop !24

111:                                              ; preds = %34
  br label %112

112:                                              ; preds = %111
  %113 = load i32, ptr %7, align 4
  %114 = add nsw i32 %113, 1
  store i32 %114, ptr %7, align 4
  store i32 1, ptr %13, align 4
  store i32 15, ptr %15, align 4
  br label %24, !llvm.loop !25

115:                                              ; preds = %24
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_do_rot_90(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  %17 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  %18 = load ptr, ptr %2, align 8
  %19 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %18, i32 0, i32 7
  %20 = load i32, ptr %19, align 8
  %21 = load ptr, ptr %2, align 8
  %22 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %21, i32 0, i32 41
  %23 = load i32, ptr %22, align 8
  %24 = mul nsw i32 %23, 8
  %25 = udiv i32 %20, %24
  store i32 %25, ptr %3, align 4
  store i32 2, ptr %14, align 4
  store i32 8, ptr %15, align 4
  store i32 29, ptr %16, align 4
  store i32 19, ptr %17, align 4
  store i32 0, ptr %7, align 4
  br label %26

26:                                               ; preds = %175, %1
  %27 = load i32, ptr %7, align 4
  %28 = load ptr, ptr %2, align 8
  %29 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %28, i32 0, i32 13
  %30 = load i32, ptr %29, align 4
  %31 = icmp slt i32 %27, %30
  br i1 %31, label %32, label %178

32:                                               ; preds = %26
  %33 = load i32, ptr %3, align 4
  %34 = load i32, ptr %14, align 4
  %35 = mul i32 %33, %34
  store i32 %35, ptr %4, align 4
  store i32 0, ptr %6, align 4
  br label %36

36:                                               ; preds = %170, %32
  %37 = load i32, ptr %6, align 4
  %38 = load i32, ptr %16, align 4
  %39 = icmp ult i32 %37, %38
  br i1 %39, label %40, label %174

40:                                               ; preds = %36
  store i32 0, ptr %11, align 4
  br label %41

41:                                               ; preds = %166, %40
  %42 = load i32, ptr %11, align 4
  %43 = load i32, ptr %15, align 4
  %44 = icmp slt i32 %42, %43
  br i1 %44, label %45, label %169

45:                                               ; preds = %41
  store i32 0, ptr %5, align 4
  br label %46

46:                                               ; preds = %161, %45
  %47 = load i32, ptr %5, align 4
  %48 = load i32, ptr %17, align 4
  %49 = icmp ult i32 %47, %48
  br i1 %49, label %50, label %165

50:                                               ; preds = %46
  store i32 0, ptr %10, align 4
  br label %51

51:                                               ; preds = %157, %50
  %52 = load i32, ptr %10, align 4
  %53 = load i32, ptr %14, align 4
  %54 = icmp slt i32 %52, %53
  br i1 %54, label %55, label %160

55:                                               ; preds = %51
  store ptr @cjpeg_transupp_input2, ptr %12, align 8
  %56 = load i32, ptr %5, align 4
  %57 = load i32, ptr %4, align 4
  %58 = icmp ult i32 %56, %57
  br i1 %58, label %59, label %119

59:                                               ; preds = %55
  store ptr @cjpeg_transupp_output_data2, ptr %13, align 8
  store i32 0, ptr %8, align 4
  br label %60

60:                                               ; preds = %115, %59
  %61 = load i32, ptr %8, align 4
  %62 = icmp slt i32 %61, 8
  br i1 %62, label %63, label %118

63:                                               ; preds = %60
  store i32 0, ptr %9, align 4
  br label %64

64:                                               ; preds = %83, %63
  %65 = load i32, ptr %9, align 4
  %66 = icmp slt i32 %65, 8
  br i1 %66, label %67, label %86

67:                                               ; preds = %64
  %68 = load ptr, ptr %12, align 8
  %69 = load i32, ptr %8, align 4
  %70 = mul nsw i32 %69, 8
  %71 = load i32, ptr %9, align 4
  %72 = add nsw i32 %70, %71
  %73 = sext i32 %72 to i64
  %74 = getelementptr inbounds i8, ptr %68, i64 %73
  %75 = load i8, ptr %74, align 1
  %76 = load ptr, ptr %13, align 8
  %77 = load i32, ptr %9, align 4
  %78 = mul nsw i32 %77, 8
  %79 = load i32, ptr %8, align 4
  %80 = add nsw i32 %78, %79
  %81 = sext i32 %80 to i64
  %82 = getelementptr inbounds i8, ptr %76, i64 %81
  store i8 %75, ptr %82, align 1
  br label %83

83:                                               ; preds = %67
  %84 = load i32, ptr %9, align 4
  %85 = add nsw i32 %84, 1
  store i32 %85, ptr %9, align 4
  br label %64, !llvm.loop !26

86:                                               ; preds = %64
  %87 = load i32, ptr %8, align 4
  %88 = add nsw i32 %87, 1
  store i32 %88, ptr %8, align 4
  store i32 0, ptr %9, align 4
  br label %89

89:                                               ; preds = %111, %86
  %90 = load i32, ptr %9, align 4
  %91 = icmp slt i32 %90, 8
  br i1 %91, label %92, label %114

92:                                               ; preds = %89
  %93 = load ptr, ptr %12, align 8
  %94 = load i32, ptr %8, align 4
  %95 = mul nsw i32 %94, 8
  %96 = load i32, ptr %9, align 4
  %97 = add nsw i32 %95, %96
  %98 = sext i32 %97 to i64
  %99 = getelementptr inbounds i8, ptr %93, i64 %98
  %100 = load i8, ptr %99, align 1
  %101 = sext i8 %100 to i32
  %102 = sub nsw i32 0, %101
  %103 = trunc i32 %102 to i8
  %104 = load ptr, ptr %13, align 8
  %105 = load i32, ptr %9, align 4
  %106 = mul nsw i32 %105, 8
  %107 = load i32, ptr %8, align 4
  %108 = add nsw i32 %106, %107
  %109 = sext i32 %108 to i64
  %110 = getelementptr inbounds i8, ptr %104, i64 %109
  store i8 %103, ptr %110, align 1
  br label %111

111:                                              ; preds = %92
  %112 = load i32, ptr %9, align 4
  %113 = add nsw i32 %112, 1
  store i32 %113, ptr %9, align 4
  br label %89, !llvm.loop !27

114:                                              ; preds = %89
  br label %115

115:                                              ; preds = %114
  %116 = load i32, ptr %8, align 4
  %117 = add nsw i32 %116, 1
  store i32 %117, ptr %8, align 4
  br label %60, !llvm.loop !28

118:                                              ; preds = %60
  br label %156

119:                                              ; preds = %55
  store ptr @cjpeg_transupp_output_data2, ptr %13, align 8
  store i32 0, ptr %8, align 4
  br label %120

120:                                              ; preds = %124, %119
  %121 = load i32, ptr %8, align 4
  %122 = icmp slt i32 %121, 8
  br i1 %122, label %123, label %127

123:                                              ; preds = %120
  store i32 0, ptr %9, align 4
  br label %124

124:                                              ; preds = %123
  %125 = load i32, ptr %8, align 4
  %126 = add nsw i32 %125, 1
  store i32 %126, ptr %8, align 4
  br label %120, !llvm.loop !29

127:                                              ; preds = %120
  br label %128

128:                                              ; preds = %152, %127
  %129 = load i32, ptr %9, align 4
  %130 = icmp slt i32 %129, 8
  br i1 %130, label %131, label %155

131:                                              ; preds = %128
  %132 = load i32, ptr %6, align 4
  %133 = load i32, ptr %4, align 4
  %134 = icmp ult i32 %132, %133
  br i1 %134, label %135, label %151

135:                                              ; preds = %131
  %136 = load ptr, ptr %12, align 8
  %137 = load i32, ptr %8, align 4
  %138 = mul nsw i32 %137, 8
  %139 = load i32, ptr %9, align 4
  %140 = add nsw i32 %138, %139
  %141 = sext i32 %140 to i64
  %142 = getelementptr inbounds i8, ptr %136, i64 %141
  %143 = load i8, ptr %142, align 1
  %144 = load ptr, ptr %13, align 8
  %145 = load i32, ptr %9, align 4
  %146 = mul nsw i32 %145, 8
  %147 = load i32, ptr %8, align 4
  %148 = add nsw i32 %146, %147
  %149 = sext i32 %148 to i64
  %150 = getelementptr inbounds i8, ptr %144, i64 %149
  store i8 %143, ptr %150, align 1
  br label %151

151:                                              ; preds = %135, %131
  br label %152

152:                                              ; preds = %151
  %153 = load i32, ptr %9, align 4
  %154 = add nsw i32 %153, 1
  store i32 %154, ptr %9, align 4
  br label %128, !llvm.loop !30

155:                                              ; preds = %128
  br label %156

156:                                              ; preds = %155, %118
  br label %157

157:                                              ; preds = %156
  %158 = load i32, ptr %10, align 4
  %159 = add nsw i32 %158, 1
  store i32 %159, ptr %10, align 4
  br label %51, !llvm.loop !31

160:                                              ; preds = %51
  br label %161

161:                                              ; preds = %160
  %162 = load i32, ptr %14, align 4
  %163 = load i32, ptr %5, align 4
  %164 = add i32 %163, %162
  store i32 %164, ptr %5, align 4
  br label %46, !llvm.loop !32

165:                                              ; preds = %46
  br label %166

166:                                              ; preds = %165
  %167 = load i32, ptr %11, align 4
  %168 = add nsw i32 %167, 1
  store i32 %168, ptr %11, align 4
  br label %41, !llvm.loop !33

169:                                              ; preds = %41
  br label %170

170:                                              ; preds = %169
  %171 = load i32, ptr %15, align 4
  %172 = load i32, ptr %6, align 4
  %173 = add i32 %172, %171
  store i32 %173, ptr %6, align 4
  br label %36, !llvm.loop !34

174:                                              ; preds = %36
  br label %175

175:                                              ; preds = %174
  %176 = load i32, ptr %7, align 4
  %177 = add nsw i32 %176, 1
  store i32 %177, ptr %7, align 4
  store i32 1, ptr %15, align 4
  store i32 1, ptr %14, align 4
  store i32 15, ptr %16, align 4
  store i32 10, ptr %17, align 4
  br label %26, !llvm.loop !35

178:                                              ; preds = %26
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_do_rot_270(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  %17 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  %18 = load ptr, ptr %2, align 8
  %19 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %18, i32 0, i32 8
  %20 = load i32, ptr %19, align 4
  %21 = load ptr, ptr %2, align 8
  %22 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %21, i32 0, i32 42
  %23 = load i32, ptr %22, align 4
  %24 = mul nsw i32 %23, 8
  %25 = udiv i32 %20, %24
  store i32 %25, ptr %3, align 4
  store i32 2, ptr %14, align 4
  store i32 8, ptr %15, align 4
  store i32 29, ptr %16, align 4
  store i32 19, ptr %17, align 4
  store i32 0, ptr %7, align 4
  br label %26

26:                                               ; preds = %167, %1
  %27 = load i32, ptr %7, align 4
  %28 = load ptr, ptr %2, align 8
  %29 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %28, i32 0, i32 13
  %30 = load i32, ptr %29, align 4
  %31 = icmp slt i32 %27, %30
  br i1 %31, label %32, label %170

32:                                               ; preds = %26
  %33 = load i32, ptr %3, align 4
  %34 = load i32, ptr %15, align 4
  %35 = mul i32 %33, %34
  store i32 %35, ptr %4, align 4
  store i32 0, ptr %6, align 4
  br label %36

36:                                               ; preds = %162, %32
  %37 = load i32, ptr %6, align 4
  %38 = load i32, ptr %16, align 4
  %39 = icmp ult i32 %37, %38
  br i1 %39, label %40, label %166

40:                                               ; preds = %36
  store i32 0, ptr %11, align 4
  br label %41

41:                                               ; preds = %158, %40
  %42 = load i32, ptr %11, align 4
  %43 = load i32, ptr %15, align 4
  %44 = icmp slt i32 %42, %43
  br i1 %44, label %45, label %161

45:                                               ; preds = %41
  store i32 0, ptr %5, align 4
  br label %46

46:                                               ; preds = %153, %45
  %47 = load i32, ptr %5, align 4
  %48 = load i32, ptr %17, align 4
  %49 = icmp ult i32 %47, %48
  br i1 %49, label %50, label %157

50:                                               ; preds = %46
  store i32 0, ptr %10, align 4
  br label %51

51:                                               ; preds = %149, %50
  %52 = load i32, ptr %10, align 4
  %53 = load i32, ptr %14, align 4
  %54 = icmp slt i32 %52, %53
  br i1 %54, label %55, label %152

55:                                               ; preds = %51
  store ptr @cjpeg_transupp_output_data3, ptr %13, align 8
  %56 = load i32, ptr %6, align 4
  %57 = load i32, ptr %4, align 4
  %58 = icmp ult i32 %56, %57
  br i1 %58, label %59, label %111

59:                                               ; preds = %55
  store ptr @cjpeg_transupp_input3, ptr %12, align 8
  store i32 0, ptr %8, align 4
  br label %60

60:                                               ; preds = %107, %59
  %61 = load i32, ptr %8, align 4
  %62 = icmp slt i32 %61, 8
  br i1 %62, label %63, label %110

63:                                               ; preds = %60
  store i32 0, ptr %9, align 4
  br label %64

64:                                               ; preds = %103, %63
  %65 = load i32, ptr %9, align 4
  %66 = icmp slt i32 %65, 8
  br i1 %66, label %67, label %106

67:                                               ; preds = %64
  %68 = load ptr, ptr %12, align 8
  %69 = load i32, ptr %8, align 4
  %70 = mul nsw i32 %69, 8
  %71 = load i32, ptr %9, align 4
  %72 = add nsw i32 %70, %71
  %73 = sext i32 %72 to i64
  %74 = getelementptr inbounds i8, ptr %68, i64 %73
  %75 = load i8, ptr %74, align 1
  %76 = load ptr, ptr %13, align 8
  %77 = load i32, ptr %9, align 4
  %78 = mul nsw i32 %77, 8
  %79 = load i32, ptr %8, align 4
  %80 = add nsw i32 %78, %79
  %81 = sext i32 %80 to i64
  %82 = getelementptr inbounds i8, ptr %76, i64 %81
  store i8 %75, ptr %82, align 1
  %83 = load i32, ptr %9, align 4
  %84 = add nsw i32 %83, 1
  store i32 %84, ptr %9, align 4
  %85 = load ptr, ptr %12, align 8
  %86 = load i32, ptr %8, align 4
  %87 = mul nsw i32 %86, 8
  %88 = load i32, ptr %9, align 4
  %89 = add nsw i32 %87, %88
  %90 = sext i32 %89 to i64
  %91 = getelementptr inbounds i8, ptr %85, i64 %90
  %92 = load i8, ptr %91, align 1
  %93 = sext i8 %92 to i32
  %94 = sub nsw i32 0, %93
  %95 = trunc i32 %94 to i8
  %96 = load ptr, ptr %13, align 8
  %97 = load i32, ptr %9, align 4
  %98 = mul nsw i32 %97, 8
  %99 = load i32, ptr %8, align 4
  %100 = add nsw i32 %98, %99
  %101 = sext i32 %100 to i64
  %102 = getelementptr inbounds i8, ptr %96, i64 %101
  store i8 %95, ptr %102, align 1
  br label %103

103:                                              ; preds = %67
  %104 = load i32, ptr %9, align 4
  %105 = add nsw i32 %104, 1
  store i32 %105, ptr %9, align 4
  br label %64, !llvm.loop !36

106:                                              ; preds = %64
  br label %107

107:                                              ; preds = %106
  %108 = load i32, ptr %8, align 4
  %109 = add nsw i32 %108, 1
  store i32 %109, ptr %8, align 4
  br label %60, !llvm.loop !37

110:                                              ; preds = %60
  br label %148

111:                                              ; preds = %55
  store ptr @cjpeg_transupp_input3_2, ptr %12, align 8
  store i32 0, ptr %8, align 4
  br label %112

112:                                              ; preds = %116, %111
  %113 = load i32, ptr %8, align 4
  %114 = icmp slt i32 %113, 8
  br i1 %114, label %115, label %119

115:                                              ; preds = %112
  store i32 0, ptr %9, align 4
  br label %116

116:                                              ; preds = %115
  %117 = load i32, ptr %8, align 4
  %118 = add nsw i32 %117, 1
  store i32 %118, ptr %8, align 4
  br label %112, !llvm.loop !38

119:                                              ; preds = %112
  br label %120

120:                                              ; preds = %144, %119
  %121 = load i32, ptr %9, align 4
  %122 = icmp slt i32 %121, 8
  br i1 %122, label %123, label %147

123:                                              ; preds = %120
  %124 = load i32, ptr %6, align 4
  %125 = load i32, ptr %4, align 4
  %126 = icmp ult i32 %124, %125
  br i1 %126, label %127, label %143

127:                                              ; preds = %123
  %128 = load ptr, ptr %12, align 8
  %129 = load i32, ptr %8, align 4
  %130 = mul nsw i32 %129, 8
  %131 = load i32, ptr %9, align 4
  %132 = add nsw i32 %130, %131
  %133 = sext i32 %132 to i64
  %134 = getelementptr inbounds i8, ptr %128, i64 %133
  %135 = load i8, ptr %134, align 1
  %136 = load ptr, ptr %13, align 8
  %137 = load i32, ptr %9, align 4
  %138 = mul nsw i32 %137, 8
  %139 = load i32, ptr %8, align 4
  %140 = add nsw i32 %138, %139
  %141 = sext i32 %140 to i64
  %142 = getelementptr inbounds i8, ptr %136, i64 %141
  store i8 %135, ptr %142, align 1
  br label %143

143:                                              ; preds = %127, %123
  br label %144

144:                                              ; preds = %143
  %145 = load i32, ptr %9, align 4
  %146 = add nsw i32 %145, 1
  store i32 %146, ptr %9, align 4
  br label %120, !llvm.loop !39

147:                                              ; preds = %120
  br label %148

148:                                              ; preds = %147, %110
  br label %149

149:                                              ; preds = %148
  %150 = load i32, ptr %10, align 4
  %151 = add nsw i32 %150, 1
  store i32 %151, ptr %10, align 4
  br label %51, !llvm.loop !40

152:                                              ; preds = %51
  br label %153

153:                                              ; preds = %152
  %154 = load i32, ptr %14, align 4
  %155 = load i32, ptr %5, align 4
  %156 = add i32 %155, %154
  store i32 %156, ptr %5, align 4
  br label %46, !llvm.loop !41

157:                                              ; preds = %46
  br label %158

158:                                              ; preds = %157
  %159 = load i32, ptr %11, align 4
  %160 = add nsw i32 %159, 1
  store i32 %160, ptr %11, align 4
  br label %41, !llvm.loop !42

161:                                              ; preds = %41
  br label %162

162:                                              ; preds = %161
  %163 = load i32, ptr %15, align 4
  %164 = load i32, ptr %6, align 4
  %165 = add i32 %164, %163
  store i32 %165, ptr %6, align 4
  br label %36, !llvm.loop !43

166:                                              ; preds = %36
  br label %167

167:                                              ; preds = %166
  %168 = load i32, ptr %7, align 4
  %169 = add nsw i32 %168, 1
  store i32 %169, ptr %7, align 4
  store i32 1, ptr %15, align 4
  store i32 1, ptr %14, align 4
  store i32 15, ptr %16, align 4
  store i32 10, ptr %17, align 4
  br label %26, !llvm.loop !44

170:                                              ; preds = %26
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_do_rot_180(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca ptr, align 8
  %14 = alloca ptr, align 8
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  %17 = alloca i32, align 4
  %18 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  store i32 2, ptr %15, align 4
  store i32 8, ptr %16, align 4
  store i32 29, ptr %17, align 4
  store i32 19, ptr %18, align 4
  %19 = load ptr, ptr %2, align 8
  %20 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %19, i32 0, i32 7
  %21 = load i32, ptr %20, align 8
  %22 = load ptr, ptr %2, align 8
  %23 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %22, i32 0, i32 41
  %24 = load i32, ptr %23, align 8
  %25 = mul nsw i32 %24, 8
  %26 = udiv i32 %21, %25
  store i32 %26, ptr %3, align 4
  %27 = load ptr, ptr %2, align 8
  %28 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %27, i32 0, i32 8
  %29 = load i32, ptr %28, align 4
  %30 = load ptr, ptr %2, align 8
  %31 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %30, i32 0, i32 42
  %32 = load i32, ptr %31, align 4
  %33 = mul nsw i32 %32, 8
  %34 = udiv i32 %29, %33
  store i32 %34, ptr %4, align 4
  store i32 0, ptr %9, align 4
  br label %35

35:                                               ; preds = %241, %1
  %36 = load i32, ptr %9, align 4
  %37 = load ptr, ptr %2, align 8
  %38 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %37, i32 0, i32 13
  %39 = load i32, ptr %38, align 4
  %40 = icmp slt i32 %36, %39
  br i1 %40, label %41, label %244

41:                                               ; preds = %35
  %42 = load i32, ptr %3, align 4
  %43 = load i32, ptr %15, align 4
  %44 = mul i32 %42, %43
  store i32 %44, ptr %5, align 4
  %45 = load i32, ptr %4, align 4
  %46 = load i32, ptr %16, align 4
  %47 = mul i32 %45, %46
  store i32 %47, ptr %6, align 4
  store i32 0, ptr %8, align 4
  br label %48

48:                                               ; preds = %236, %41
  %49 = load i32, ptr %8, align 4
  %50 = load i32, ptr %18, align 4
  %51 = icmp ult i32 %49, %50
  br i1 %51, label %52, label %240

52:                                               ; preds = %48
  store i32 0, ptr %12, align 4
  br label %53

53:                                               ; preds = %232, %52
  %54 = load i32, ptr %12, align 4
  %55 = load i32, ptr %16, align 4
  %56 = icmp slt i32 %54, %55
  br i1 %56, label %57, label %235

57:                                               ; preds = %53
  %58 = load i32, ptr %8, align 4
  %59 = load i32, ptr %6, align 4
  %60 = icmp ult i32 %58, %59
  br i1 %60, label %61, label %177

61:                                               ; preds = %57
  store i32 0, ptr %7, align 4
  br label %62

62:                                               ; preds = %127, %61
  %63 = load i32, ptr %7, align 4
  %64 = load i32, ptr %5, align 4
  %65 = icmp ult i32 %63, %64
  br i1 %65, label %66, label %130

66:                                               ; preds = %62
  store ptr @cjpeg_transupp_output_data4, ptr %14, align 8
  store ptr @cjpeg_transupp_input4, ptr %13, align 8
  store i32 0, ptr %10, align 4
  br label %67

67:                                               ; preds = %123, %66
  %68 = load i32, ptr %10, align 4
  %69 = icmp slt i32 %68, 8
  br i1 %69, label %70, label %126

70:                                               ; preds = %67
  store i32 0, ptr %11, align 4
  br label %71

71:                                               ; preds = %93, %70
  %72 = load i32, ptr %11, align 4
  %73 = icmp slt i32 %72, 8
  br i1 %73, label %74, label %96

74:                                               ; preds = %71
  %75 = load i32, ptr %7, align 4
  %76 = load i32, ptr %6, align 4
  %77 = icmp ult i32 %75, %76
  br i1 %77, label %78, label %92

78:                                               ; preds = %74
  %79 = load ptr, ptr %13, align 8
  %80 = getelementptr inbounds i8, ptr %79, i32 1
  store ptr %80, ptr %13, align 8
  %81 = load i8, ptr %79, align 1
  %82 = load ptr, ptr %14, align 8
  %83 = getelementptr inbounds i8, ptr %82, i32 1
  store ptr %83, ptr %14, align 8
  store i8 %81, ptr %82, align 1
  %84 = load ptr, ptr %13, align 8
  %85 = getelementptr inbounds i8, ptr %84, i32 1
  store ptr %85, ptr %13, align 8
  %86 = load i8, ptr %84, align 1
  %87 = sext i8 %86 to i32
  %88 = sub nsw i32 0, %87
  %89 = trunc i32 %88 to i8
  %90 = load ptr, ptr %14, align 8
  %91 = getelementptr inbounds i8, ptr %90, i32 1
  store ptr %91, ptr %14, align 8
  store i8 %89, ptr %90, align 1
  br label %92

92:                                               ; preds = %78, %74
  br label %93

93:                                               ; preds = %92
  %94 = load i32, ptr %11, align 4
  %95 = add nsw i32 %94, 2
  store i32 %95, ptr %11, align 4
  br label %71, !llvm.loop !45

96:                                               ; preds = %71
  store i32 0, ptr %11, align 4
  br label %97

97:                                               ; preds = %119, %96
  %98 = load i32, ptr %11, align 4
  %99 = icmp slt i32 %98, 8
  br i1 %99, label %100, label %122

100:                                              ; preds = %97
  %101 = load i32, ptr %7, align 4
  %102 = load i32, ptr %6, align 4
  %103 = icmp ult i32 %101, %102
  br i1 %103, label %104, label %118

104:                                              ; preds = %100
  %105 = load ptr, ptr %13, align 8
  %106 = getelementptr inbounds i8, ptr %105, i32 1
  store ptr %106, ptr %13, align 8
  %107 = load i8, ptr %105, align 1
  %108 = sext i8 %107 to i32
  %109 = sub nsw i32 0, %108
  %110 = trunc i32 %109 to i8
  %111 = load ptr, ptr %14, align 8
  %112 = getelementptr inbounds i8, ptr %111, i32 1
  store ptr %112, ptr %14, align 8
  store i8 %110, ptr %111, align 1
  %113 = load ptr, ptr %13, align 8
  %114 = getelementptr inbounds i8, ptr %113, i32 1
  store ptr %114, ptr %13, align 8
  %115 = load i8, ptr %113, align 1
  %116 = load ptr, ptr %14, align 8
  %117 = getelementptr inbounds i8, ptr %116, i32 1
  store ptr %117, ptr %14, align 8
  store i8 %115, ptr %116, align 1
  br label %118

118:                                              ; preds = %104, %100
  br label %119

119:                                              ; preds = %118
  %120 = load i32, ptr %11, align 4
  %121 = add nsw i32 %120, 2
  store i32 %121, ptr %11, align 4
  br label %97, !llvm.loop !46

122:                                              ; preds = %97
  br label %123

123:                                              ; preds = %122
  %124 = load i32, ptr %10, align 4
  %125 = add nsw i32 %124, 2
  store i32 %125, ptr %10, align 4
  br label %67, !llvm.loop !47

126:                                              ; preds = %67
  br label %127

127:                                              ; preds = %126
  %128 = load i32, ptr %7, align 4
  %129 = add i32 %128, 1
  store i32 %129, ptr %7, align 4
  br label %62, !llvm.loop !48

130:                                              ; preds = %62
  br label %131

131:                                              ; preds = %173, %130
  %132 = load i32, ptr %7, align 4
  %133 = load i32, ptr %17, align 4
  %134 = icmp ult i32 %132, %133
  br i1 %134, label %135, label %176

135:                                              ; preds = %131
  store ptr @cjpeg_transupp_output_data4, ptr %14, align 8
  store ptr @cjpeg_transupp_input4, ptr %13, align 8
  store i32 0, ptr %10, align 4
  br label %136

136:                                              ; preds = %169, %135
  %137 = load i32, ptr %10, align 4
  %138 = icmp slt i32 %137, 8
  br i1 %138, label %139, label %172

139:                                              ; preds = %136
  store i32 0, ptr %11, align 4
  br label %140

140:                                              ; preds = %149, %139
  %141 = load i32, ptr %11, align 4
  %142 = icmp slt i32 %141, 8
  br i1 %142, label %143, label %152

143:                                              ; preds = %140
  %144 = load ptr, ptr %13, align 8
  %145 = getelementptr inbounds i8, ptr %144, i32 1
  store ptr %145, ptr %13, align 8
  %146 = load i8, ptr %144, align 1
  %147 = load ptr, ptr %14, align 8
  %148 = getelementptr inbounds i8, ptr %147, i32 1
  store ptr %148, ptr %14, align 8
  store i8 %146, ptr %147, align 1
  br label %149

149:                                              ; preds = %143
  %150 = load i32, ptr %11, align 4
  %151 = add nsw i32 %150, 1
  store i32 %151, ptr %11, align 4
  br label %140, !llvm.loop !49

152:                                              ; preds = %140
  store i32 0, ptr %11, align 4
  br label %153

153:                                              ; preds = %165, %152
  %154 = load i32, ptr %11, align 4
  %155 = icmp slt i32 %154, 8
  br i1 %155, label %156, label %168

156:                                              ; preds = %153
  %157 = load ptr, ptr %13, align 8
  %158 = getelementptr inbounds i8, ptr %157, i32 1
  store ptr %158, ptr %13, align 8
  %159 = load i8, ptr %157, align 1
  %160 = sext i8 %159 to i32
  %161 = sub nsw i32 0, %160
  %162 = trunc i32 %161 to i8
  %163 = load ptr, ptr %14, align 8
  %164 = getelementptr inbounds i8, ptr %163, i32 1
  store ptr %164, ptr %14, align 8
  store i8 %162, ptr %163, align 1
  br label %165

165:                                              ; preds = %156
  %166 = load i32, ptr %11, align 4
  %167 = add nsw i32 %166, 1
  store i32 %167, ptr %11, align 4
  br label %153, !llvm.loop !50

168:                                              ; preds = %153
  br label %169

169:                                              ; preds = %168
  %170 = load i32, ptr %10, align 4
  %171 = add nsw i32 %170, 2
  store i32 %171, ptr %10, align 4
  br label %136, !llvm.loop !51

172:                                              ; preds = %136
  br label %173

173:                                              ; preds = %172
  %174 = load i32, ptr %7, align 4
  %175 = add i32 %174, 1
  store i32 %175, ptr %7, align 4
  br label %131, !llvm.loop !52

176:                                              ; preds = %131
  br label %231

177:                                              ; preds = %57
  store i32 0, ptr %7, align 4
  br label %178

178:                                              ; preds = %205, %177
  store ptr @cjpeg_transupp_output_data4, ptr %14, align 8
  store ptr @cjpeg_transupp_input4, ptr %13, align 8
  store i32 0, ptr %10, align 4
  br label %179

179:                                              ; preds = %182, %178
  %180 = load i32, ptr %10, align 4
  %181 = icmp slt i32 %180, 64
  br i1 %181, label %182, label %200

182:                                              ; preds = %179
  %183 = load ptr, ptr %13, align 8
  %184 = getelementptr inbounds i8, ptr %183, i32 1
  store ptr %184, ptr %13, align 8
  %185 = load i8, ptr %183, align 1
  %186 = load ptr, ptr %14, align 8
  %187 = getelementptr inbounds i8, ptr %186, i32 1
  store ptr %187, ptr %14, align 8
  store i8 %185, ptr %186, align 1
  %188 = load ptr, ptr %13, align 8
  %189 = getelementptr inbounds i8, ptr %188, i32 1
  store ptr %189, ptr %13, align 8
  %190 = load i8, ptr %188, align 1
  %191 = sext i8 %190 to i32
  %192 = sub nsw i32 0, %191
  %193 = trunc i32 %192 to i8
  %194 = load ptr, ptr %14, align 8
  %195 = getelementptr inbounds i8, ptr %194, i32 1
  store ptr %195, ptr %14, align 8
  store i8 %193, ptr %194, align 1
  %196 = load i32, ptr %10, align 4
  %197 = add nsw i32 %196, 2
  store i32 %197, ptr %10, align 4
  %198 = load ptr, ptr %14, align 8
  %199 = getelementptr inbounds i8, ptr %198, i64 0
  store ptr %199, ptr %14, align 8
  br label %179, !llvm.loop !53

200:                                              ; preds = %179
  %201 = load i32, ptr %7, align 4
  %202 = add i32 %201, 1
  store i32 %202, ptr %7, align 4
  %203 = load ptr, ptr %14, align 8
  %204 = getelementptr inbounds i8, ptr %203, i64 0
  store ptr %204, ptr %14, align 8
  br label %205

205:                                              ; preds = %200
  %206 = load i32, ptr %7, align 4
  %207 = load i32, ptr %5, align 4
  %208 = icmp ult i32 %206, %207
  br i1 %208, label %178, label %209, !llvm.loop !54

209:                                              ; preds = %205
  br label %210

210:                                              ; preds = %227, %209
  %211 = load i32, ptr %7, align 4
  %212 = load i32, ptr %17, align 4
  %213 = icmp ult i32 %211, %212
  br i1 %213, label %214, label %230

214:                                              ; preds = %210
  store ptr @cjpeg_transupp_output_data4, ptr %14, align 8
  store ptr @cjpeg_transupp_input4, ptr %13, align 8
  br label %215

215:                                              ; preds = %223, %214
  %216 = load ptr, ptr %13, align 8
  %217 = getelementptr inbounds i8, ptr %216, i32 1
  store ptr %217, ptr %13, align 8
  %218 = load i8, ptr %216, align 1
  %219 = load ptr, ptr %14, align 8
  %220 = getelementptr inbounds i8, ptr %219, i32 1
  store ptr %220, ptr %14, align 8
  store i8 %218, ptr %219, align 1
  %221 = load i32, ptr %10, align 4
  %222 = add nsw i32 %221, 1
  store i32 %222, ptr %10, align 4
  br label %223

223:                                              ; preds = %215
  %224 = load i32, ptr %10, align 4
  %225 = icmp slt i32 %224, 64
  br i1 %225, label %215, label %226, !llvm.loop !55

226:                                              ; preds = %223
  br label %227

227:                                              ; preds = %226
  %228 = load i32, ptr %7, align 4
  %229 = add i32 %228, 1
  store i32 %229, ptr %7, align 4
  br label %210, !llvm.loop !56

230:                                              ; preds = %210
  br label %231

231:                                              ; preds = %230, %176
  br label %232

232:                                              ; preds = %231
  %233 = load i32, ptr %12, align 4
  %234 = add nsw i32 %233, 1
  store i32 %234, ptr %12, align 4
  br label %53, !llvm.loop !57

235:                                              ; preds = %53
  br label %236

236:                                              ; preds = %235
  %237 = load i32, ptr %16, align 4
  %238 = load i32, ptr %8, align 4
  %239 = add i32 %238, %237
  store i32 %239, ptr %8, align 4
  br label %48, !llvm.loop !58

240:                                              ; preds = %48
  br label %241

241:                                              ; preds = %240
  %242 = load i32, ptr %9, align 4
  %243 = add nsw i32 %242, 1
  store i32 %243, ptr %9, align 4
  store i32 1, ptr %16, align 4
  store i32 1, ptr %15, align 4
  store i32 15, ptr %17, align 4
  store i32 10, ptr %18, align 4
  br label %35, !llvm.loop !59

244:                                              ; preds = %35
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_do_transverse(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca ptr, align 8
  %15 = alloca ptr, align 8
  %16 = alloca i32, align 4
  %17 = alloca i32, align 4
  %18 = alloca i32, align 4
  %19 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  store i32 2, ptr %16, align 4
  store i32 8, ptr %17, align 4
  store i32 29, ptr %18, align 4
  store i32 19, ptr %19, align 4
  %20 = load ptr, ptr %2, align 8
  %21 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %20, i32 0, i32 7
  %22 = load i32, ptr %21, align 8
  %23 = load ptr, ptr %2, align 8
  %24 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %23, i32 0, i32 41
  %25 = load i32, ptr %24, align 8
  %26 = mul nsw i32 %25, 8
  %27 = udiv i32 %22, %26
  store i32 %27, ptr %3, align 4
  %28 = load ptr, ptr %2, align 8
  %29 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %28, i32 0, i32 8
  %30 = load i32, ptr %29, align 4
  %31 = load ptr, ptr %2, align 8
  %32 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %31, i32 0, i32 42
  %33 = load i32, ptr %32, align 4
  %34 = mul nsw i32 %33, 8
  %35 = udiv i32 %30, %34
  store i32 %35, ptr %4, align 4
  store i32 0, ptr %9, align 4
  br label %36

36:                                               ; preds = %355, %1
  %37 = load i32, ptr %9, align 4
  %38 = load ptr, ptr %2, align 8
  %39 = getelementptr inbounds %struct.jpeg_compress_struct, ptr %38, i32 0, i32 13
  %40 = load i32, ptr %39, align 4
  %41 = icmp slt i32 %37, %40
  br i1 %41, label %42, label %358

42:                                               ; preds = %36
  %43 = load i32, ptr %3, align 4
  %44 = load i32, ptr %16, align 4
  %45 = mul i32 %43, %44
  store i32 %45, ptr %5, align 4
  %46 = load i32, ptr %4, align 4
  %47 = load i32, ptr %17, align 4
  %48 = mul i32 %46, %47
  store i32 %48, ptr %6, align 4
  store i32 0, ptr %8, align 4
  br label %49

49:                                               ; preds = %350, %42
  %50 = load i32, ptr %8, align 4
  %51 = load i32, ptr %18, align 4
  %52 = icmp ult i32 %50, %51
  br i1 %52, label %53, label %354

53:                                               ; preds = %49
  store i32 0, ptr %13, align 4
  br label %54

54:                                               ; preds = %345, %53
  store i32 0, ptr %7, align 4
  br label %55

55:                                               ; preds = %338, %54
  store i32 0, ptr %12, align 4
  br label %56

56:                                               ; preds = %334, %55
  %57 = load i32, ptr %12, align 4
  %58 = load i32, ptr %16, align 4
  %59 = icmp slt i32 %57, %58
  br i1 %59, label %60, label %337

60:                                               ; preds = %56
  %61 = load i32, ptr %8, align 4
  %62 = load i32, ptr %6, align 4
  %63 = icmp ult i32 %61, %62
  br i1 %63, label %64, label %233

64:                                               ; preds = %60
  store ptr @cjpeg_transupp_input5, ptr %14, align 8
  %65 = load i32, ptr %7, align 4
  %66 = load i32, ptr %5, align 4
  %67 = icmp ult i32 %65, %66
  br i1 %67, label %68, label %175

68:                                               ; preds = %64
  store ptr @cjpeg_transupp_output_data5, ptr %15, align 8
  store i32 0, ptr %10, align 4
  br label %69

69:                                               ; preds = %171, %68
  %70 = load i32, ptr %10, align 4
  %71 = icmp slt i32 %70, 8
  br i1 %71, label %72, label %174

72:                                               ; preds = %69
  store i32 0, ptr %11, align 4
  br label %73

73:                                               ; preds = %117, %72
  %74 = load i32, ptr %11, align 4
  %75 = icmp slt i32 %74, 8
  br i1 %75, label %76, label %120

76:                                               ; preds = %73
  %77 = load i32, ptr %8, align 4
  %78 = load i32, ptr %5, align 4
  %79 = icmp ult i32 %77, %78
  br i1 %79, label %80, label %96

80:                                               ; preds = %76
  %81 = load ptr, ptr %14, align 8
  %82 = load i32, ptr %10, align 4
  %83 = mul nsw i32 %82, 8
  %84 = load i32, ptr %11, align 4
  %85 = add nsw i32 %83, %84
  %86 = sext i32 %85 to i64
  %87 = getelementptr inbounds i8, ptr %81, i64 %86
  %88 = load i8, ptr %87, align 1
  %89 = load ptr, ptr %15, align 8
  %90 = load i32, ptr %11, align 4
  %91 = mul nsw i32 %90, 8
  %92 = load i32, ptr %10, align 4
  %93 = add nsw i32 %91, %92
  %94 = sext i32 %93 to i64
  %95 = getelementptr inbounds i8, ptr %89, i64 %94
  store i8 %88, ptr %95, align 1
  br label %96

96:                                               ; preds = %80, %76
  %97 = load i32, ptr %11, align 4
  %98 = add nsw i32 %97, 1
  store i32 %98, ptr %11, align 4
  %99 = load ptr, ptr %14, align 8
  %100 = load i32, ptr %10, align 4
  %101 = mul nsw i32 %100, 8
  %102 = load i32, ptr %11, align 4
  %103 = add nsw i32 %101, %102
  %104 = sext i32 %103 to i64
  %105 = getelementptr inbounds i8, ptr %99, i64 %104
  %106 = load i8, ptr %105, align 1
  %107 = sext i8 %106 to i32
  %108 = sub nsw i32 0, %107
  %109 = trunc i32 %108 to i8
  %110 = load ptr, ptr %15, align 8
  %111 = load i32, ptr %11, align 4
  %112 = mul nsw i32 %111, 8
  %113 = load i32, ptr %10, align 4
  %114 = add nsw i32 %112, %113
  %115 = sext i32 %114 to i64
  %116 = getelementptr inbounds i8, ptr %110, i64 %115
  store i8 %109, ptr %116, align 1
  br label %117

117:                                              ; preds = %96
  %118 = load i32, ptr %11, align 4
  %119 = add nsw i32 %118, 1
  store i32 %119, ptr %11, align 4
  br label %73, !llvm.loop !60

120:                                              ; preds = %73
  %121 = load i32, ptr %10, align 4
  %122 = add nsw i32 %121, 1
  store i32 %122, ptr %10, align 4
  store i32 0, ptr %11, align 4
  br label %123

123:                                              ; preds = %167, %120
  %124 = load i32, ptr %11, align 4
  %125 = icmp slt i32 %124, 8
  br i1 %125, label %126, label %170

126:                                              ; preds = %123
  %127 = load i32, ptr %8, align 4
  %128 = load i32, ptr %5, align 4
  %129 = icmp ult i32 %127, %128
  br i1 %129, label %130, label %149

130:                                              ; preds = %126
  %131 = load ptr, ptr %14, align 8
  %132 = load i32, ptr %10, align 4
  %133 = mul nsw i32 %132, 8
  %134 = load i32, ptr %11, align 4
  %135 = add nsw i32 %133, %134
  %136 = sext i32 %135 to i64
  %137 = getelementptr inbounds i8, ptr %131, i64 %136
  %138 = load i8, ptr %137, align 1
  %139 = sext i8 %138 to i32
  %140 = sub nsw i32 0, %139
  %141 = trunc i32 %140 to i8
  %142 = load ptr, ptr %15, align 8
  %143 = load i32, ptr %11, align 4
  %144 = mul nsw i32 %143, 8
  %145 = load i32, ptr %10, align 4
  %146 = add nsw i32 %144, %145
  %147 = sext i32 %146 to i64
  %148 = getelementptr inbounds i8, ptr %142, i64 %147
  store i8 %141, ptr %148, align 1
  br label %149

149:                                              ; preds = %130, %126
  %150 = load i32, ptr %11, align 4
  %151 = add nsw i32 %150, 1
  store i32 %151, ptr %11, align 4
  %152 = load ptr, ptr %14, align 8
  %153 = load i32, ptr %10, align 4
  %154 = mul nsw i32 %153, 8
  %155 = load i32, ptr %11, align 4
  %156 = add nsw i32 %154, %155
  %157 = sext i32 %156 to i64
  %158 = getelementptr inbounds i8, ptr %152, i64 %157
  %159 = load i8, ptr %158, align 1
  %160 = load ptr, ptr %15, align 8
  %161 = load i32, ptr %11, align 4
  %162 = mul nsw i32 %161, 8
  %163 = load i32, ptr %10, align 4
  %164 = add nsw i32 %162, %163
  %165 = sext i32 %164 to i64
  %166 = getelementptr inbounds i8, ptr %160, i64 %165
  store i8 %159, ptr %166, align 1
  br label %167

167:                                              ; preds = %149
  %168 = load i32, ptr %11, align 4
  %169 = add nsw i32 %168, 1
  store i32 %169, ptr %11, align 4
  br label %123, !llvm.loop !61

170:                                              ; preds = %123
  br label %171

171:                                              ; preds = %170
  %172 = load i32, ptr %10, align 4
  %173 = add nsw i32 %172, 1
  store i32 %173, ptr %10, align 4
  br label %69, !llvm.loop !62

174:                                              ; preds = %69
  br label %232

175:                                              ; preds = %64
  store ptr @cjpeg_transupp_output_data5, ptr %15, align 8
  store i32 0, ptr %10, align 4
  br label %176

176:                                              ; preds = %228, %175
  %177 = load i32, ptr %10, align 4
  %178 = icmp slt i32 %177, 8
  br i1 %178, label %179, label %231

179:                                              ; preds = %176
  store i32 0, ptr %11, align 4
  br label %180

180:                                              ; preds = %224, %179
  %181 = load i32, ptr %11, align 4
  %182 = icmp slt i32 %181, 8
  br i1 %182, label %183, label %227

183:                                              ; preds = %180
  %184 = load i32, ptr %8, align 4
  %185 = load i32, ptr %5, align 4
  %186 = icmp ult i32 %184, %185
  br i1 %186, label %187, label %203

187:                                              ; preds = %183
  %188 = load ptr, ptr %14, align 8
  %189 = load i32, ptr %10, align 4
  %190 = mul nsw i32 %189, 8
  %191 = load i32, ptr %11, align 4
  %192 = add nsw i32 %190, %191
  %193 = sext i32 %192 to i64
  %194 = getelementptr inbounds i8, ptr %188, i64 %193
  %195 = load i8, ptr %194, align 1
  %196 = load ptr, ptr %15, align 8
  %197 = load i32, ptr %11, align 4
  %198 = mul nsw i32 %197, 8
  %199 = load i32, ptr %10, align 4
  %200 = add nsw i32 %198, %199
  %201 = sext i32 %200 to i64
  %202 = getelementptr inbounds i8, ptr %196, i64 %201
  store i8 %195, ptr %202, align 1
  br label %203

203:                                              ; preds = %187, %183
  %204 = load i32, ptr %11, align 4
  %205 = add nsw i32 %204, 1
  store i32 %205, ptr %11, align 4
  %206 = load ptr, ptr %14, align 8
  %207 = load i32, ptr %10, align 4
  %208 = mul nsw i32 %207, 8
  %209 = load i32, ptr %11, align 4
  %210 = add nsw i32 %208, %209
  %211 = sext i32 %210 to i64
  %212 = getelementptr inbounds i8, ptr %206, i64 %211
  %213 = load i8, ptr %212, align 1
  %214 = sext i8 %213 to i32
  %215 = sub nsw i32 0, %214
  %216 = trunc i32 %215 to i8
  %217 = load ptr, ptr %15, align 8
  %218 = load i32, ptr %11, align 4
  %219 = mul nsw i32 %218, 8
  %220 = load i32, ptr %10, align 4
  %221 = add nsw i32 %219, %220
  %222 = sext i32 %221 to i64
  %223 = getelementptr inbounds i8, ptr %217, i64 %222
  store i8 %216, ptr %223, align 1
  br label %224

224:                                              ; preds = %203
  %225 = load i32, ptr %11, align 4
  %226 = add nsw i32 %225, 1
  store i32 %226, ptr %11, align 4
  br label %180, !llvm.loop !63

227:                                              ; preds = %180
  br label %228

228:                                              ; preds = %227
  %229 = load i32, ptr %10, align 4
  %230 = add nsw i32 %229, 1
  store i32 %230, ptr %10, align 4
  br label %176, !llvm.loop !64

231:                                              ; preds = %176
  br label %232

232:                                              ; preds = %231, %174
  br label %330

233:                                              ; preds = %60
  store ptr @cjpeg_transupp_input5_2, ptr %14, align 8
  %234 = load i32, ptr %7, align 4
  %235 = load i32, ptr %5, align 4
  %236 = icmp ult i32 %234, %235
  br i1 %236, label %237, label %297

237:                                              ; preds = %233
  store ptr @cjpeg_transupp_output_data5, ptr %15, align 8
  store i32 0, ptr %10, align 4
  br label %238

238:                                              ; preds = %293, %237
  %239 = load i32, ptr %10, align 4
  %240 = icmp slt i32 %239, 8
  br i1 %240, label %241, label %296

241:                                              ; preds = %238
  store i32 0, ptr %11, align 4
  br label %242

242:                                              ; preds = %261, %241
  %243 = load i32, ptr %11, align 4
  %244 = icmp slt i32 %243, 8
  br i1 %244, label %245, label %264

245:                                              ; preds = %242
  %246 = load ptr, ptr %14, align 8
  %247 = load i32, ptr %10, align 4
  %248 = mul nsw i32 %247, 8
  %249 = load i32, ptr %11, align 4
  %250 = add nsw i32 %248, %249
  %251 = sext i32 %250 to i64
  %252 = getelementptr inbounds i8, ptr %246, i64 %251
  %253 = load i8, ptr %252, align 1
  %254 = load ptr, ptr %15, align 8
  %255 = load i32, ptr %11, align 4
  %256 = mul nsw i32 %255, 8
  %257 = load i32, ptr %10, align 4
  %258 = add nsw i32 %256, %257
  %259 = sext i32 %258 to i64
  %260 = getelementptr inbounds i8, ptr %254, i64 %259
  store i8 %253, ptr %260, align 1
  br label %261

261:                                              ; preds = %245
  %262 = load i32, ptr %11, align 4
  %263 = add nsw i32 %262, 1
  store i32 %263, ptr %11, align 4
  br label %242, !llvm.loop !65

264:                                              ; preds = %242
  %265 = load i32, ptr %10, align 4
  %266 = add nsw i32 %265, 1
  store i32 %266, ptr %10, align 4
  store i32 0, ptr %11, align 4
  br label %267

267:                                              ; preds = %289, %264
  %268 = load i32, ptr %11, align 4
  %269 = icmp slt i32 %268, 8
  br i1 %269, label %270, label %292

270:                                              ; preds = %267
  %271 = load ptr, ptr %14, align 8
  %272 = load i32, ptr %10, align 4
  %273 = mul nsw i32 %272, 8
  %274 = load i32, ptr %11, align 4
  %275 = add nsw i32 %273, %274
  %276 = sext i32 %275 to i64
  %277 = getelementptr inbounds i8, ptr %271, i64 %276
  %278 = load i8, ptr %277, align 1
  %279 = sext i8 %278 to i32
  %280 = sub nsw i32 0, %279
  %281 = trunc i32 %280 to i8
  %282 = load ptr, ptr %15, align 8
  %283 = load i32, ptr %11, align 4
  %284 = mul nsw i32 %283, 8
  %285 = load i32, ptr %10, align 4
  %286 = add nsw i32 %284, %285
  %287 = sext i32 %286 to i64
  %288 = getelementptr inbounds i8, ptr %282, i64 %287
  store i8 %281, ptr %288, align 1
  br label %289

289:                                              ; preds = %270
  %290 = load i32, ptr %11, align 4
  %291 = add nsw i32 %290, 1
  store i32 %291, ptr %11, align 4
  br label %267, !llvm.loop !66

292:                                              ; preds = %267
  br label %293

293:                                              ; preds = %292
  %294 = load i32, ptr %10, align 4
  %295 = add nsw i32 %294, 1
  store i32 %295, ptr %10, align 4
  br label %238, !llvm.loop !67

296:                                              ; preds = %238
  br label %329

297:                                              ; preds = %233
  store ptr @cjpeg_transupp_output_data5, ptr %15, align 8
  store i32 0, ptr %10, align 4
  br label %298

298:                                              ; preds = %325, %297
  %299 = load i32, ptr %10, align 4
  %300 = icmp slt i32 %299, 8
  br i1 %300, label %301, label %328

301:                                              ; preds = %298
  store i32 0, ptr %11, align 4
  br label %302

302:                                              ; preds = %321, %301
  %303 = load i32, ptr %11, align 4
  %304 = icmp slt i32 %303, 8
  br i1 %304, label %305, label %324

305:                                              ; preds = %302
  %306 = load ptr, ptr %14, align 8
  %307 = load i32, ptr %10, align 4
  %308 = mul nsw i32 %307, 8
  %309 = load i32, ptr %11, align 4
  %310 = add nsw i32 %308, %309
  %311 = sext i32 %310 to i64
  %312 = getelementptr inbounds i8, ptr %306, i64 %311
  %313 = load i8, ptr %312, align 1
  %314 = load ptr, ptr %15, align 8
  %315 = load i32, ptr %11, align 4
  %316 = mul nsw i32 %315, 8
  %317 = load i32, ptr %10, align 4
  %318 = add nsw i32 %316, %317
  %319 = sext i32 %318 to i64
  %320 = getelementptr inbounds i8, ptr %314, i64 %319
  store i8 %313, ptr %320, align 1
  br label %321

321:                                              ; preds = %305
  %322 = load i32, ptr %11, align 4
  %323 = add nsw i32 %322, 1
  store i32 %323, ptr %11, align 4
  br label %302, !llvm.loop !68

324:                                              ; preds = %302
  br label %325

325:                                              ; preds = %324
  %326 = load i32, ptr %10, align 4
  %327 = add nsw i32 %326, 1
  store i32 %327, ptr %10, align 4
  br label %298, !llvm.loop !69

328:                                              ; preds = %298
  br label %329

329:                                              ; preds = %328, %296
  br label %330

330:                                              ; preds = %329, %232
  %331 = load i32, ptr %16, align 4
  %332 = load i32, ptr %7, align 4
  %333 = add i32 %332, %331
  store i32 %333, ptr %7, align 4
  br label %334

334:                                              ; preds = %330
  %335 = load i32, ptr %12, align 4
  %336 = add nsw i32 %335, 1
  store i32 %336, ptr %12, align 4
  br label %56, !llvm.loop !70

337:                                              ; preds = %56
  br label %338

338:                                              ; preds = %337
  %339 = load i32, ptr %7, align 4
  %340 = load i32, ptr %19, align 4
  %341 = icmp ult i32 %339, %340
  br i1 %341, label %55, label %342, !llvm.loop !71

342:                                              ; preds = %338
  %343 = load i32, ptr %13, align 4
  %344 = add nsw i32 %343, 1
  store i32 %344, ptr %13, align 4
  br label %345

345:                                              ; preds = %342
  %346 = load i32, ptr %13, align 4
  %347 = load i32, ptr %17, align 4
  %348 = icmp slt i32 %346, %347
  br i1 %348, label %54, label %349, !llvm.loop !72

349:                                              ; preds = %345
  br label %350

350:                                              ; preds = %349
  %351 = load i32, ptr %17, align 4
  %352 = load i32, ptr %8, align 4
  %353 = add i32 %352, %351
  store i32 %353, ptr %8, align 4
  br label %49, !llvm.loop !73

354:                                              ; preds = %49
  br label %355

355:                                              ; preds = %354
  %356 = load i32, ptr %9, align 4
  %357 = add nsw i32 %356, 1
  store i32 %357, ptr %9, align 4
  store i32 1, ptr %17, align 4
  store i32 1, ptr %16, align 4
  store i32 15, ptr %18, align 4
  store i32 10, ptr %19, align 4
  br label %36, !llvm.loop !74

358:                                              ; preds = %36
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_transupp_main() #0 {
  store i32 227, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 7), align 8
  store i32 149, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 8), align 4
  call void @cjpeg_transupp_do_flip_v(ptr noundef @cjpeg_transupp_dstinfo)
  store i32 149, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 7), align 8
  store i32 227, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 8), align 4
  call void @cjpeg_transupp_do_rot_90(ptr noundef @cjpeg_transupp_dstinfo)
  call void @cjpeg_transupp_do_rot_270(ptr noundef @cjpeg_transupp_dstinfo)
  store i32 227, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 7), align 8
  store i32 149, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 8), align 4
  call void @cjpeg_transupp_do_rot_180(ptr noundef @cjpeg_transupp_dstinfo)
  store i32 149, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 7), align 8
  store i32 227, ptr getelementptr inbounds (%struct.jpeg_compress_struct, ptr @cjpeg_transupp_dstinfo, i32 0, i32 8), align 4
  call void @cjpeg_transupp_do_transverse(ptr noundef @cjpeg_transupp_dstinfo)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @cjpeg_transupp_init()
  call void @cjpeg_transupp_main()
  %2 = call i32 @cjpeg_transupp_return()
  %3 = sub nsw i32 %2, 1624
  %4 = icmp ne i32 %3, 0
  %5 = zext i1 %4 to i32
  ret i32 %5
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
!17 = distinct !{!17, !7}
!18 = distinct !{!18, !7}
!19 = distinct !{!19, !7}
!20 = distinct !{!20, !7}
!21 = distinct !{!21, !7}
!22 = distinct !{!22, !7}
!23 = distinct !{!23, !7}
!24 = distinct !{!24, !7}
!25 = distinct !{!25, !7}
!26 = distinct !{!26, !7}
!27 = distinct !{!27, !7}
!28 = distinct !{!28, !7}
!29 = distinct !{!29, !7}
!30 = distinct !{!30, !7}
!31 = distinct !{!31, !7}
!32 = distinct !{!32, !7}
!33 = distinct !{!33, !7}
!34 = distinct !{!34, !7}
!35 = distinct !{!35, !7}
!36 = distinct !{!36, !7}
!37 = distinct !{!37, !7}
!38 = distinct !{!38, !7}
!39 = distinct !{!39, !7}
!40 = distinct !{!40, !7}
!41 = distinct !{!41, !7}
!42 = distinct !{!42, !7}
!43 = distinct !{!43, !7}
!44 = distinct !{!44, !7}
!45 = distinct !{!45, !7}
!46 = distinct !{!46, !7}
!47 = distinct !{!47, !7}
!48 = distinct !{!48, !7}
!49 = distinct !{!49, !7}
!50 = distinct !{!50, !7}
!51 = distinct !{!51, !7}
!52 = distinct !{!52, !7}
!53 = distinct !{!53, !7}
!54 = distinct !{!54, !7}
!55 = distinct !{!55, !7}
!56 = distinct !{!56, !7}
!57 = distinct !{!57, !7}
!58 = distinct !{!58, !7}
!59 = distinct !{!59, !7}
!60 = distinct !{!60, !7}
!61 = distinct !{!61, !7}
!62 = distinct !{!62, !7}
!63 = distinct !{!63, !7}
!64 = distinct !{!64, !7}
!65 = distinct !{!65, !7}
!66 = distinct !{!66, !7}
!67 = distinct !{!67, !7}
!68 = distinct !{!68, !7}
!69 = distinct !{!69, !7}
!70 = distinct !{!70, !7}
!71 = distinct !{!71, !7}
!72 = distinct !{!72, !7}
!73 = distinct !{!73, !7}
!74 = distinct !{!74, !7}
