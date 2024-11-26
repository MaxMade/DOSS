; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.FloatBuffer = type { [200 x float], i32, i32 }
%struct.LPFData = type { [64 x float], float, i32, i32 }
%struct.EqualizerData = type { [11 x %struct.LPFData], [11 x %struct.FloatBuffer], [10 x float] }
%union.ieee_float_shape_type = type { float }

@fmref_eq_cutoffs = dso_local global [11 x float] [float 0x404B800020000000, float 0x4053720800000000, float 0x405B800020000000, float 0x4063720880000000, float 0x406B800020000000, float 0x4073720800000000, float 0x407B800020000000, float 0x4083720880000000, float 0x408B800020000000, float 0x4093720800000000, float 0x409B800020000000], align 16
@fmref_fb1 = dso_local global %struct.FloatBuffer zeroinitializer, align 4
@fmref_fb2 = dso_local global %struct.FloatBuffer zeroinitializer, align 4
@fmref_fb3 = dso_local global %struct.FloatBuffer zeroinitializer, align 4
@fmref_fb4 = dso_local global %struct.FloatBuffer zeroinitializer, align 4
@fmref_lpf_data = dso_local global %struct.LPFData zeroinitializer, align 4
@fmref_numiters = internal global i32 2, align 4
@fmref_get_floats.x = internal global i32 0, align 4
@fmref_lpf_coeff = dso_local global [64 x float] zeroinitializer, align 16
@fmref_npio2_hw = internal constant [32 x i32] [i32 1070141184, i32 1078529792, i32 1083624192, i32 1086918400, i32 1090212608, i32 1092012800, i32 1093659904, i32 1095307008, i32 1096954112, i32 1098601216, i32 1099577856, i32 1100401408, i32 1101224960, i32 1102048512, i32 1102872064, i32 1103695616, i32 1104519168, i32 1105342720, i32 1106166272, i32 1106989824, i32 1107554816, i32 1107966464, i32 1108378368, i32 1108790016, i32 1109201920, i32 1109613568, i32 1110025472, i32 1110437120, i32 1110849024, i32 1111260672, i32 1111672576, i32 1112084224], align 16
@fmref_atanhi = internal constant [4 x float] [float 0x3FDDAC6700000000, float 0x3FE921FB40000000, float 0x3FEF730BC0000000, float 0x3FF921FB40000000], align 16
@fmref_atanlo = internal constant [4 x float] [float 0x3E3586ED20000000, float 0x3E64442D00000000, float 0x3E6281F680000000, float 0x3E74442D00000000], align 16
@fmref_aT = internal constant [11 x float] [float 0x3FD5555560000000, float 0xBFC99999A0000000, float 0x3FC24924A0000000, float 0xBFBC71C700000000, float 0x3FB745CDC0000000, float 0xBFB3B0F2A0000000, float 0x3FB10D66A0000000, float 0xBFADDE2D60000000, float 0x3FA97B4B20000000, float 0xBFA2B44420000000, float 0x3F90AD3AE0000000], align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_init() #0 {
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @fmref_return() #0 {
  ret i32 0
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @fmref_init()
  call void @fmref_main()
  %2 = call i32 @fmref_return()
  ret i32 %2
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_main() #0 {
  %1 = alloca i32, align 4
  %2 = alloca %struct.EqualizerData, align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb1, i32 0, i32 2), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb1, i32 0, i32 1), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb2, i32 0, i32 2), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb2, i32 0, i32 1), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb3, i32 0, i32 2), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb3, i32 0, i32 1), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb4, i32 0, i32 2), align 4
  store i32 0, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb4, i32 0, i32 1), align 4
  call void @fmref_init_lpf_data(ptr noundef @fmref_lpf_data, float noundef 1.080000e+08, i32 noundef 64, i32 noundef 4)
  call void @fmref_init_equalizer(ptr noundef %2)
  call void @fmref_get_floats(ptr noundef @fmref_fb1)
  call void @fmref_run_lpf(ptr noundef @fmref_fb1, ptr noundef @fmref_fb2, ptr noundef @fmref_lpf_data)
  store i32 0, ptr %1, align 4
  br label %3

3:                                                ; preds = %13, %0
  %4 = load i32, ptr %1, align 4
  %5 = icmp slt i32 %4, 64
  br i1 %5, label %6, label %16

6:                                                ; preds = %3
  %7 = load i32, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb1, i32 0, i32 2), align 4
  %8 = load i32, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb1, i32 0, i32 1), align 4
  %9 = sub nsw i32 %7, %8
  %10 = icmp slt i32 %9, 65
  br i1 %10, label %11, label %12

11:                                               ; preds = %6
  call void @fmref_get_floats(ptr noundef @fmref_fb1)
  br label %12

12:                                               ; preds = %11, %6
  call void @fmref_run_lpf(ptr noundef @fmref_fb1, ptr noundef @fmref_fb2, ptr noundef @fmref_lpf_data)
  call void @fmref_run_demod(ptr noundef @fmref_fb2, ptr noundef @fmref_fb3)
  br label %13

13:                                               ; preds = %12
  %14 = load i32, ptr %1, align 4
  %15 = add nsw i32 %14, 1
  store i32 %15, ptr %1, align 4
  br label %3, !llvm.loop !6

16:                                               ; preds = %3
  br label %17

17:                                               ; preds = %27, %16
  %18 = load i32, ptr @fmref_numiters, align 4
  %19 = add nsw i32 %18, -1
  store i32 %19, ptr @fmref_numiters, align 4
  %20 = icmp sgt i32 %18, 0
  br i1 %20, label %21, label %28

21:                                               ; preds = %17
  %22 = load i32, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb1, i32 0, i32 2), align 4
  %23 = load i32, ptr getelementptr inbounds (%struct.FloatBuffer, ptr @fmref_fb1, i32 0, i32 1), align 4
  %24 = sub nsw i32 %22, %23
  %25 = icmp slt i32 %24, 65
  br i1 %25, label %26, label %27

26:                                               ; preds = %21
  call void @fmref_get_floats(ptr noundef @fmref_fb1)
  br label %27

27:                                               ; preds = %26, %21
  call void @fmref_run_lpf(ptr noundef @fmref_fb1, ptr noundef @fmref_fb2, ptr noundef @fmref_lpf_data)
  call void @fmref_run_demod(ptr noundef @fmref_fb2, ptr noundef @fmref_fb3)
  call void @fmref_run_equalizer(ptr noundef @fmref_fb3, ptr noundef @fmref_fb4, ptr noundef %2)
  br label %17, !llvm.loop !8

28:                                               ; preds = %17
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_init_lpf_data(ptr noundef %0, float noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca float, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca float, align 4
  %10 = alloca i32, align 4
  %11 = alloca float, align 4
  store ptr %0, ptr %5, align 8
  store float %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %12 = load float, ptr %6, align 4
  %13 = fpext float %12 to double
  %14 = fmul double 0x401921FB54442D18, %13
  %15 = fdiv double %14, 2.500000e+08
  %16 = fptrunc double %15 to float
  store float %16, ptr %9, align 4
  %17 = load i32, ptr %7, align 4
  %18 = sitofp i32 %17 to float
  %19 = fsub float %18, 1.000000e+00
  store float %19, ptr %11, align 4
  %20 = load float, ptr %6, align 4
  %21 = load ptr, ptr %5, align 8
  %22 = getelementptr inbounds %struct.LPFData, ptr %21, i32 0, i32 1
  store float %20, ptr %22, align 4
  %23 = load i32, ptr %7, align 4
  %24 = load ptr, ptr %5, align 8
  %25 = getelementptr inbounds %struct.LPFData, ptr %24, i32 0, i32 2
  store i32 %23, ptr %25, align 4
  %26 = load i32, ptr %8, align 4
  %27 = load ptr, ptr %5, align 8
  %28 = getelementptr inbounds %struct.LPFData, ptr %27, i32 0, i32 3
  store i32 %26, ptr %28, align 4
  store i32 0, ptr %10, align 4
  br label %29

29:                                               ; preds = %86, %4
  %30 = load i32, ptr %10, align 4
  %31 = load i32, ptr %7, align 4
  %32 = icmp slt i32 %30, %31
  br i1 %32, label %33, label %89

33:                                               ; preds = %29
  %34 = load i32, ptr %10, align 4
  %35 = sitofp i32 %34 to float
  %36 = load float, ptr %11, align 4
  %37 = fdiv float %36, 2.000000e+00
  %38 = fsub float %35, %37
  %39 = fcmp oeq float %38, 0.000000e+00
  br i1 %39, label %40, label %50

40:                                               ; preds = %33
  %41 = load float, ptr %9, align 4
  %42 = fpext float %41 to double
  %43 = fdiv double %42, 0x400921FB54442D18
  %44 = fptrunc double %43 to float
  %45 = load ptr, ptr %5, align 8
  %46 = getelementptr inbounds %struct.LPFData, ptr %45, i32 0, i32 0
  %47 = load i32, ptr %10, align 4
  %48 = sext i32 %47 to i64
  %49 = getelementptr inbounds [64 x float], ptr %46, i64 0, i64 %48
  store float %44, ptr %49, align 4
  br label %85

50:                                               ; preds = %33
  %51 = load float, ptr %9, align 4
  %52 = load i32, ptr %10, align 4
  %53 = sitofp i32 %52 to float
  %54 = load float, ptr %11, align 4
  %55 = fdiv float %54, 2.000000e+00
  %56 = fsub float %53, %55
  %57 = fmul float %51, %56
  %58 = call float @fmref___sinf(float noundef %57)
  %59 = fpext float %58 to double
  %60 = fdiv double %59, 0x400921FB54442D18
  %61 = load i32, ptr %10, align 4
  %62 = sitofp i32 %61 to float
  %63 = load float, ptr %11, align 4
  %64 = fdiv float %63, 2.000000e+00
  %65 = fsub float %62, %64
  %66 = fpext float %65 to double
  %67 = fdiv double %60, %66
  %68 = load i32, ptr %10, align 4
  %69 = sitofp i32 %68 to double
  %70 = fmul double 0x401921FB54442D18, %69
  %71 = load float, ptr %11, align 4
  %72 = fpext float %71 to double
  %73 = fdiv double %70, %72
  %74 = fptrunc double %73 to float
  %75 = call float @fmref___cosf(float noundef %74)
  %76 = call float @llvm.fmuladd.f32(float 0xBFDD70A3E0000000, float %75, float 0x3FE147AE20000000)
  %77 = fpext float %76 to double
  %78 = fmul double %67, %77
  %79 = fptrunc double %78 to float
  %80 = load ptr, ptr %5, align 8
  %81 = getelementptr inbounds %struct.LPFData, ptr %80, i32 0, i32 0
  %82 = load i32, ptr %10, align 4
  %83 = sext i32 %82 to i64
  %84 = getelementptr inbounds [64 x float], ptr %81, i64 0, i64 %83
  store float %79, ptr %84, align 4
  br label %85

85:                                               ; preds = %50, %40
  br label %86

86:                                               ; preds = %85
  %87 = load i32, ptr %10, align 4
  %88 = add nsw i32 %87, 1
  store i32 %88, ptr %10, align 4
  br label %29, !llvm.loop !9

89:                                               ; preds = %29
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_init_equalizer(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca float, align 4
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %3, align 4
  br label %5

5:                                                ; preds = %18, %1
  %6 = load i32, ptr %3, align 4
  %7 = icmp slt i32 %6, 11
  br i1 %7, label %8, label %21

8:                                                ; preds = %5
  %9 = load ptr, ptr %2, align 8
  %10 = getelementptr inbounds %struct.EqualizerData, ptr %9, i32 0, i32 0
  %11 = load i32, ptr %3, align 4
  %12 = sext i32 %11 to i64
  %13 = getelementptr inbounds [11 x %struct.LPFData], ptr %10, i64 0, i64 %12
  %14 = load i32, ptr %3, align 4
  %15 = sext i32 %14 to i64
  %16 = getelementptr inbounds [11 x float], ptr @fmref_eq_cutoffs, i64 0, i64 %15
  %17 = load float, ptr %16, align 4
  call void @fmref_init_lpf_data(ptr noundef %13, float noundef %17, i32 noundef 64, i32 noundef 0)
  br label %18

18:                                               ; preds = %8
  %19 = load i32, ptr %3, align 4
  %20 = add nsw i32 %19, 1
  store i32 %20, ptr %3, align 4
  br label %5, !llvm.loop !10

21:                                               ; preds = %5
  store i32 0, ptr %3, align 4
  br label %22

22:                                               ; preds = %38, %21
  %23 = load i32, ptr %3, align 4
  %24 = icmp slt i32 %23, 11
  br i1 %24, label %25, label %41

25:                                               ; preds = %22
  %26 = load ptr, ptr %2, align 8
  %27 = getelementptr inbounds %struct.EqualizerData, ptr %26, i32 0, i32 1
  %28 = load i32, ptr %3, align 4
  %29 = sext i32 %28 to i64
  %30 = getelementptr inbounds [11 x %struct.FloatBuffer], ptr %27, i64 0, i64 %29
  %31 = getelementptr inbounds %struct.FloatBuffer, ptr %30, i32 0, i32 2
  store i32 0, ptr %31, align 4
  %32 = load ptr, ptr %2, align 8
  %33 = getelementptr inbounds %struct.EqualizerData, ptr %32, i32 0, i32 1
  %34 = load i32, ptr %3, align 4
  %35 = sext i32 %34 to i64
  %36 = getelementptr inbounds [11 x %struct.FloatBuffer], ptr %33, i64 0, i64 %35
  %37 = getelementptr inbounds %struct.FloatBuffer, ptr %36, i32 0, i32 1
  store i32 0, ptr %37, align 4
  br label %38

38:                                               ; preds = %25
  %39 = load i32, ptr %3, align 4
  %40 = add nsw i32 %39, 1
  store i32 %40, ptr %3, align 4
  br label %22, !llvm.loop !11

41:                                               ; preds = %22
  store i32 0, ptr %3, align 4
  br label %42

42:                                               ; preds = %65, %41
  %43 = load i32, ptr %3, align 4
  %44 = icmp slt i32 %43, 10
  br i1 %44, label %45, label %68

45:                                               ; preds = %42
  %46 = load i32, ptr %3, align 4
  %47 = sitofp i32 %46 to float
  %48 = fsub float %47, 4.500000e+00
  %49 = fdiv float %48, 5.000000e+00
  store float %49, ptr %4, align 4
  %50 = load float, ptr %4, align 4
  %51 = fcmp ogt float %50, 0.000000e+00
  br i1 %51, label %52, label %55

52:                                               ; preds = %45
  %53 = load float, ptr %4, align 4
  %54 = fsub float 2.000000e+00, %53
  br label %58

55:                                               ; preds = %45
  %56 = load float, ptr %4, align 4
  %57 = fadd float 2.000000e+00, %56
  br label %58

58:                                               ; preds = %55, %52
  %59 = phi float [ %54, %52 ], [ %57, %55 ]
  %60 = load ptr, ptr %2, align 8
  %61 = getelementptr inbounds %struct.EqualizerData, ptr %60, i32 0, i32 2
  %62 = load i32, ptr %3, align 4
  %63 = sext i32 %62 to i64
  %64 = getelementptr inbounds [10 x float], ptr %61, i64 0, i64 %63
  store float %59, ptr %64, align 4
  br label %65

65:                                               ; preds = %58
  %66 = load i32, ptr %3, align 4
  %67 = add nsw i32 %66, 1
  store i32 %67, ptr %3, align 4
  br label %42, !llvm.loop !12

68:                                               ; preds = %42
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_get_floats(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  %3 = load ptr, ptr %2, align 8
  call void @fmref_fb_compact(ptr noundef %3)
  br label %4

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8
  %6 = getelementptr inbounds %struct.FloatBuffer, ptr %5, i32 0, i32 2
  %7 = load i32, ptr %6, align 4
  %8 = icmp slt i32 %7, 200
  br i1 %8, label %9, label %22

9:                                                ; preds = %4
  %10 = load i32, ptr @fmref_get_floats.x, align 4
  %11 = sitofp i32 %10 to float
  %12 = load ptr, ptr %2, align 8
  %13 = getelementptr inbounds %struct.FloatBuffer, ptr %12, i32 0, i32 0
  %14 = load ptr, ptr %2, align 8
  %15 = getelementptr inbounds %struct.FloatBuffer, ptr %14, i32 0, i32 2
  %16 = load i32, ptr %15, align 4
  %17 = add nsw i32 %16, 1
  store i32 %17, ptr %15, align 4
  %18 = sext i32 %16 to i64
  %19 = getelementptr inbounds [200 x float], ptr %13, i64 0, i64 %18
  store float %11, ptr %19, align 4
  %20 = load i32, ptr @fmref_get_floats.x, align 4
  %21 = add nsw i32 %20, 1
  store i32 %21, ptr @fmref_get_floats.x, align 4
  br label %4, !llvm.loop !13

22:                                               ; preds = %4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_run_lpf(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca float, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  store float 0.000000e+00, ptr %7, align 4
  store i32 0, ptr %8, align 4
  store i32 0, ptr %8, align 4
  br label %9

9:                                                ; preds = %34, %3
  %10 = load i32, ptr %8, align 4
  %11 = load ptr, ptr %6, align 8
  %12 = getelementptr inbounds %struct.LPFData, ptr %11, i32 0, i32 2
  %13 = load i32, ptr %12, align 4
  %14 = icmp slt i32 %10, %13
  br i1 %14, label %15, label %37

15:                                               ; preds = %9
  %16 = load ptr, ptr %4, align 8
  %17 = getelementptr inbounds %struct.FloatBuffer, ptr %16, i32 0, i32 0
  %18 = load ptr, ptr %4, align 8
  %19 = getelementptr inbounds %struct.FloatBuffer, ptr %18, i32 0, i32 1
  %20 = load i32, ptr %19, align 4
  %21 = load i32, ptr %8, align 4
  %22 = add nsw i32 %20, %21
  %23 = sext i32 %22 to i64
  %24 = getelementptr inbounds [200 x float], ptr %17, i64 0, i64 %23
  %25 = load float, ptr %24, align 4
  %26 = load ptr, ptr %6, align 8
  %27 = getelementptr inbounds %struct.LPFData, ptr %26, i32 0, i32 0
  %28 = load i32, ptr %8, align 4
  %29 = sext i32 %28 to i64
  %30 = getelementptr inbounds [64 x float], ptr %27, i64 0, i64 %29
  %31 = load float, ptr %30, align 4
  %32 = load float, ptr %7, align 4
  %33 = call float @llvm.fmuladd.f32(float %25, float %31, float %32)
  store float %33, ptr %7, align 4
  br label %34

34:                                               ; preds = %15
  %35 = load i32, ptr %8, align 4
  %36 = add nsw i32 %35, 1
  store i32 %36, ptr %8, align 4
  br label %9, !llvm.loop !14

37:                                               ; preds = %9
  %38 = load ptr, ptr %6, align 8
  %39 = getelementptr inbounds %struct.LPFData, ptr %38, i32 0, i32 3
  %40 = load i32, ptr %39, align 4
  %41 = add nsw i32 %40, 1
  %42 = load ptr, ptr %4, align 8
  %43 = getelementptr inbounds %struct.FloatBuffer, ptr %42, i32 0, i32 1
  %44 = load i32, ptr %43, align 4
  %45 = add nsw i32 %44, %41
  store i32 %45, ptr %43, align 4
  %46 = load ptr, ptr %5, align 8
  %47 = call i32 @fmref_fb_ensure_writable(ptr noundef %46, i32 noundef 1)
  %48 = load float, ptr %7, align 4
  %49 = load ptr, ptr %5, align 8
  %50 = getelementptr inbounds %struct.FloatBuffer, ptr %49, i32 0, i32 0
  %51 = load ptr, ptr %5, align 8
  %52 = getelementptr inbounds %struct.FloatBuffer, ptr %51, i32 0, i32 2
  %53 = load i32, ptr %52, align 4
  %54 = add nsw i32 %53, 1
  store i32 %54, ptr %52, align 4
  %55 = sext i32 %53 to i64
  %56 = getelementptr inbounds [200 x float], ptr %50, i64 0, i64 %55
  store float %48, ptr %56, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_run_demod(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca float, align 4
  %6 = alloca float, align 4
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  store float 0x41A99CFB40000000, ptr %6, align 4
  %7 = load ptr, ptr %3, align 8
  %8 = getelementptr inbounds %struct.FloatBuffer, ptr %7, i32 0, i32 0
  %9 = load ptr, ptr %3, align 8
  %10 = getelementptr inbounds %struct.FloatBuffer, ptr %9, i32 0, i32 1
  %11 = load i32, ptr %10, align 4
  %12 = sext i32 %11 to i64
  %13 = getelementptr inbounds [200 x float], ptr %8, i64 0, i64 %12
  %14 = load float, ptr %13, align 4
  %15 = load ptr, ptr %3, align 8
  %16 = getelementptr inbounds %struct.FloatBuffer, ptr %15, i32 0, i32 0
  %17 = load ptr, ptr %3, align 8
  %18 = getelementptr inbounds %struct.FloatBuffer, ptr %17, i32 0, i32 1
  %19 = load i32, ptr %18, align 4
  %20 = add nsw i32 %19, 1
  %21 = sext i32 %20 to i64
  %22 = getelementptr inbounds [200 x float], ptr %16, i64 0, i64 %21
  %23 = load float, ptr %22, align 4
  %24 = fmul float %14, %23
  store float %24, ptr %5, align 4
  %25 = load float, ptr %6, align 4
  %26 = load float, ptr %5, align 4
  %27 = call float @fmref___atanf(float noundef %26)
  %28 = fmul float %25, %27
  store float %28, ptr %5, align 4
  %29 = load ptr, ptr %3, align 8
  %30 = getelementptr inbounds %struct.FloatBuffer, ptr %29, i32 0, i32 1
  %31 = load i32, ptr %30, align 4
  %32 = add nsw i32 %31, 1
  store i32 %32, ptr %30, align 4
  %33 = load ptr, ptr %4, align 8
  %34 = call i32 @fmref_fb_ensure_writable(ptr noundef %33, i32 noundef 1)
  %35 = load float, ptr %5, align 4
  %36 = load ptr, ptr %4, align 8
  %37 = getelementptr inbounds %struct.FloatBuffer, ptr %36, i32 0, i32 0
  %38 = load ptr, ptr %4, align 8
  %39 = getelementptr inbounds %struct.FloatBuffer, ptr %38, i32 0, i32 2
  %40 = load i32, ptr %39, align 4
  %41 = add nsw i32 %40, 1
  store i32 %41, ptr %39, align 4
  %42 = sext i32 %40 to i64
  %43 = getelementptr inbounds [200 x float], ptr %37, i64 0, i64 %42
  store float %35, ptr %43, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_run_equalizer(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca [11 x float], align 16
  %10 = alloca float, align 4
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  store float 0.000000e+00, ptr %10, align 4
  %11 = load ptr, ptr %4, align 8
  %12 = getelementptr inbounds %struct.FloatBuffer, ptr %11, i32 0, i32 1
  %13 = load i32, ptr %12, align 4
  store i32 %13, ptr %8, align 4
  store i32 0, ptr %7, align 4
  br label %14

14:                                               ; preds = %52, %3
  %15 = load i32, ptr %7, align 4
  %16 = icmp slt i32 %15, 11
  br i1 %16, label %17, label %55

17:                                               ; preds = %14
  %18 = load i32, ptr %8, align 4
  %19 = load ptr, ptr %4, align 8
  %20 = getelementptr inbounds %struct.FloatBuffer, ptr %19, i32 0, i32 1
  store i32 %18, ptr %20, align 4
  %21 = load ptr, ptr %4, align 8
  %22 = load ptr, ptr %6, align 8
  %23 = getelementptr inbounds %struct.EqualizerData, ptr %22, i32 0, i32 1
  %24 = load i32, ptr %7, align 4
  %25 = sext i32 %24 to i64
  %26 = getelementptr inbounds [11 x %struct.FloatBuffer], ptr %23, i64 0, i64 %25
  %27 = load ptr, ptr %6, align 8
  %28 = getelementptr inbounds %struct.EqualizerData, ptr %27, i32 0, i32 0
  %29 = load i32, ptr %7, align 4
  %30 = sext i32 %29 to i64
  %31 = getelementptr inbounds [11 x %struct.LPFData], ptr %28, i64 0, i64 %30
  call void @fmref_run_lpf(ptr noundef %21, ptr noundef %26, ptr noundef %31)
  %32 = load ptr, ptr %6, align 8
  %33 = getelementptr inbounds %struct.EqualizerData, ptr %32, i32 0, i32 1
  %34 = load i32, ptr %7, align 4
  %35 = sext i32 %34 to i64
  %36 = getelementptr inbounds [11 x %struct.FloatBuffer], ptr %33, i64 0, i64 %35
  %37 = getelementptr inbounds %struct.FloatBuffer, ptr %36, i32 0, i32 0
  %38 = load ptr, ptr %6, align 8
  %39 = getelementptr inbounds %struct.EqualizerData, ptr %38, i32 0, i32 1
  %40 = load i32, ptr %7, align 4
  %41 = sext i32 %40 to i64
  %42 = getelementptr inbounds [11 x %struct.FloatBuffer], ptr %39, i64 0, i64 %41
  %43 = getelementptr inbounds %struct.FloatBuffer, ptr %42, i32 0, i32 1
  %44 = load i32, ptr %43, align 4
  %45 = add nsw i32 %44, 1
  store i32 %45, ptr %43, align 4
  %46 = sext i32 %44 to i64
  %47 = getelementptr inbounds [200 x float], ptr %37, i64 0, i64 %46
  %48 = load float, ptr %47, align 4
  %49 = load i32, ptr %7, align 4
  %50 = sext i32 %49 to i64
  %51 = getelementptr inbounds [11 x float], ptr %9, i64 0, i64 %50
  store float %48, ptr %51, align 4
  br label %52

52:                                               ; preds = %17
  %53 = load i32, ptr %7, align 4
  %54 = add nsw i32 %53, 1
  store i32 %54, ptr %7, align 4
  br label %14, !llvm.loop !15

55:                                               ; preds = %14
  store i32 0, ptr %7, align 4
  br label %56

56:                                               ; preds = %78, %55
  %57 = load i32, ptr %7, align 4
  %58 = icmp slt i32 %57, 10
  br i1 %58, label %59, label %81

59:                                               ; preds = %56
  %60 = load i32, ptr %7, align 4
  %61 = add nsw i32 %60, 1
  %62 = sext i32 %61 to i64
  %63 = getelementptr inbounds [11 x float], ptr %9, i64 0, i64 %62
  %64 = load float, ptr %63, align 4
  %65 = load i32, ptr %7, align 4
  %66 = sext i32 %65 to i64
  %67 = getelementptr inbounds [11 x float], ptr %9, i64 0, i64 %66
  %68 = load float, ptr %67, align 4
  %69 = fsub float %64, %68
  %70 = load ptr, ptr %6, align 8
  %71 = getelementptr inbounds %struct.EqualizerData, ptr %70, i32 0, i32 2
  %72 = load i32, ptr %7, align 4
  %73 = sext i32 %72 to i64
  %74 = getelementptr inbounds [10 x float], ptr %71, i64 0, i64 %73
  %75 = load float, ptr %74, align 4
  %76 = load float, ptr %10, align 4
  %77 = call float @llvm.fmuladd.f32(float %69, float %75, float %76)
  store float %77, ptr %10, align 4
  br label %78

78:                                               ; preds = %59
  %79 = load i32, ptr %7, align 4
  %80 = add nsw i32 %79, 1
  store i32 %80, ptr %7, align 4
  br label %56, !llvm.loop !16

81:                                               ; preds = %56
  %82 = load ptr, ptr %5, align 8
  %83 = call i32 @fmref_fb_ensure_writable(ptr noundef %82, i32 noundef 1)
  %84 = load float, ptr %10, align 4
  %85 = load ptr, ptr %5, align 8
  %86 = getelementptr inbounds %struct.FloatBuffer, ptr %85, i32 0, i32 0
  %87 = load ptr, ptr %5, align 8
  %88 = getelementptr inbounds %struct.FloatBuffer, ptr %87, i32 0, i32 2
  %89 = load i32, ptr %88, align 4
  %90 = add nsw i32 %89, 1
  store i32 %90, ptr %88, align 4
  %91 = sext i32 %89 to i64
  %92 = getelementptr inbounds [200 x float], ptr %86, i64 0, i64 %91
  store float %84, ptr %92, align 4
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare float @llvm.fmuladd.f32(float, float, float) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @fmref_fb_ensure_writable(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store i32 %1, ptr %5, align 4
  %7 = load ptr, ptr %4, align 8
  %8 = getelementptr inbounds %struct.FloatBuffer, ptr %7, i32 0, i32 2
  %9 = load i32, ptr %8, align 4
  %10 = sub nsw i32 200, %9
  store i32 %10, ptr %6, align 4
  %11 = load i32, ptr %6, align 4
  %12 = load i32, ptr %5, align 4
  %13 = icmp sge i32 %11, %12
  br i1 %13, label %14, label %15

14:                                               ; preds = %2
  store i32 1, ptr %3, align 4
  br label %26

15:                                               ; preds = %2
  %16 = load ptr, ptr %4, align 8
  call void @fmref_fb_compact(ptr noundef %16)
  %17 = load ptr, ptr %4, align 8
  %18 = getelementptr inbounds %struct.FloatBuffer, ptr %17, i32 0, i32 2
  %19 = load i32, ptr %18, align 4
  %20 = sub nsw i32 200, %19
  store i32 %20, ptr %6, align 4
  %21 = load i32, ptr %6, align 4
  %22 = load i32, ptr %5, align 4
  %23 = icmp sge i32 %21, %22
  br i1 %23, label %24, label %25

24:                                               ; preds = %15
  store i32 1, ptr %3, align 4
  br label %26

25:                                               ; preds = %15
  store i32 0, ptr %3, align 4
  br label %26

26:                                               ; preds = %25, %24, %14
  %27 = load i32, ptr %3, align 4
  ret i32 %27
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @fmref_fb_compact(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  %6 = load ptr, ptr %2, align 8
  %7 = getelementptr inbounds %struct.FloatBuffer, ptr %6, i32 0, i32 0
  %8 = getelementptr inbounds [200 x float], ptr %7, i64 0, i64 0
  store ptr %8, ptr %5, align 8
  %9 = load ptr, ptr %2, align 8
  %10 = getelementptr inbounds %struct.FloatBuffer, ptr %9, i32 0, i32 0
  %11 = getelementptr inbounds [200 x float], ptr %10, i64 0, i64 0
  %12 = load ptr, ptr %2, align 8
  %13 = getelementptr inbounds %struct.FloatBuffer, ptr %12, i32 0, i32 1
  %14 = load i32, ptr %13, align 4
  %15 = sext i32 %14 to i64
  %16 = getelementptr inbounds float, ptr %11, i64 %15
  store ptr %16, ptr %4, align 8
  store i32 0, ptr %3, align 4
  br label %17

17:                                               ; preds = %37, %1
  %18 = load i32, ptr %3, align 4
  %19 = load ptr, ptr %2, align 8
  %20 = getelementptr inbounds %struct.FloatBuffer, ptr %19, i32 0, i32 2
  %21 = load i32, ptr %20, align 4
  %22 = load ptr, ptr %2, align 8
  %23 = getelementptr inbounds %struct.FloatBuffer, ptr %22, i32 0, i32 1
  %24 = load i32, ptr %23, align 4
  %25 = sub nsw i32 %21, %24
  %26 = icmp slt i32 %18, %25
  br i1 %26, label %27, label %40

27:                                               ; preds = %17
  %28 = load ptr, ptr %4, align 8
  %29 = load i32, ptr %3, align 4
  %30 = sext i32 %29 to i64
  %31 = getelementptr inbounds i8, ptr %28, i64 %30
  %32 = load i8, ptr %31, align 1
  %33 = load ptr, ptr %5, align 8
  %34 = load i32, ptr %3, align 4
  %35 = sext i32 %34 to i64
  %36 = getelementptr inbounds i8, ptr %33, i64 %35
  store i8 %32, ptr %36, align 1
  br label %37

37:                                               ; preds = %27
  %38 = load i32, ptr %3, align 4
  %39 = add nsw i32 %38, 1
  store i32 %39, ptr %3, align 4
  br label %17, !llvm.loop !17

40:                                               ; preds = %17
  %41 = load ptr, ptr %2, align 8
  %42 = getelementptr inbounds %struct.FloatBuffer, ptr %41, i32 0, i32 1
  %43 = load i32, ptr %42, align 4
  %44 = load ptr, ptr %2, align 8
  %45 = getelementptr inbounds %struct.FloatBuffer, ptr %44, i32 0, i32 2
  %46 = load i32, ptr %45, align 4
  %47 = sub nsw i32 %46, %43
  store i32 %47, ptr %45, align 4
  %48 = load ptr, ptr %2, align 8
  %49 = getelementptr inbounds %struct.FloatBuffer, ptr %48, i32 0, i32 1
  store i32 0, ptr %49, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @fmref___ieee754_rem_pio2f(float noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca float, align 4
  %5 = alloca ptr, align 8
  %6 = alloca float, align 4
  %7 = alloca float, align 4
  %8 = alloca float, align 4
  %9 = alloca float, align 4
  %10 = alloca float, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca %union.ieee_float_shape_type, align 4
  %17 = alloca i32, align 4
  %18 = alloca %union.ieee_float_shape_type, align 4
  %19 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  %20 = load float, ptr %4, align 4
  store float %20, ptr %16, align 4
  %21 = load i32, ptr %16, align 4
  store i32 %21, ptr %15, align 4
  %22 = load i32, ptr %15, align 4
  %23 = and i32 %22, 2147483647
  store i32 %23, ptr %14, align 4
  %24 = load i32, ptr %14, align 4
  %25 = icmp sle i32 %24, 1061752792
  br i1 %25, label %26, label %32

26:                                               ; preds = %2
  %27 = load float, ptr %4, align 4
  %28 = load ptr, ptr %5, align 8
  %29 = getelementptr inbounds float, ptr %28, i64 0
  store float %27, ptr %29, align 4
  %30 = load ptr, ptr %5, align 8
  %31 = getelementptr inbounds float, ptr %30, i64 1
  store float 0.000000e+00, ptr %31, align 4
  store i32 0, ptr %3, align 4
  br label %262

32:                                               ; preds = %2
  %33 = load i32, ptr %14, align 4
  %34 = icmp slt i32 %33, 1075235812
  br i1 %34, label %35, label %108

35:                                               ; preds = %32
  %36 = load i32, ptr %15, align 4
  %37 = icmp sgt i32 %36, 0
  br i1 %37, label %38, label %73

38:                                               ; preds = %35
  %39 = load float, ptr %4, align 4
  %40 = fsub float %39, 0x3FF921F000000000
  store float %40, ptr %6, align 4
  %41 = load i32, ptr %14, align 4
  %42 = and i32 %41, -16
  %43 = icmp ne i32 %42, 1070141392
  br i1 %43, label %44, label %57

44:                                               ; preds = %38
  %45 = load float, ptr %6, align 4
  %46 = fsub float %45, 0x3EE6A88860000000
  %47 = load ptr, ptr %5, align 8
  %48 = getelementptr inbounds float, ptr %47, i64 0
  store float %46, ptr %48, align 4
  %49 = load float, ptr %6, align 4
  %50 = load ptr, ptr %5, align 8
  %51 = getelementptr inbounds float, ptr %50, i64 0
  %52 = load float, ptr %51, align 4
  %53 = fsub float %49, %52
  %54 = fsub float %53, 0x3EE6A88860000000
  %55 = load ptr, ptr %5, align 8
  %56 = getelementptr inbounds float, ptr %55, i64 1
  store float %54, ptr %56, align 4
  br label %72

57:                                               ; preds = %38
  %58 = load float, ptr %6, align 4
  %59 = fsub float %58, 0x3EE6A88000000000
  store float %59, ptr %6, align 4
  %60 = load float, ptr %6, align 4
  %61 = fsub float %60, 0x3DD0B46100000000
  %62 = load ptr, ptr %5, align 8
  %63 = getelementptr inbounds float, ptr %62, i64 0
  store float %61, ptr %63, align 4
  %64 = load float, ptr %6, align 4
  %65 = load ptr, ptr %5, align 8
  %66 = getelementptr inbounds float, ptr %65, i64 0
  %67 = load float, ptr %66, align 4
  %68 = fsub float %64, %67
  %69 = fsub float %68, 0x3DD0B46100000000
  %70 = load ptr, ptr %5, align 8
  %71 = getelementptr inbounds float, ptr %70, i64 1
  store float %69, ptr %71, align 4
  br label %72

72:                                               ; preds = %57, %44
  store i32 1, ptr %3, align 4
  br label %262

73:                                               ; preds = %35
  %74 = load float, ptr %4, align 4
  %75 = fadd float %74, 0x3FF921F000000000
  store float %75, ptr %6, align 4
  %76 = load i32, ptr %14, align 4
  %77 = and i32 %76, -16
  %78 = icmp ne i32 %77, 1070141392
  br i1 %78, label %79, label %92

79:                                               ; preds = %73
  %80 = load float, ptr %6, align 4
  %81 = fadd float %80, 0x3EE6A88860000000
  %82 = load ptr, ptr %5, align 8
  %83 = getelementptr inbounds float, ptr %82, i64 0
  store float %81, ptr %83, align 4
  %84 = load float, ptr %6, align 4
  %85 = load ptr, ptr %5, align 8
  %86 = getelementptr inbounds float, ptr %85, i64 0
  %87 = load float, ptr %86, align 4
  %88 = fsub float %84, %87
  %89 = fadd float %88, 0x3EE6A88860000000
  %90 = load ptr, ptr %5, align 8
  %91 = getelementptr inbounds float, ptr %90, i64 1
  store float %89, ptr %91, align 4
  br label %107

92:                                               ; preds = %73
  %93 = load float, ptr %6, align 4
  %94 = fadd float %93, 0x3EE6A88000000000
  store float %94, ptr %6, align 4
  %95 = load float, ptr %6, align 4
  %96 = fadd float %95, 0x3DD0B46100000000
  %97 = load ptr, ptr %5, align 8
  %98 = getelementptr inbounds float, ptr %97, i64 0
  store float %96, ptr %98, align 4
  %99 = load float, ptr %6, align 4
  %100 = load ptr, ptr %5, align 8
  %101 = getelementptr inbounds float, ptr %100, i64 0
  %102 = load float, ptr %101, align 4
  %103 = fsub float %99, %102
  %104 = fadd float %103, 0x3DD0B46100000000
  %105 = load ptr, ptr %5, align 8
  %106 = getelementptr inbounds float, ptr %105, i64 1
  store float %104, ptr %106, align 4
  br label %107

107:                                              ; preds = %92, %79
  store i32 -1, ptr %3, align 4
  br label %262

108:                                              ; preds = %32
  %109 = load i32, ptr %14, align 4
  %110 = icmp sle i32 %109, 1128861568
  br i1 %110, label %111, label %243

111:                                              ; preds = %108
  %112 = load float, ptr %4, align 4
  %113 = call float @fmref___fabsf(float noundef %112)
  store float %113, ptr %8, align 4
  %114 = load float, ptr %8, align 4
  %115 = call float @llvm.fmuladd.f32(float %114, float 0x3FE45F3080000000, float 5.000000e-01)
  %116 = fptosi float %115 to i32
  store i32 %116, ptr %13, align 4
  %117 = load i32, ptr %13, align 4
  %118 = sitofp i32 %117 to float
  store float %118, ptr %10, align 4
  %119 = load float, ptr %8, align 4
  %120 = load float, ptr %10, align 4
  %121 = fneg float %120
  %122 = call float @llvm.fmuladd.f32(float %121, float 0x3FF921F000000000, float %119)
  store float %122, ptr %9, align 4
  %123 = load float, ptr %10, align 4
  %124 = fmul float %123, 0x3EE6A88860000000
  store float %124, ptr %7, align 4
  %125 = load i32, ptr %13, align 4
  %126 = icmp slt i32 %125, 32
  br i1 %126, label %127, label %142

127:                                              ; preds = %111
  %128 = load i32, ptr %14, align 4
  %129 = and i32 %128, -256
  %130 = load i32, ptr %13, align 4
  %131 = sub nsw i32 %130, 1
  %132 = sext i32 %131 to i64
  %133 = getelementptr inbounds [32 x i32], ptr @fmref_npio2_hw, i64 0, i64 %132
  %134 = load i32, ptr %133, align 4
  %135 = icmp ne i32 %129, %134
  br i1 %135, label %136, label %142

136:                                              ; preds = %127
  %137 = load float, ptr %9, align 4
  %138 = load float, ptr %7, align 4
  %139 = fsub float %137, %138
  %140 = load ptr, ptr %5, align 8
  %141 = getelementptr inbounds float, ptr %140, i64 0
  store float %139, ptr %141, align 4
  br label %214

142:                                              ; preds = %127, %111
  %143 = load i32, ptr %14, align 4
  %144 = ashr i32 %143, 23
  store i32 %144, ptr %12, align 4
  %145 = load float, ptr %9, align 4
  %146 = load float, ptr %7, align 4
  %147 = fsub float %145, %146
  %148 = load ptr, ptr %5, align 8
  %149 = getelementptr inbounds float, ptr %148, i64 0
  store float %147, ptr %149, align 4
  %150 = load ptr, ptr %5, align 8
  %151 = getelementptr inbounds float, ptr %150, i64 0
  %152 = load float, ptr %151, align 4
  store float %152, ptr %18, align 4
  %153 = load i32, ptr %18, align 4
  store i32 %153, ptr %17, align 4
  %154 = load i32, ptr %12, align 4
  %155 = load i32, ptr %17, align 4
  %156 = lshr i32 %155, 23
  %157 = and i32 %156, 255
  %158 = sub i32 %154, %157
  store i32 %158, ptr %11, align 4
  %159 = load i32, ptr %11, align 4
  %160 = icmp sgt i32 %159, 8
  br i1 %160, label %161, label %213

161:                                              ; preds = %142
  %162 = load float, ptr %9, align 4
  store float %162, ptr %8, align 4
  %163 = load float, ptr %10, align 4
  %164 = fmul float %163, 0x3EE6A88000000000
  store float %164, ptr %7, align 4
  %165 = load float, ptr %8, align 4
  %166 = load float, ptr %7, align 4
  %167 = fsub float %165, %166
  store float %167, ptr %9, align 4
  %168 = load float, ptr %10, align 4
  %169 = load float, ptr %8, align 4
  %170 = load float, ptr %9, align 4
  %171 = fsub float %169, %170
  %172 = load float, ptr %7, align 4
  %173 = fsub float %171, %172
  %174 = fneg float %173
  %175 = call float @llvm.fmuladd.f32(float %168, float 0x3DD0B46100000000, float %174)
  store float %175, ptr %7, align 4
  %176 = load float, ptr %9, align 4
  %177 = load float, ptr %7, align 4
  %178 = fsub float %176, %177
  %179 = load ptr, ptr %5, align 8
  %180 = getelementptr inbounds float, ptr %179, i64 0
  store float %178, ptr %180, align 4
  %181 = load ptr, ptr %5, align 8
  %182 = getelementptr inbounds float, ptr %181, i64 0
  %183 = load float, ptr %182, align 4
  store float %183, ptr %19, align 4
  %184 = load i32, ptr %19, align 4
  store i32 %184, ptr %17, align 4
  %185 = load i32, ptr %12, align 4
  %186 = load i32, ptr %17, align 4
  %187 = lshr i32 %186, 23
  %188 = and i32 %187, 255
  %189 = sub i32 %185, %188
  store i32 %189, ptr %11, align 4
  %190 = load i32, ptr %11, align 4
  %191 = icmp sgt i32 %190, 25
  br i1 %191, label %192, label %212

192:                                              ; preds = %161
  %193 = load float, ptr %9, align 4
  store float %193, ptr %8, align 4
  %194 = load float, ptr %10, align 4
  %195 = fmul float %194, 0x3DD0B46000000000
  store float %195, ptr %7, align 4
  %196 = load float, ptr %8, align 4
  %197 = load float, ptr %7, align 4
  %198 = fsub float %196, %197
  store float %198, ptr %9, align 4
  %199 = load float, ptr %10, align 4
  %200 = load float, ptr %8, align 4
  %201 = load float, ptr %9, align 4
  %202 = fsub float %200, %201
  %203 = load float, ptr %7, align 4
  %204 = fsub float %202, %203
  %205 = fneg float %204
  %206 = call float @llvm.fmuladd.f32(float %199, float 0x3C91A62640000000, float %205)
  store float %206, ptr %7, align 4
  %207 = load float, ptr %9, align 4
  %208 = load float, ptr %7, align 4
  %209 = fsub float %207, %208
  %210 = load ptr, ptr %5, align 8
  %211 = getelementptr inbounds float, ptr %210, i64 0
  store float %209, ptr %211, align 4
  br label %212

212:                                              ; preds = %192, %161
  br label %213

213:                                              ; preds = %212, %142
  br label %214

214:                                              ; preds = %213, %136
  %215 = load float, ptr %9, align 4
  %216 = load ptr, ptr %5, align 8
  %217 = getelementptr inbounds float, ptr %216, i64 0
  %218 = load float, ptr %217, align 4
  %219 = fsub float %215, %218
  %220 = load float, ptr %7, align 4
  %221 = fsub float %219, %220
  %222 = load ptr, ptr %5, align 8
  %223 = getelementptr inbounds float, ptr %222, i64 1
  store float %221, ptr %223, align 4
  %224 = load i32, ptr %15, align 4
  %225 = icmp slt i32 %224, 0
  br i1 %225, label %226, label %241

226:                                              ; preds = %214
  %227 = load ptr, ptr %5, align 8
  %228 = getelementptr inbounds float, ptr %227, i64 0
  %229 = load float, ptr %228, align 4
  %230 = fneg float %229
  %231 = load ptr, ptr %5, align 8
  %232 = getelementptr inbounds float, ptr %231, i64 0
  store float %230, ptr %232, align 4
  %233 = load ptr, ptr %5, align 8
  %234 = getelementptr inbounds float, ptr %233, i64 1
  %235 = load float, ptr %234, align 4
  %236 = fneg float %235
  %237 = load ptr, ptr %5, align 8
  %238 = getelementptr inbounds float, ptr %237, i64 1
  store float %236, ptr %238, align 4
  %239 = load i32, ptr %13, align 4
  %240 = sub nsw i32 0, %239
  store i32 %240, ptr %3, align 4
  br label %262

241:                                              ; preds = %214
  %242 = load i32, ptr %13, align 4
  store i32 %242, ptr %3, align 4
  br label %262

243:                                              ; preds = %108
  %244 = load i32, ptr %14, align 4
  %245 = icmp sge i32 %244, 2139095040
  br i1 %245, label %246, label %254

246:                                              ; preds = %243
  %247 = load float, ptr %4, align 4
  %248 = load float, ptr %4, align 4
  %249 = fsub float %247, %248
  %250 = load ptr, ptr %5, align 8
  %251 = getelementptr inbounds float, ptr %250, i64 1
  store float %249, ptr %251, align 4
  %252 = load ptr, ptr %5, align 8
  %253 = getelementptr inbounds float, ptr %252, i64 0
  store float %249, ptr %253, align 4
  store i32 0, ptr %3, align 4
  br label %262

254:                                              ; preds = %243
  %255 = load float, ptr %4, align 4
  %256 = load float, ptr %4, align 4
  %257 = fsub float %255, %256
  %258 = load ptr, ptr %5, align 8
  %259 = getelementptr inbounds float, ptr %258, i64 1
  store float %257, ptr %259, align 4
  %260 = load ptr, ptr %5, align 8
  %261 = getelementptr inbounds float, ptr %260, i64 0
  store float %257, ptr %261, align 4
  store i32 0, ptr %3, align 4
  br label %262

262:                                              ; preds = %254, %246, %241, %226, %107, %72, %26
  %263 = load i32, ptr %3, align 4
  ret i32 %263
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local float @fmref___fabsf(float noundef %0) #0 {
  %2 = alloca float, align 4
  %3 = alloca i32, align 4
  %4 = alloca %union.ieee_float_shape_type, align 4
  %5 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %2, align 4
  %6 = load float, ptr %2, align 4
  store float %6, ptr %4, align 4
  %7 = load i32, ptr %4, align 4
  store i32 %7, ptr %3, align 4
  %8 = load i32, ptr %3, align 4
  %9 = and i32 %8, 2147483647
  store i32 %9, ptr %5, align 4
  %10 = load float, ptr %5, align 4
  store float %10, ptr %2, align 4
  %11 = load float, ptr %2, align 4
  ret float %11
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local float @fmref___kernel_cosf(float noundef %0, float noundef %1) #0 {
  %3 = alloca float, align 4
  %4 = alloca float, align 4
  %5 = alloca float, align 4
  %6 = alloca float, align 4
  %7 = alloca float, align 4
  %8 = alloca float, align 4
  %9 = alloca float, align 4
  %10 = alloca float, align 4
  %11 = alloca i32, align 4
  %12 = alloca %union.ieee_float_shape_type, align 4
  %13 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %4, align 4
  store float %1, ptr %5, align 4
  %14 = load float, ptr %4, align 4
  store float %14, ptr %12, align 4
  %15 = load i32, ptr %12, align 4
  store i32 %15, ptr %11, align 4
  %16 = load i32, ptr %11, align 4
  %17 = and i32 %16, 2147483647
  store i32 %17, ptr %11, align 4
  %18 = load i32, ptr %11, align 4
  %19 = icmp slt i32 %18, 838860800
  br i1 %19, label %20, label %26

20:                                               ; preds = %2
  %21 = load float, ptr %4, align 4
  %22 = fptosi float %21 to i32
  %23 = icmp eq i32 %22, 0
  br i1 %23, label %24, label %25

24:                                               ; preds = %20
  store float 1.000000e+00, ptr %3, align 4
  br label %82

25:                                               ; preds = %20
  br label %26

26:                                               ; preds = %25, %2
  %27 = load float, ptr %4, align 4
  %28 = load float, ptr %4, align 4
  %29 = fmul float %27, %28
  store float %29, ptr %8, align 4
  %30 = load float, ptr %8, align 4
  %31 = load float, ptr %8, align 4
  %32 = load float, ptr %8, align 4
  %33 = load float, ptr %8, align 4
  %34 = load float, ptr %8, align 4
  %35 = load float, ptr %8, align 4
  %36 = call float @llvm.fmuladd.f32(float %35, float 0xBDA8FAE9C0000000, float 0x3E21EE9EC0000000)
  %37 = call float @llvm.fmuladd.f32(float %34, float %36, float 0xBE927E4F80000000)
  %38 = call float @llvm.fmuladd.f32(float %33, float %37, float 0x3EFA01A020000000)
  %39 = call float @llvm.fmuladd.f32(float %32, float %38, float 0xBF56C16C20000000)
  %40 = call float @llvm.fmuladd.f32(float %31, float %39, float 0x3FA5555560000000)
  %41 = fmul float %30, %40
  store float %41, ptr %9, align 4
  %42 = load i32, ptr %11, align 4
  %43 = icmp slt i32 %42, 1050253722
  br i1 %43, label %44, label %56

44:                                               ; preds = %26
  %45 = load float, ptr %8, align 4
  %46 = load float, ptr %8, align 4
  %47 = load float, ptr %9, align 4
  %48 = load float, ptr %4, align 4
  %49 = load float, ptr %5, align 4
  %50 = fmul float %48, %49
  %51 = fneg float %50
  %52 = call float @llvm.fmuladd.f32(float %46, float %47, float %51)
  %53 = fneg float %52
  %54 = call float @llvm.fmuladd.f32(float 5.000000e-01, float %45, float %53)
  %55 = fsub float 1.000000e+00, %54
  store float %55, ptr %3, align 4
  br label %82

56:                                               ; preds = %26
  %57 = load i32, ptr %11, align 4
  %58 = icmp sgt i32 %57, 1061683200
  br i1 %58, label %59, label %60

59:                                               ; preds = %56
  store float 2.812500e-01, ptr %10, align 4
  br label %64

60:                                               ; preds = %56
  %61 = load i32, ptr %11, align 4
  %62 = sub nsw i32 %61, 16777216
  store i32 %62, ptr %13, align 4
  %63 = load float, ptr %13, align 4
  store float %63, ptr %10, align 4
  br label %64

64:                                               ; preds = %60, %59
  %65 = load float, ptr %8, align 4
  %66 = load float, ptr %10, align 4
  %67 = fneg float %66
  %68 = call float @llvm.fmuladd.f32(float 5.000000e-01, float %65, float %67)
  store float %68, ptr %7, align 4
  %69 = load float, ptr %10, align 4
  %70 = fsub float 1.000000e+00, %69
  store float %70, ptr %6, align 4
  %71 = load float, ptr %6, align 4
  %72 = load float, ptr %7, align 4
  %73 = load float, ptr %8, align 4
  %74 = load float, ptr %9, align 4
  %75 = load float, ptr %4, align 4
  %76 = load float, ptr %5, align 4
  %77 = fmul float %75, %76
  %78 = fneg float %77
  %79 = call float @llvm.fmuladd.f32(float %73, float %74, float %78)
  %80 = fsub float %72, %79
  %81 = fsub float %71, %80
  store float %81, ptr %3, align 4
  br label %82

82:                                               ; preds = %64, %44, %24
  %83 = load float, ptr %3, align 4
  ret float %83
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local float @fmref___kernel_sinf(float noundef %0, float noundef %1, i32 noundef %2) #0 {
  %4 = alloca float, align 4
  %5 = alloca float, align 4
  %6 = alloca float, align 4
  %7 = alloca i32, align 4
  %8 = alloca float, align 4
  %9 = alloca float, align 4
  %10 = alloca float, align 4
  %11 = alloca i32, align 4
  %12 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %5, align 4
  store float %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  %13 = load float, ptr %5, align 4
  store float %13, ptr %12, align 4
  %14 = load i32, ptr %12, align 4
  store i32 %14, ptr %11, align 4
  %15 = load i32, ptr %11, align 4
  %16 = and i32 %15, 2147483647
  store i32 %16, ptr %11, align 4
  %17 = load i32, ptr %11, align 4
  %18 = icmp slt i32 %17, 838860800
  br i1 %18, label %19, label %26

19:                                               ; preds = %3
  %20 = load float, ptr %5, align 4
  %21 = fptosi float %20 to i32
  %22 = icmp eq i32 %21, 0
  br i1 %22, label %23, label %25

23:                                               ; preds = %19
  %24 = load float, ptr %5, align 4
  store float %24, ptr %4, align 4
  br label %66

25:                                               ; preds = %19
  br label %26

26:                                               ; preds = %25, %3
  %27 = load float, ptr %5, align 4
  %28 = load float, ptr %5, align 4
  %29 = fmul float %27, %28
  store float %29, ptr %8, align 4
  %30 = load float, ptr %8, align 4
  %31 = load float, ptr %5, align 4
  %32 = fmul float %30, %31
  store float %32, ptr %10, align 4
  %33 = load float, ptr %8, align 4
  %34 = load float, ptr %8, align 4
  %35 = load float, ptr %8, align 4
  %36 = load float, ptr %8, align 4
  %37 = call float @llvm.fmuladd.f32(float %36, float 0x3DE5D93A60000000, float 0xBE5AE5E680000000)
  %38 = call float @llvm.fmuladd.f32(float %35, float %37, float 0x3EC71DE360000000)
  %39 = call float @llvm.fmuladd.f32(float %34, float %38, float 0xBF2A01A020000000)
  %40 = call float @llvm.fmuladd.f32(float %33, float %39, float 0x3F81111120000000)
  store float %40, ptr %9, align 4
  %41 = load i32, ptr %7, align 4
  %42 = icmp eq i32 %41, 0
  br i1 %42, label %43, label %50

43:                                               ; preds = %26
  %44 = load float, ptr %5, align 4
  %45 = load float, ptr %10, align 4
  %46 = load float, ptr %8, align 4
  %47 = load float, ptr %9, align 4
  %48 = call float @llvm.fmuladd.f32(float %46, float %47, float 0xBFC5555560000000)
  %49 = call float @llvm.fmuladd.f32(float %45, float %48, float %44)
  store float %49, ptr %4, align 4
  br label %66

50:                                               ; preds = %26
  %51 = load float, ptr %5, align 4
  %52 = load float, ptr %8, align 4
  %53 = load float, ptr %6, align 4
  %54 = load float, ptr %10, align 4
  %55 = load float, ptr %9, align 4
  %56 = fmul float %54, %55
  %57 = fneg float %56
  %58 = call float @llvm.fmuladd.f32(float 5.000000e-01, float %53, float %57)
  %59 = load float, ptr %6, align 4
  %60 = fneg float %59
  %61 = call float @llvm.fmuladd.f32(float %52, float %58, float %60)
  %62 = load float, ptr %10, align 4
  %63 = fneg float %62
  %64 = call float @llvm.fmuladd.f32(float %63, float 0xBFC5555560000000, float %61)
  %65 = fsub float %51, %64
  store float %65, ptr %4, align 4
  br label %66

66:                                               ; preds = %50, %43, %23
  %67 = load float, ptr %4, align 4
  ret float %67
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local float @fmref___atanf(float noundef %0) #0 {
  %2 = alloca float, align 4
  %3 = alloca float, align 4
  %4 = alloca float, align 4
  %5 = alloca float, align 4
  %6 = alloca float, align 4
  %7 = alloca float, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %3, align 4
  %12 = load float, ptr %3, align 4
  store float %12, ptr %11, align 4
  %13 = load i32, ptr %11, align 4
  store i32 %13, ptr %9, align 4
  %14 = load i32, ptr %9, align 4
  %15 = and i32 %14, 2147483647
  store i32 %15, ptr %8, align 4
  %16 = load i32, ptr %8, align 4
  %17 = icmp sge i32 %16, 1350565888
  br i1 %17, label %18, label %37

18:                                               ; preds = %1
  %19 = load i32, ptr %8, align 4
  %20 = icmp sgt i32 %19, 2139095040
  br i1 %20, label %21, label %25

21:                                               ; preds = %18
  %22 = load float, ptr %3, align 4
  %23 = load float, ptr %3, align 4
  %24 = fadd float %22, %23
  store float %24, ptr %2, align 4
  br label %163

25:                                               ; preds = %18
  %26 = load i32, ptr %9, align 4
  %27 = icmp sgt i32 %26, 0
  br i1 %27, label %28, label %32

28:                                               ; preds = %25
  %29 = load float, ptr getelementptr inbounds ([4 x float], ptr @fmref_atanhi, i64 0, i64 3), align 4
  %30 = load float, ptr getelementptr inbounds ([4 x float], ptr @fmref_atanlo, i64 0, i64 3), align 4
  %31 = fadd float %29, %30
  store float %31, ptr %2, align 4
  br label %163

32:                                               ; preds = %25
  %33 = load float, ptr getelementptr inbounds ([4 x float], ptr @fmref_atanhi, i64 0, i64 3), align 4
  %34 = fneg float %33
  %35 = load float, ptr getelementptr inbounds ([4 x float], ptr @fmref_atanlo, i64 0, i64 3), align 4
  %36 = fsub float %34, %35
  store float %36, ptr %2, align 4
  br label %163

37:                                               ; preds = %1
  %38 = load i32, ptr %8, align 4
  %39 = icmp slt i32 %38, 1054867456
  br i1 %39, label %40, label %51

40:                                               ; preds = %37
  %41 = load i32, ptr %8, align 4
  %42 = icmp slt i32 %41, 822083584
  br i1 %42, label %43, label %50

43:                                               ; preds = %40
  %44 = load float, ptr %3, align 4
  %45 = fadd float 0x46293E5940000000, %44
  %46 = fcmp ogt float %45, 1.000000e+00
  br i1 %46, label %47, label %49

47:                                               ; preds = %43
  %48 = load float, ptr %3, align 4
  store float %48, ptr %2, align 4
  br label %163

49:                                               ; preds = %43
  br label %50

50:                                               ; preds = %49, %40
  store i32 -1, ptr %10, align 4
  br label %86

51:                                               ; preds = %37
  %52 = load float, ptr %3, align 4
  %53 = call float @fmref___fabsf(float noundef %52)
  store float %53, ptr %3, align 4
  %54 = load i32, ptr %8, align 4
  %55 = icmp slt i32 %54, 1066926080
  br i1 %55, label %56, label %72

56:                                               ; preds = %51
  %57 = load i32, ptr %8, align 4
  %58 = icmp slt i32 %57, 1060110336
  br i1 %58, label %59, label %65

59:                                               ; preds = %56
  store i32 0, ptr %10, align 4
  %60 = load float, ptr %3, align 4
  %61 = call float @llvm.fmuladd.f32(float 2.000000e+00, float %60, float -1.000000e+00)
  %62 = load float, ptr %3, align 4
  %63 = fadd float 2.000000e+00, %62
  %64 = fdiv float %61, %63
  store float %64, ptr %3, align 4
  br label %71

65:                                               ; preds = %56
  store i32 1, ptr %10, align 4
  %66 = load float, ptr %3, align 4
  %67 = fsub float %66, 1.000000e+00
  %68 = load float, ptr %3, align 4
  %69 = fadd float %68, 1.000000e+00
  %70 = fdiv float %67, %69
  store float %70, ptr %3, align 4
  br label %71

71:                                               ; preds = %65, %59
  br label %85

72:                                               ; preds = %51
  %73 = load i32, ptr %8, align 4
  %74 = icmp slt i32 %73, 1075576832
  br i1 %74, label %75, label %81

75:                                               ; preds = %72
  store i32 2, ptr %10, align 4
  %76 = load float, ptr %3, align 4
  %77 = fsub float %76, 1.500000e+00
  %78 = load float, ptr %3, align 4
  %79 = call float @llvm.fmuladd.f32(float 1.500000e+00, float %78, float 1.000000e+00)
  %80 = fdiv float %77, %79
  store float %80, ptr %3, align 4
  br label %84

81:                                               ; preds = %72
  store i32 3, ptr %10, align 4
  %82 = load float, ptr %3, align 4
  %83 = fdiv float -1.000000e+00, %82
  store float %83, ptr %3, align 4
  br label %84

84:                                               ; preds = %81, %75
  br label %85

85:                                               ; preds = %84, %71
  br label %86

86:                                               ; preds = %85, %50
  %87 = load float, ptr %3, align 4
  %88 = load float, ptr %3, align 4
  %89 = fmul float %87, %88
  store float %89, ptr %7, align 4
  %90 = load float, ptr %7, align 4
  %91 = load float, ptr %7, align 4
  %92 = fmul float %90, %91
  store float %92, ptr %4, align 4
  %93 = load float, ptr %7, align 4
  %94 = load float, ptr @fmref_aT, align 16
  %95 = load float, ptr %4, align 4
  %96 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 2), align 8
  %97 = load float, ptr %4, align 4
  %98 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 4), align 16
  %99 = load float, ptr %4, align 4
  %100 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 6), align 8
  %101 = load float, ptr %4, align 4
  %102 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 8), align 16
  %103 = load float, ptr %4, align 4
  %104 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 10), align 8
  %105 = call float @llvm.fmuladd.f32(float %103, float %104, float %102)
  %106 = call float @llvm.fmuladd.f32(float %101, float %105, float %100)
  %107 = call float @llvm.fmuladd.f32(float %99, float %106, float %98)
  %108 = call float @llvm.fmuladd.f32(float %97, float %107, float %96)
  %109 = call float @llvm.fmuladd.f32(float %95, float %108, float %94)
  %110 = fmul float %93, %109
  store float %110, ptr %5, align 4
  %111 = load float, ptr %4, align 4
  %112 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 1), align 4
  %113 = load float, ptr %4, align 4
  %114 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 3), align 4
  %115 = load float, ptr %4, align 4
  %116 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 5), align 4
  %117 = load float, ptr %4, align 4
  %118 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 7), align 4
  %119 = load float, ptr %4, align 4
  %120 = load float, ptr getelementptr inbounds ([11 x float], ptr @fmref_aT, i64 0, i64 9), align 4
  %121 = call float @llvm.fmuladd.f32(float %119, float %120, float %118)
  %122 = call float @llvm.fmuladd.f32(float %117, float %121, float %116)
  %123 = call float @llvm.fmuladd.f32(float %115, float %122, float %114)
  %124 = call float @llvm.fmuladd.f32(float %113, float %123, float %112)
  %125 = fmul float %111, %124
  store float %125, ptr %6, align 4
  %126 = load i32, ptr %10, align 4
  %127 = icmp slt i32 %126, 0
  br i1 %127, label %128, label %136

128:                                              ; preds = %86
  %129 = load float, ptr %3, align 4
  %130 = load float, ptr %3, align 4
  %131 = load float, ptr %5, align 4
  %132 = load float, ptr %6, align 4
  %133 = fadd float %131, %132
  %134 = fneg float %130
  %135 = call float @llvm.fmuladd.f32(float %134, float %133, float %129)
  store float %135, ptr %2, align 4
  br label %163

136:                                              ; preds = %86
  %137 = load i32, ptr %10, align 4
  %138 = sext i32 %137 to i64
  %139 = getelementptr inbounds [4 x float], ptr @fmref_atanhi, i64 0, i64 %138
  %140 = load float, ptr %139, align 4
  %141 = load float, ptr %3, align 4
  %142 = load float, ptr %5, align 4
  %143 = load float, ptr %6, align 4
  %144 = fadd float %142, %143
  %145 = load i32, ptr %10, align 4
  %146 = sext i32 %145 to i64
  %147 = getelementptr inbounds [4 x float], ptr @fmref_atanlo, i64 0, i64 %146
  %148 = load float, ptr %147, align 4
  %149 = fneg float %148
  %150 = call float @llvm.fmuladd.f32(float %141, float %144, float %149)
  %151 = load float, ptr %3, align 4
  %152 = fsub float %150, %151
  %153 = fsub float %140, %152
  store float %153, ptr %7, align 4
  %154 = load i32, ptr %9, align 4
  %155 = icmp slt i32 %154, 0
  br i1 %155, label %156, label %159

156:                                              ; preds = %136
  %157 = load float, ptr %7, align 4
  %158 = fneg float %157
  br label %161

159:                                              ; preds = %136
  %160 = load float, ptr %7, align 4
  br label %161

161:                                              ; preds = %159, %156
  %162 = phi float [ %158, %156 ], [ %160, %159 ]
  store float %162, ptr %2, align 4
  br label %163

163:                                              ; preds = %161, %128, %47, %32, %28, %21
  %164 = load float, ptr %2, align 4
  ret float %164
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local float @fmref___cosf(float noundef %0) #0 {
  %2 = alloca float, align 4
  %3 = alloca float, align 4
  %4 = alloca [2 x float], align 4
  %5 = alloca float, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %3, align 4
  store float 0.000000e+00, ptr %5, align 4
  %9 = load float, ptr %3, align 4
  store float %9, ptr %8, align 4
  %10 = load i32, ptr %8, align 4
  store i32 %10, ptr %7, align 4
  %11 = load i32, ptr %7, align 4
  %12 = and i32 %11, 2147483647
  store i32 %12, ptr %7, align 4
  %13 = load i32, ptr %7, align 4
  %14 = icmp sle i32 %13, 1061752792
  br i1 %14, label %15, label %19

15:                                               ; preds = %1
  %16 = load float, ptr %3, align 4
  %17 = load float, ptr %5, align 4
  %18 = call float @fmref___kernel_cosf(float noundef %16, float noundef %17)
  store float %18, ptr %2, align 4
  br label %58

19:                                               ; preds = %1
  %20 = load i32, ptr %7, align 4
  %21 = icmp sge i32 %20, 2139095040
  br i1 %21, label %22, label %26

22:                                               ; preds = %19
  %23 = load float, ptr %3, align 4
  %24 = load float, ptr %3, align 4
  %25 = fsub float %23, %24
  store float %25, ptr %2, align 4
  br label %58

26:                                               ; preds = %19
  %27 = load float, ptr %3, align 4
  %28 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %29 = call i32 @fmref___ieee754_rem_pio2f(float noundef %27, ptr noundef %28)
  store i32 %29, ptr %6, align 4
  %30 = load i32, ptr %6, align 4
  %31 = and i32 %30, 3
  switch i32 %31, label %52 [
    i32 0, label %32
    i32 1, label %38
    i32 2, label %45
  ]

32:                                               ; preds = %26
  %33 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %34 = load float, ptr %33, align 4
  %35 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %36 = load float, ptr %35, align 4
  %37 = call float @fmref___kernel_cosf(float noundef %34, float noundef %36)
  store float %37, ptr %2, align 4
  br label %58

38:                                               ; preds = %26
  %39 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %40 = load float, ptr %39, align 4
  %41 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %42 = load float, ptr %41, align 4
  %43 = call float @fmref___kernel_sinf(float noundef %40, float noundef %42, i32 noundef 1)
  %44 = fneg float %43
  store float %44, ptr %2, align 4
  br label %58

45:                                               ; preds = %26
  %46 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %47 = load float, ptr %46, align 4
  %48 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %49 = load float, ptr %48, align 4
  %50 = call float @fmref___kernel_cosf(float noundef %47, float noundef %49)
  %51 = fneg float %50
  store float %51, ptr %2, align 4
  br label %58

52:                                               ; preds = %26
  %53 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %54 = load float, ptr %53, align 4
  %55 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %56 = load float, ptr %55, align 4
  %57 = call float @fmref___kernel_sinf(float noundef %54, float noundef %56, i32 noundef 1)
  store float %57, ptr %2, align 4
  br label %58

58:                                               ; preds = %52, %45, %38, %32, %22, %15
  %59 = load float, ptr %2, align 4
  ret float %59
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local float @fmref___sinf(float noundef %0) #0 {
  %2 = alloca float, align 4
  %3 = alloca float, align 4
  %4 = alloca [2 x float], align 4
  %5 = alloca float, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca %union.ieee_float_shape_type, align 4
  store float %0, ptr %3, align 4
  store float 0.000000e+00, ptr %5, align 4
  %9 = load float, ptr %3, align 4
  store float %9, ptr %8, align 4
  %10 = load i32, ptr %8, align 4
  store i32 %10, ptr %7, align 4
  %11 = load i32, ptr %7, align 4
  %12 = and i32 %11, 2147483647
  store i32 %12, ptr %7, align 4
  %13 = load i32, ptr %7, align 4
  %14 = icmp sle i32 %13, 1061752792
  br i1 %14, label %15, label %19

15:                                               ; preds = %1
  %16 = load float, ptr %3, align 4
  %17 = load float, ptr %5, align 4
  %18 = call float @fmref___kernel_sinf(float noundef %16, float noundef %17, i32 noundef 0)
  store float %18, ptr %2, align 4
  br label %58

19:                                               ; preds = %1
  %20 = load i32, ptr %7, align 4
  %21 = icmp sge i32 %20, 2139095040
  br i1 %21, label %22, label %26

22:                                               ; preds = %19
  %23 = load float, ptr %3, align 4
  %24 = load float, ptr %3, align 4
  %25 = fsub float %23, %24
  store float %25, ptr %2, align 4
  br label %58

26:                                               ; preds = %19
  %27 = load float, ptr %3, align 4
  %28 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %29 = call i32 @fmref___ieee754_rem_pio2f(float noundef %27, ptr noundef %28)
  store i32 %29, ptr %6, align 4
  %30 = load i32, ptr %6, align 4
  %31 = and i32 %30, 3
  switch i32 %31, label %51 [
    i32 0, label %32
    i32 1, label %38
    i32 2, label %44
  ]

32:                                               ; preds = %26
  %33 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %34 = load float, ptr %33, align 4
  %35 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %36 = load float, ptr %35, align 4
  %37 = call float @fmref___kernel_sinf(float noundef %34, float noundef %36, i32 noundef 1)
  store float %37, ptr %2, align 4
  br label %58

38:                                               ; preds = %26
  %39 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %40 = load float, ptr %39, align 4
  %41 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %42 = load float, ptr %41, align 4
  %43 = call float @fmref___kernel_cosf(float noundef %40, float noundef %42)
  store float %43, ptr %2, align 4
  br label %58

44:                                               ; preds = %26
  %45 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %46 = load float, ptr %45, align 4
  %47 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %48 = load float, ptr %47, align 4
  %49 = call float @fmref___kernel_sinf(float noundef %46, float noundef %48, i32 noundef 1)
  %50 = fneg float %49
  store float %50, ptr %2, align 4
  br label %58

51:                                               ; preds = %26
  %52 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 0
  %53 = load float, ptr %52, align 4
  %54 = getelementptr inbounds [2 x float], ptr %4, i64 0, i64 1
  %55 = load float, ptr %54, align 4
  %56 = call float @fmref___kernel_cosf(float noundef %53, float noundef %55)
  %57 = fneg float %56
  store float %57, ptr %2, align 4
  br label %58

58:                                               ; preds = %51, %44, %38, %32, %22, %15
  %59 = load float, ptr %2, align 4
  ret float %59
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.ident = !{!0, !0}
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
