; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@adpcm_dec_compressed = dso_local global [3 x i32] [i32 0, i32 253, i32 32], align 4
@adpcm_dec_h = dso_local global [24 x i32] [i32 12, i32 -44, i32 -44, i32 212, i32 48, i32 -624, i32 128, i32 1448, i32 -840, i32 -3220, i32 3804, i32 15504, i32 15504, i32 3804, i32 -3220, i32 -840, i32 1448, i32 128, i32 -624, i32 48, i32 212, i32 -44, i32 -44, i32 12], align 16
@adpcm_dec_qq4_code4_table = dso_local global [16 x i32] [i32 0, i32 -20456, i32 -12896, i32 -8968, i32 -6288, i32 -4240, i32 -2584, i32 -1200, i32 20456, i32 12896, i32 8968, i32 6288, i32 4240, i32 2584, i32 1200, i32 0], align 16
@adpcm_dec_qq6_code6_table = dso_local global [64 x i32] [i32 -136, i32 -136, i32 -136, i32 -136, i32 -24808, i32 -21904, i32 -19008, i32 -16704, i32 -14984, i32 -13512, i32 -12280, i32 -11192, i32 -10232, i32 -9360, i32 -8576, i32 -7856, i32 -7192, i32 -6576, i32 -6000, i32 -5456, i32 -4944, i32 -4464, i32 -4008, i32 -3576, i32 -3168, i32 -2776, i32 -2400, i32 -2032, i32 -1688, i32 -1360, i32 -1040, i32 -728, i32 24808, i32 21904, i32 19008, i32 16704, i32 14984, i32 13512, i32 12280, i32 11192, i32 10232, i32 9360, i32 8576, i32 7856, i32 7192, i32 6576, i32 6000, i32 5456, i32 4944, i32 4464, i32 4008, i32 3576, i32 3168, i32 2776, i32 2400, i32 2032, i32 1688, i32 1360, i32 1040, i32 728, i32 432, i32 136, i32 -432, i32 -136], align 16
@adpcm_dec_wl_code_table = dso_local global [16 x i32] [i32 -60, i32 3042, i32 1198, i32 538, i32 334, i32 172, i32 58, i32 -30, i32 3042, i32 1198, i32 538, i32 334, i32 172, i32 58, i32 -30, i32 -60], align 16
@adpcm_dec_ilb_table = dso_local global [32 x i32] [i32 2048, i32 2093, i32 2139, i32 2186, i32 2233, i32 2282, i32 2332, i32 2383, i32 2435, i32 2489, i32 2543, i32 2599, i32 2656, i32 2714, i32 2774, i32 2834, i32 2896, i32 2960, i32 3025, i32 3091, i32 3158, i32 3228, i32 3298, i32 3371, i32 3444, i32 3520, i32 3597, i32 3676, i32 3756, i32 3838, i32 3922, i32 4008], align 16
@adpcm_dec_qq2_code2_table = dso_local global [4 x i32] [i32 -7408, i32 -1616, i32 7408, i32 1616], align 16
@adpcm_dec_wh_code_table = dso_local global [4 x i32] [i32 798, i32 -214, i32 798, i32 -214], align 16
@adpcm_dec_ilr = dso_local global i32 0, align 4
@adpcm_dec_ih = dso_local global i32 0, align 4
@adpcm_dec_dec_del_bpl = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_dec_del_dltx = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_dec_szl = dso_local global i32 0, align 4
@adpcm_dec_dec_rlt1 = dso_local global i32 0, align 4
@adpcm_dec_dec_al1 = dso_local global i32 0, align 4
@adpcm_dec_dec_rlt2 = dso_local global i32 0, align 4
@adpcm_dec_dec_al2 = dso_local global i32 0, align 4
@adpcm_dec_dec_spl = dso_local global i32 0, align 4
@adpcm_dec_dec_sl = dso_local global i32 0, align 4
@adpcm_dec_dec_detl = dso_local global i32 0, align 4
@adpcm_dec_dec_dlt = dso_local global i32 0, align 4
@adpcm_dec_il = dso_local global i32 0, align 4
@adpcm_dec_dl = dso_local global i32 0, align 4
@adpcm_dec_rl = dso_local global i32 0, align 4
@adpcm_dec_dec_nbl = dso_local global i32 0, align 4
@adpcm_dec_dec_plt = dso_local global i32 0, align 4
@adpcm_dec_dec_plt1 = dso_local global i32 0, align 4
@adpcm_dec_dec_plt2 = dso_local global i32 0, align 4
@adpcm_dec_dec_rlt = dso_local global i32 0, align 4
@adpcm_dec_dec_del_bph = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_dec_del_dhx = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_dec_szh = dso_local global i32 0, align 4
@adpcm_dec_dec_rh1 = dso_local global i32 0, align 4
@adpcm_dec_dec_ah1 = dso_local global i32 0, align 4
@adpcm_dec_dec_rh2 = dso_local global i32 0, align 4
@adpcm_dec_dec_ah2 = dso_local global i32 0, align 4
@adpcm_dec_dec_sph = dso_local global i32 0, align 4
@adpcm_dec_dec_sh = dso_local global i32 0, align 4
@adpcm_dec_dec_deth = dso_local global i32 0, align 4
@adpcm_dec_dec_dh = dso_local global i32 0, align 4
@adpcm_dec_dec_nbh = dso_local global i32 0, align 4
@adpcm_dec_dec_ph = dso_local global i32 0, align 4
@adpcm_dec_dec_ph1 = dso_local global i32 0, align 4
@adpcm_dec_dec_ph2 = dso_local global i32 0, align 4
@adpcm_dec_rh = dso_local global i32 0, align 4
@adpcm_dec_xd = dso_local global i32 0, align 4
@adpcm_dec_xs = dso_local global i32 0, align 4
@adpcm_dec_accumc = dso_local global [11 x i32] zeroinitializer, align 16
@adpcm_dec_accumd = dso_local global [11 x i32] zeroinitializer, align 16
@adpcm_dec_xout1 = dso_local global i32 0, align 4
@adpcm_dec_xout2 = dso_local global i32 0, align 4
@adpcm_dec_detl = dso_local global i32 0, align 4
@adpcm_dec_deth = dso_local global i32 0, align 4
@adpcm_dec_rlt2 = dso_local global i32 0, align 4
@adpcm_dec_rlt1 = dso_local global i32 0, align 4
@adpcm_dec_plt2 = dso_local global i32 0, align 4
@adpcm_dec_plt1 = dso_local global i32 0, align 4
@adpcm_dec_al2 = dso_local global i32 0, align 4
@adpcm_dec_al1 = dso_local global i32 0, align 4
@adpcm_dec_nbl = dso_local global i32 0, align 4
@adpcm_dec_rh2 = dso_local global i32 0, align 4
@adpcm_dec_rh1 = dso_local global i32 0, align 4
@adpcm_dec_ph2 = dso_local global i32 0, align 4
@adpcm_dec_ph1 = dso_local global i32 0, align 4
@adpcm_dec_ah2 = dso_local global i32 0, align 4
@adpcm_dec_ah1 = dso_local global i32 0, align 4
@adpcm_dec_nbh = dso_local global i32 0, align 4
@adpcm_dec_delay_dhx = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_delay_bph = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_test_data = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_result = dso_local global [6 x i32] zeroinitializer, align 16
@adpcm_dec_szl = dso_local global i32 0, align 4
@adpcm_dec_spl = dso_local global i32 0, align 4
@adpcm_dec_sl = dso_local global i32 0, align 4
@adpcm_dec_el = dso_local global i32 0, align 4
@adpcm_dec_plt = dso_local global i32 0, align 4
@adpcm_dec_rs = dso_local global i32 0, align 4
@adpcm_dec_dlt = dso_local global i32 0, align 4
@adpcm_dec_rlt = dso_local global i32 0, align 4
@adpcm_dec_sh = dso_local global i32 0, align 4
@adpcm_dec_eh = dso_local global i32 0, align 4
@adpcm_dec_dh = dso_local global i32 0, align 4
@adpcm_dec_szh = dso_local global i32 0, align 4
@adpcm_dec_sph = dso_local global i32 0, align 4
@adpcm_dec_ph = dso_local global i32 0, align 4
@adpcm_dec_yh = dso_local global i32 0, align 4
@adpcm_dec_yl = dso_local global i32 0, align 4
@adpcm_dec_dec_yh = dso_local global i32 0, align 4
@adpcm_dec_dec_rh = dso_local global i32 0, align 4

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_fabs(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  %4 = load i32, ptr %2, align 4
  %5 = icmp sge i32 %4, 0
  br i1 %5, label %6, label %8

6:                                                ; preds = %1
  %7 = load i32, ptr %2, align 4
  store i32 %7, ptr %3, align 4
  br label %11

8:                                                ; preds = %1
  %9 = load i32, ptr %2, align 4
  %10 = sub nsw i32 0, %9
  store i32 %10, ptr %3, align 4
  br label %11

11:                                               ; preds = %8, %6
  %12 = load i32, ptr %3, align 4
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_sin(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  store i32 0, ptr %4, align 4
  store i32 1, ptr %5, align 4
  br label %6

6:                                                ; preds = %9, %1
  %7 = load i32, ptr %2, align 4
  %8 = icmp sgt i32 %7, 6282
  br i1 %8, label %9, label %12

9:                                                ; preds = %6
  %10 = load i32, ptr %2, align 4
  %11 = sub nsw i32 %10, 6282
  store i32 %11, ptr %2, align 4
  br label %6, !llvm.loop !6

12:                                               ; preds = %6
  br label %13

13:                                               ; preds = %16, %12
  %14 = load i32, ptr %2, align 4
  %15 = icmp slt i32 %14, -6282
  br i1 %15, label %16, label %19

16:                                               ; preds = %13
  %17 = load i32, ptr %2, align 4
  %18 = add nsw i32 %17, 6282
  store i32 %18, ptr %2, align 4
  br label %13, !llvm.loop !8

19:                                               ; preds = %13
  %20 = load i32, ptr %2, align 4
  store i32 %20, ptr %3, align 4
  %21 = load i32, ptr %3, align 4
  store i32 %21, ptr %4, align 4
  %22 = load i32, ptr %3, align 4
  %23 = load i32, ptr %2, align 4
  %24 = load i32, ptr %2, align 4
  %25 = mul nsw i32 %23, %24
  %26 = sub nsw i32 0, %25
  %27 = mul nsw i32 %22, %26
  %28 = load i32, ptr %5, align 4
  %29 = mul nsw i32 2, %28
  %30 = load i32, ptr %5, align 4
  %31 = mul nsw i32 2, %30
  %32 = add nsw i32 %31, 1
  %33 = mul nsw i32 %29, %32
  %34 = sdiv i32 %27, %33
  store i32 %34, ptr %3, align 4
  %35 = load i32, ptr %4, align 4
  %36 = load i32, ptr %3, align 4
  %37 = add nsw i32 %35, %36
  store i32 %37, ptr %4, align 4
  %38 = load i32, ptr %5, align 4
  %39 = add nsw i32 %38, 1
  store i32 %39, ptr %5, align 4
  br label %40

40:                                               ; preds = %44, %19
  %41 = load i32, ptr %3, align 4
  %42 = call i32 @adpcm_dec_fabs(i32 noundef %41)
  %43 = icmp sge i32 %42, 1
  br i1 %43, label %44, label %63

44:                                               ; preds = %40
  %45 = load i32, ptr %3, align 4
  %46 = load i32, ptr %2, align 4
  %47 = load i32, ptr %2, align 4
  %48 = mul nsw i32 %46, %47
  %49 = sub nsw i32 0, %48
  %50 = mul nsw i32 %45, %49
  %51 = load i32, ptr %5, align 4
  %52 = mul nsw i32 2, %51
  %53 = load i32, ptr %5, align 4
  %54 = mul nsw i32 2, %53
  %55 = add nsw i32 %54, 1
  %56 = mul nsw i32 %52, %55
  %57 = sdiv i32 %50, %56
  store i32 %57, ptr %3, align 4
  %58 = load i32, ptr %4, align 4
  %59 = load i32, ptr %3, align 4
  %60 = add nsw i32 %58, %59
  store i32 %60, ptr %4, align 4
  %61 = load i32, ptr %5, align 4
  %62 = add nsw i32 %61, 1
  store i32 %62, ptr %5, align 4
  br label %40, !llvm.loop !9

63:                                               ; preds = %40
  %64 = load i32, ptr %4, align 4
  ret i32 %64
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_cos(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  %3 = load i32, ptr %2, align 4
  %4 = sub nsw i32 1570, %3
  %5 = call i32 @adpcm_dec_sin(i32 noundef %4)
  ret i32 %5
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @adpcm_dec_decode(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  store i32 %0, ptr %2, align 4
  %11 = load i32, ptr %2, align 4
  %12 = and i32 %11, 63
  store i32 %12, ptr @adpcm_dec_ilr, align 4
  %13 = load i32, ptr %2, align 4
  %14 = ashr i32 %13, 6
  store i32 %14, ptr @adpcm_dec_ih, align 4
  %15 = call i32 @adpcm_dec_filtez(ptr noundef @adpcm_dec_dec_del_bpl, ptr noundef @adpcm_dec_dec_del_dltx)
  store i32 %15, ptr @adpcm_dec_dec_szl, align 4
  %16 = load i32, ptr @adpcm_dec_dec_rlt1, align 4
  %17 = load i32, ptr @adpcm_dec_dec_al1, align 4
  %18 = load i32, ptr @adpcm_dec_dec_rlt2, align 4
  %19 = load i32, ptr @adpcm_dec_dec_al2, align 4
  %20 = call i32 @adpcm_dec_filtep(i32 noundef %16, i32 noundef %17, i32 noundef %18, i32 noundef %19)
  store i32 %20, ptr @adpcm_dec_dec_spl, align 4
  %21 = load i32, ptr @adpcm_dec_dec_spl, align 4
  %22 = load i32, ptr @adpcm_dec_dec_szl, align 4
  %23 = add nsw i32 %21, %22
  store i32 %23, ptr @adpcm_dec_dec_sl, align 4
  %24 = load i32, ptr @adpcm_dec_dec_detl, align 4
  %25 = sext i32 %24 to i64
  %26 = load i32, ptr @adpcm_dec_ilr, align 4
  %27 = ashr i32 %26, 2
  %28 = sext i32 %27 to i64
  %29 = getelementptr inbounds [16 x i32], ptr @adpcm_dec_qq4_code4_table, i64 0, i64 %28
  %30 = load i32, ptr %29, align 4
  %31 = sext i32 %30 to i64
  %32 = mul nsw i64 %25, %31
  %33 = ashr i64 %32, 15
  %34 = trunc i64 %33 to i32
  store i32 %34, ptr @adpcm_dec_dec_dlt, align 4
  %35 = load i32, ptr @adpcm_dec_dec_detl, align 4
  %36 = sext i32 %35 to i64
  %37 = load i32, ptr @adpcm_dec_il, align 4
  %38 = sext i32 %37 to i64
  %39 = getelementptr inbounds [64 x i32], ptr @adpcm_dec_qq6_code6_table, i64 0, i64 %38
  %40 = load i32, ptr %39, align 4
  %41 = sext i32 %40 to i64
  %42 = mul nsw i64 %36, %41
  %43 = ashr i64 %42, 15
  %44 = trunc i64 %43 to i32
  store i32 %44, ptr @adpcm_dec_dl, align 4
  %45 = load i32, ptr @adpcm_dec_dl, align 4
  %46 = load i32, ptr @adpcm_dec_dec_sl, align 4
  %47 = add nsw i32 %45, %46
  store i32 %47, ptr @adpcm_dec_rl, align 4
  %48 = load i32, ptr @adpcm_dec_ilr, align 4
  %49 = load i32, ptr @adpcm_dec_dec_nbl, align 4
  %50 = call i32 @adpcm_dec_logscl(i32 noundef %48, i32 noundef %49)
  store i32 %50, ptr @adpcm_dec_dec_nbl, align 4
  %51 = load i32, ptr @adpcm_dec_dec_nbl, align 4
  %52 = call i32 @adpcm_dec_scalel(i32 noundef %51, i32 noundef 8)
  store i32 %52, ptr @adpcm_dec_dec_detl, align 4
  %53 = load i32, ptr @adpcm_dec_dec_dlt, align 4
  %54 = load i32, ptr @adpcm_dec_dec_szl, align 4
  %55 = add nsw i32 %53, %54
  store i32 %55, ptr @adpcm_dec_dec_plt, align 4
  %56 = load i32, ptr @adpcm_dec_dec_dlt, align 4
  call void @adpcm_dec_upzero(i32 noundef %56, ptr noundef @adpcm_dec_dec_del_dltx, ptr noundef @adpcm_dec_dec_del_bpl)
  %57 = load i32, ptr @adpcm_dec_dec_al1, align 4
  %58 = load i32, ptr @adpcm_dec_dec_al2, align 4
  %59 = load i32, ptr @adpcm_dec_dec_plt, align 4
  %60 = load i32, ptr @adpcm_dec_dec_plt1, align 4
  %61 = load i32, ptr @adpcm_dec_dec_plt2, align 4
  %62 = call i32 @adpcm_dec_uppol2(i32 noundef %57, i32 noundef %58, i32 noundef %59, i32 noundef %60, i32 noundef %61)
  store i32 %62, ptr @adpcm_dec_dec_al2, align 4
  %63 = load i32, ptr @adpcm_dec_dec_al1, align 4
  %64 = load i32, ptr @adpcm_dec_dec_al2, align 4
  %65 = load i32, ptr @adpcm_dec_dec_plt, align 4
  %66 = load i32, ptr @adpcm_dec_dec_plt1, align 4
  %67 = call i32 @adpcm_dec_uppol1(i32 noundef %63, i32 noundef %64, i32 noundef %65, i32 noundef %66)
  store i32 %67, ptr @adpcm_dec_dec_al1, align 4
  %68 = load i32, ptr @adpcm_dec_dec_sl, align 4
  %69 = load i32, ptr @adpcm_dec_dec_dlt, align 4
  %70 = add nsw i32 %68, %69
  store i32 %70, ptr @adpcm_dec_dec_rlt, align 4
  %71 = load i32, ptr @adpcm_dec_dec_rlt1, align 4
  store i32 %71, ptr @adpcm_dec_dec_rlt2, align 4
  %72 = load i32, ptr @adpcm_dec_dec_rlt, align 4
  store i32 %72, ptr @adpcm_dec_dec_rlt1, align 4
  %73 = load i32, ptr @adpcm_dec_dec_plt1, align 4
  store i32 %73, ptr @adpcm_dec_dec_plt2, align 4
  %74 = load i32, ptr @adpcm_dec_dec_plt, align 4
  store i32 %74, ptr @adpcm_dec_dec_plt1, align 4
  %75 = call i32 @adpcm_dec_filtez(ptr noundef @adpcm_dec_dec_del_bph, ptr noundef @adpcm_dec_dec_del_dhx)
  store i32 %75, ptr @adpcm_dec_dec_szh, align 4
  %76 = load i32, ptr @adpcm_dec_dec_rh1, align 4
  %77 = load i32, ptr @adpcm_dec_dec_ah1, align 4
  %78 = load i32, ptr @adpcm_dec_dec_rh2, align 4
  %79 = load i32, ptr @adpcm_dec_dec_ah2, align 4
  %80 = call i32 @adpcm_dec_filtep(i32 noundef %76, i32 noundef %77, i32 noundef %78, i32 noundef %79)
  store i32 %80, ptr @adpcm_dec_dec_sph, align 4
  %81 = load i32, ptr @adpcm_dec_dec_sph, align 4
  %82 = load i32, ptr @adpcm_dec_dec_szh, align 4
  %83 = add nsw i32 %81, %82
  store i32 %83, ptr @adpcm_dec_dec_sh, align 4
  %84 = load i32, ptr @adpcm_dec_dec_deth, align 4
  %85 = sext i32 %84 to i64
  %86 = load i32, ptr @adpcm_dec_ih, align 4
  %87 = sext i32 %86 to i64
  %88 = getelementptr inbounds [4 x i32], ptr @adpcm_dec_qq2_code2_table, i64 0, i64 %87
  %89 = load i32, ptr %88, align 4
  %90 = sext i32 %89 to i64
  %91 = mul nsw i64 %85, %90
  %92 = ashr i64 %91, 15
  %93 = trunc i64 %92 to i32
  store i32 %93, ptr @adpcm_dec_dec_dh, align 4
  %94 = load i32, ptr @adpcm_dec_ih, align 4
  %95 = load i32, ptr @adpcm_dec_dec_nbh, align 4
  %96 = call i32 @adpcm_dec_logsch(i32 noundef %94, i32 noundef %95)
  store i32 %96, ptr @adpcm_dec_dec_nbh, align 4
  %97 = load i32, ptr @adpcm_dec_dec_nbh, align 4
  %98 = call i32 @adpcm_dec_scalel(i32 noundef %97, i32 noundef 10)
  store i32 %98, ptr @adpcm_dec_dec_deth, align 4
  %99 = load i32, ptr @adpcm_dec_dec_dh, align 4
  %100 = load i32, ptr @adpcm_dec_dec_szh, align 4
  %101 = add nsw i32 %99, %100
  store i32 %101, ptr @adpcm_dec_dec_ph, align 4
  %102 = load i32, ptr @adpcm_dec_dec_dh, align 4
  call void @adpcm_dec_upzero(i32 noundef %102, ptr noundef @adpcm_dec_dec_del_dhx, ptr noundef @adpcm_dec_dec_del_bph)
  %103 = load i32, ptr @adpcm_dec_dec_ah1, align 4
  %104 = load i32, ptr @adpcm_dec_dec_ah2, align 4
  %105 = load i32, ptr @adpcm_dec_dec_ph, align 4
  %106 = load i32, ptr @adpcm_dec_dec_ph1, align 4
  %107 = load i32, ptr @adpcm_dec_dec_ph2, align 4
  %108 = call i32 @adpcm_dec_uppol2(i32 noundef %103, i32 noundef %104, i32 noundef %105, i32 noundef %106, i32 noundef %107)
  store i32 %108, ptr @adpcm_dec_dec_ah2, align 4
  %109 = load i32, ptr @adpcm_dec_dec_ah1, align 4
  %110 = load i32, ptr @adpcm_dec_dec_ah2, align 4
  %111 = load i32, ptr @adpcm_dec_dec_ph, align 4
  %112 = load i32, ptr @adpcm_dec_dec_ph1, align 4
  %113 = call i32 @adpcm_dec_uppol1(i32 noundef %109, i32 noundef %110, i32 noundef %111, i32 noundef %112)
  store i32 %113, ptr @adpcm_dec_dec_ah1, align 4
  %114 = load i32, ptr @adpcm_dec_dec_sh, align 4
  %115 = load i32, ptr @adpcm_dec_dec_dh, align 4
  %116 = add nsw i32 %114, %115
  store i32 %116, ptr @adpcm_dec_rh, align 4
  %117 = load i32, ptr @adpcm_dec_dec_rh1, align 4
  store i32 %117, ptr @adpcm_dec_dec_rh2, align 4
  %118 = load i32, ptr @adpcm_dec_rh, align 4
  store i32 %118, ptr @adpcm_dec_dec_rh1, align 4
  %119 = load i32, ptr @adpcm_dec_dec_ph1, align 4
  store i32 %119, ptr @adpcm_dec_dec_ph2, align 4
  %120 = load i32, ptr @adpcm_dec_dec_ph, align 4
  store i32 %120, ptr @adpcm_dec_dec_ph1, align 4
  %121 = load i32, ptr @adpcm_dec_rl, align 4
  %122 = load i32, ptr @adpcm_dec_rh, align 4
  %123 = sub nsw i32 %121, %122
  store i32 %123, ptr @adpcm_dec_xd, align 4
  %124 = load i32, ptr @adpcm_dec_rl, align 4
  %125 = load i32, ptr @adpcm_dec_rh, align 4
  %126 = add nsw i32 %124, %125
  store i32 %126, ptr @adpcm_dec_xs, align 4
  store ptr @adpcm_dec_h, ptr %6, align 8
  store ptr @adpcm_dec_accumc, ptr %7, align 8
  store ptr @adpcm_dec_accumd, ptr %9, align 8
  %127 = load i32, ptr @adpcm_dec_xd, align 4
  %128 = sext i32 %127 to i64
  %129 = load ptr, ptr %6, align 8
  %130 = getelementptr inbounds i32, ptr %129, i32 1
  store ptr %130, ptr %6, align 8
  %131 = load i32, ptr %129, align 4
  %132 = sext i32 %131 to i64
  %133 = mul nsw i64 %128, %132
  store i64 %133, ptr %4, align 8
  %134 = load i32, ptr @adpcm_dec_xs, align 4
  %135 = sext i32 %134 to i64
  %136 = load ptr, ptr %6, align 8
  %137 = getelementptr inbounds i32, ptr %136, i32 1
  store ptr %137, ptr %6, align 8
  %138 = load i32, ptr %136, align 4
  %139 = sext i32 %138 to i64
  %140 = mul nsw i64 %135, %139
  store i64 %140, ptr %5, align 8
  store i32 0, ptr %3, align 4
  br label %141

141:                                              ; preds = %167, %1
  %142 = load i32, ptr %3, align 4
  %143 = icmp slt i32 %142, 10
  br i1 %143, label %144, label %170

144:                                              ; preds = %141
  %145 = load ptr, ptr %7, align 8
  %146 = getelementptr inbounds i32, ptr %145, i32 1
  store ptr %146, ptr %7, align 8
  %147 = load i32, ptr %145, align 4
  %148 = sext i32 %147 to i64
  %149 = load ptr, ptr %6, align 8
  %150 = getelementptr inbounds i32, ptr %149, i32 1
  store ptr %150, ptr %6, align 8
  %151 = load i32, ptr %149, align 4
  %152 = sext i32 %151 to i64
  %153 = mul nsw i64 %148, %152
  %154 = load i64, ptr %4, align 8
  %155 = add nsw i64 %154, %153
  store i64 %155, ptr %4, align 8
  %156 = load ptr, ptr %9, align 8
  %157 = getelementptr inbounds i32, ptr %156, i32 1
  store ptr %157, ptr %9, align 8
  %158 = load i32, ptr %156, align 4
  %159 = sext i32 %158 to i64
  %160 = load ptr, ptr %6, align 8
  %161 = getelementptr inbounds i32, ptr %160, i32 1
  store ptr %161, ptr %6, align 8
  %162 = load i32, ptr %160, align 4
  %163 = sext i32 %162 to i64
  %164 = mul nsw i64 %159, %163
  %165 = load i64, ptr %5, align 8
  %166 = add nsw i64 %165, %164
  store i64 %166, ptr %5, align 8
  br label %167

167:                                              ; preds = %144
  %168 = load i32, ptr %3, align 4
  %169 = add nsw i32 %168, 1
  store i32 %169, ptr %3, align 4
  br label %141, !llvm.loop !10

170:                                              ; preds = %141
  %171 = load ptr, ptr %7, align 8
  %172 = load i32, ptr %171, align 4
  %173 = sext i32 %172 to i64
  %174 = load ptr, ptr %6, align 8
  %175 = getelementptr inbounds i32, ptr %174, i32 1
  store ptr %175, ptr %6, align 8
  %176 = load i32, ptr %174, align 4
  %177 = sext i32 %176 to i64
  %178 = mul nsw i64 %173, %177
  %179 = load i64, ptr %4, align 8
  %180 = add nsw i64 %179, %178
  store i64 %180, ptr %4, align 8
  %181 = load ptr, ptr %9, align 8
  %182 = load i32, ptr %181, align 4
  %183 = sext i32 %182 to i64
  %184 = load ptr, ptr %6, align 8
  %185 = getelementptr inbounds i32, ptr %184, i32 1
  store ptr %185, ptr %6, align 8
  %186 = load i32, ptr %184, align 4
  %187 = sext i32 %186 to i64
  %188 = mul nsw i64 %183, %187
  %189 = load i64, ptr %5, align 8
  %190 = add nsw i64 %189, %188
  store i64 %190, ptr %5, align 8
  %191 = load i64, ptr %4, align 8
  %192 = ashr i64 %191, 14
  %193 = trunc i64 %192 to i32
  store i32 %193, ptr @adpcm_dec_xout1, align 4
  %194 = load i64, ptr %5, align 8
  %195 = ashr i64 %194, 14
  %196 = trunc i64 %195 to i32
  store i32 %196, ptr @adpcm_dec_xout2, align 4
  %197 = load ptr, ptr %7, align 8
  %198 = getelementptr inbounds i32, ptr %197, i64 -1
  store ptr %198, ptr %8, align 8
  %199 = load ptr, ptr %9, align 8
  %200 = getelementptr inbounds i32, ptr %199, i64 -1
  store ptr %200, ptr %10, align 8
  store i32 0, ptr %3, align 4
  br label %201

201:                                              ; preds = %215, %170
  %202 = load i32, ptr %3, align 4
  %203 = icmp slt i32 %202, 10
  br i1 %203, label %204, label %218

204:                                              ; preds = %201
  %205 = load ptr, ptr %8, align 8
  %206 = getelementptr inbounds i32, ptr %205, i32 -1
  store ptr %206, ptr %8, align 8
  %207 = load i32, ptr %205, align 4
  %208 = load ptr, ptr %7, align 8
  %209 = getelementptr inbounds i32, ptr %208, i32 -1
  store ptr %209, ptr %7, align 8
  store i32 %207, ptr %208, align 4
  %210 = load ptr, ptr %10, align 8
  %211 = getelementptr inbounds i32, ptr %210, i32 -1
  store ptr %211, ptr %10, align 8
  %212 = load i32, ptr %210, align 4
  %213 = load ptr, ptr %9, align 8
  %214 = getelementptr inbounds i32, ptr %213, i32 -1
  store ptr %214, ptr %9, align 8
  store i32 %212, ptr %213, align 4
  br label %215

215:                                              ; preds = %204
  %216 = load i32, ptr %3, align 4
  %217 = add nsw i32 %216, 1
  store i32 %217, ptr %3, align 4
  br label %201, !llvm.loop !11

218:                                              ; preds = %201
  %219 = load i32, ptr @adpcm_dec_xd, align 4
  %220 = load ptr, ptr %7, align 8
  store i32 %219, ptr %220, align 4
  %221 = load i32, ptr @adpcm_dec_xs, align 4
  %222 = load ptr, ptr %9, align 8
  store i32 %221, ptr %222, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_filtez(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i64, align 8
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  %7 = load ptr, ptr %3, align 8
  %8 = getelementptr inbounds i32, ptr %7, i32 1
  store ptr %8, ptr %3, align 8
  %9 = load i32, ptr %7, align 4
  %10 = sext i32 %9 to i64
  %11 = load ptr, ptr %4, align 8
  %12 = getelementptr inbounds i32, ptr %11, i32 1
  store ptr %12, ptr %4, align 8
  %13 = load i32, ptr %11, align 4
  %14 = sext i32 %13 to i64
  %15 = mul nsw i64 %10, %14
  store i64 %15, ptr %6, align 8
  store i32 1, ptr %5, align 4
  br label %16

16:                                               ; preds = %31, %2
  %17 = load i32, ptr %5, align 4
  %18 = icmp slt i32 %17, 6
  br i1 %18, label %19, label %34

19:                                               ; preds = %16
  %20 = load ptr, ptr %3, align 8
  %21 = getelementptr inbounds i32, ptr %20, i32 1
  store ptr %21, ptr %3, align 8
  %22 = load i32, ptr %20, align 4
  %23 = sext i32 %22 to i64
  %24 = load ptr, ptr %4, align 8
  %25 = getelementptr inbounds i32, ptr %24, i32 1
  store ptr %25, ptr %4, align 8
  %26 = load i32, ptr %24, align 4
  %27 = sext i32 %26 to i64
  %28 = mul nsw i64 %23, %27
  %29 = load i64, ptr %6, align 8
  %30 = add nsw i64 %29, %28
  store i64 %30, ptr %6, align 8
  br label %31

31:                                               ; preds = %19
  %32 = load i32, ptr %5, align 4
  %33 = add nsw i32 %32, 1
  store i32 %33, ptr %5, align 4
  br label %16, !llvm.loop !12

34:                                               ; preds = %16
  %35 = load i64, ptr %6, align 8
  %36 = ashr i64 %35, 14
  %37 = trunc i64 %36 to i32
  ret i32 %37
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_filtep(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i64, align 8
  %10 = alloca i64, align 8
  store i32 %0, ptr %5, align 4
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %11 = load i32, ptr %5, align 4
  %12 = mul nsw i32 2, %11
  %13 = sext i32 %12 to i64
  store i64 %13, ptr %9, align 8
  %14 = load i32, ptr %6, align 4
  %15 = sext i32 %14 to i64
  %16 = load i64, ptr %9, align 8
  %17 = mul nsw i64 %15, %16
  store i64 %17, ptr %9, align 8
  %18 = load i32, ptr %7, align 4
  %19 = mul nsw i32 2, %18
  %20 = sext i32 %19 to i64
  store i64 %20, ptr %10, align 8
  %21 = load i32, ptr %8, align 4
  %22 = sext i32 %21 to i64
  %23 = load i64, ptr %10, align 8
  %24 = mul nsw i64 %22, %23
  %25 = load i64, ptr %9, align 8
  %26 = add nsw i64 %25, %24
  store i64 %26, ptr %9, align 8
  %27 = load i64, ptr %9, align 8
  %28 = ashr i64 %27, 15
  %29 = trunc i64 %28 to i32
  ret i32 %29
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_logscl(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i64, align 8
  store i32 %0, ptr %3, align 4
  store i32 %1, ptr %4, align 4
  %6 = load i32, ptr %4, align 4
  %7 = sext i32 %6 to i64
  %8 = mul nsw i64 %7, 127
  %9 = ashr i64 %8, 7
  store i64 %9, ptr %5, align 8
  %10 = load i64, ptr %5, align 8
  %11 = trunc i64 %10 to i32
  %12 = load i32, ptr %3, align 4
  %13 = ashr i32 %12, 2
  %14 = sext i32 %13 to i64
  %15 = getelementptr inbounds [16 x i32], ptr @adpcm_dec_wl_code_table, i64 0, i64 %14
  %16 = load i32, ptr %15, align 4
  %17 = add nsw i32 %11, %16
  store i32 %17, ptr %4, align 4
  %18 = load i32, ptr %4, align 4
  %19 = icmp slt i32 %18, 0
  br i1 %19, label %20, label %21

20:                                               ; preds = %2
  store i32 0, ptr %4, align 4
  br label %21

21:                                               ; preds = %20, %2
  %22 = load i32, ptr %4, align 4
  %23 = icmp sgt i32 %22, 18432
  br i1 %23, label %24, label %25

24:                                               ; preds = %21
  store i32 18432, ptr %4, align 4
  br label %25

25:                                               ; preds = %24, %21
  %26 = load i32, ptr %4, align 4
  ret i32 %26
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_scalel(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  store i32 %1, ptr %4, align 4
  %8 = load i32, ptr %3, align 4
  %9 = ashr i32 %8, 6
  %10 = and i32 %9, 31
  store i32 %10, ptr %5, align 4
  %11 = load i32, ptr %3, align 4
  %12 = ashr i32 %11, 11
  store i32 %12, ptr %6, align 4
  %13 = load i32, ptr %5, align 4
  %14 = sext i32 %13 to i64
  %15 = getelementptr inbounds [32 x i32], ptr @adpcm_dec_ilb_table, i64 0, i64 %14
  %16 = load i32, ptr %15, align 4
  %17 = load i32, ptr %4, align 4
  %18 = add nsw i32 %17, 1
  %19 = load i32, ptr %6, align 4
  %20 = sub nsw i32 %18, %19
  %21 = ashr i32 %16, %20
  store i32 %21, ptr %7, align 4
  %22 = load i32, ptr %7, align 4
  %23 = shl i32 %22, 3
  ret i32 %23
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @adpcm_dec_upzero(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %10 = load i32, ptr %4, align 4
  %11 = icmp eq i32 %10, 0
  br i1 %11, label %12, label %34

12:                                               ; preds = %3
  store i32 0, ptr %7, align 4
  br label %13

13:                                               ; preds = %30, %12
  %14 = load i32, ptr %7, align 4
  %15 = icmp slt i32 %14, 6
  br i1 %15, label %16, label %33

16:                                               ; preds = %13
  %17 = load ptr, ptr %6, align 8
  %18 = load i32, ptr %7, align 4
  %19 = sext i32 %18 to i64
  %20 = getelementptr inbounds i32, ptr %17, i64 %19
  %21 = load i32, ptr %20, align 4
  %22 = sext i32 %21 to i64
  %23 = mul nsw i64 255, %22
  %24 = ashr i64 %23, 8
  %25 = trunc i64 %24 to i32
  %26 = load ptr, ptr %6, align 8
  %27 = load i32, ptr %7, align 4
  %28 = sext i32 %27 to i64
  %29 = getelementptr inbounds i32, ptr %26, i64 %28
  store i32 %25, ptr %29, align 4
  br label %30

30:                                               ; preds = %16
  %31 = load i32, ptr %7, align 4
  %32 = add nsw i32 %31, 1
  store i32 %32, ptr %7, align 4
  br label %13, !llvm.loop !13

33:                                               ; preds = %13
  br label %72

34:                                               ; preds = %3
  store i32 0, ptr %7, align 4
  br label %35

35:                                               ; preds = %68, %34
  %36 = load i32, ptr %7, align 4
  %37 = icmp slt i32 %36, 6
  br i1 %37, label %38, label %71

38:                                               ; preds = %35
  %39 = load i32, ptr %4, align 4
  %40 = sext i32 %39 to i64
  %41 = load ptr, ptr %5, align 8
  %42 = load i32, ptr %7, align 4
  %43 = sext i32 %42 to i64
  %44 = getelementptr inbounds i32, ptr %41, i64 %43
  %45 = load i32, ptr %44, align 4
  %46 = sext i32 %45 to i64
  %47 = mul nsw i64 %40, %46
  %48 = icmp sge i64 %47, 0
  br i1 %48, label %49, label %50

49:                                               ; preds = %38
  store i32 128, ptr %8, align 4
  br label %51

50:                                               ; preds = %38
  store i32 -128, ptr %8, align 4
  br label %51

51:                                               ; preds = %50, %49
  %52 = load ptr, ptr %6, align 8
  %53 = load i32, ptr %7, align 4
  %54 = sext i32 %53 to i64
  %55 = getelementptr inbounds i32, ptr %52, i64 %54
  %56 = load i32, ptr %55, align 4
  %57 = sext i32 %56 to i64
  %58 = mul nsw i64 255, %57
  %59 = ashr i64 %58, 8
  %60 = trunc i64 %59 to i32
  store i32 %60, ptr %9, align 4
  %61 = load i32, ptr %8, align 4
  %62 = load i32, ptr %9, align 4
  %63 = add nsw i32 %61, %62
  %64 = load ptr, ptr %6, align 8
  %65 = load i32, ptr %7, align 4
  %66 = sext i32 %65 to i64
  %67 = getelementptr inbounds i32, ptr %64, i64 %66
  store i32 %63, ptr %67, align 4
  br label %68

68:                                               ; preds = %51
  %69 = load i32, ptr %7, align 4
  %70 = add nsw i32 %69, 1
  store i32 %70, ptr %7, align 4
  br label %35, !llvm.loop !14

71:                                               ; preds = %35
  br label %72

72:                                               ; preds = %71, %33
  %73 = load ptr, ptr %5, align 8
  %74 = getelementptr inbounds i32, ptr %73, i64 4
  %75 = load i32, ptr %74, align 4
  %76 = load ptr, ptr %5, align 8
  %77 = getelementptr inbounds i32, ptr %76, i64 5
  store i32 %75, ptr %77, align 4
  %78 = load ptr, ptr %5, align 8
  %79 = getelementptr inbounds i32, ptr %78, i64 3
  %80 = load i32, ptr %79, align 4
  %81 = load ptr, ptr %5, align 8
  %82 = getelementptr inbounds i32, ptr %81, i64 4
  store i32 %80, ptr %82, align 4
  %83 = load ptr, ptr %5, align 8
  %84 = getelementptr inbounds i32, ptr %83, i64 2
  %85 = load i32, ptr %84, align 4
  %86 = load ptr, ptr %5, align 8
  %87 = getelementptr inbounds i32, ptr %86, i64 3
  store i32 %85, ptr %87, align 4
  %88 = load ptr, ptr %5, align 8
  %89 = getelementptr inbounds i32, ptr %88, i64 0
  %90 = load i32, ptr %89, align 4
  %91 = load ptr, ptr %5, align 8
  %92 = getelementptr inbounds i32, ptr %91, i64 1
  store i32 %90, ptr %92, align 4
  %93 = load i32, ptr %4, align 4
  %94 = load ptr, ptr %5, align 8
  %95 = getelementptr inbounds i32, ptr %94, i64 0
  store i32 %93, ptr %95, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_uppol2(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3, i32 noundef %4) #0 {
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i64, align 8
  %12 = alloca i64, align 8
  %13 = alloca i32, align 4
  store i32 %0, ptr %6, align 4
  store i32 %1, ptr %7, align 4
  store i32 %2, ptr %8, align 4
  store i32 %3, ptr %9, align 4
  store i32 %4, ptr %10, align 4
  %14 = load i32, ptr %6, align 4
  %15 = sext i32 %14 to i64
  %16 = mul nsw i64 4, %15
  store i64 %16, ptr %11, align 8
  %17 = load i32, ptr %8, align 4
  %18 = sext i32 %17 to i64
  %19 = load i32, ptr %9, align 4
  %20 = sext i32 %19 to i64
  %21 = mul nsw i64 %18, %20
  %22 = icmp sge i64 %21, 0
  br i1 %22, label %23, label %26

23:                                               ; preds = %5
  %24 = load i64, ptr %11, align 8
  %25 = sub nsw i64 0, %24
  store i64 %25, ptr %11, align 8
  br label %26

26:                                               ; preds = %23, %5
  %27 = load i64, ptr %11, align 8
  %28 = ashr i64 %27, 7
  store i64 %28, ptr %11, align 8
  %29 = load i32, ptr %8, align 4
  %30 = sext i32 %29 to i64
  %31 = load i32, ptr %10, align 4
  %32 = sext i32 %31 to i64
  %33 = mul nsw i64 %30, %32
  %34 = icmp sge i64 %33, 0
  br i1 %34, label %35, label %38

35:                                               ; preds = %26
  %36 = load i64, ptr %11, align 8
  %37 = add nsw i64 %36, 128
  store i64 %37, ptr %12, align 8
  br label %41

38:                                               ; preds = %26
  %39 = load i64, ptr %11, align 8
  %40 = sub nsw i64 %39, 128
  store i64 %40, ptr %12, align 8
  br label %41

41:                                               ; preds = %38, %35
  %42 = load i64, ptr %12, align 8
  %43 = load i32, ptr %7, align 4
  %44 = sext i32 %43 to i64
  %45 = mul nsw i64 127, %44
  %46 = ashr i64 %45, 7
  %47 = add nsw i64 %42, %46
  %48 = trunc i64 %47 to i32
  store i32 %48, ptr %13, align 4
  %49 = load i32, ptr %13, align 4
  %50 = icmp sgt i32 %49, 12288
  br i1 %50, label %51, label %52

51:                                               ; preds = %41
  store i32 12288, ptr %13, align 4
  br label %52

52:                                               ; preds = %51, %41
  %53 = load i32, ptr %13, align 4
  %54 = icmp slt i32 %53, -12288
  br i1 %54, label %55, label %56

55:                                               ; preds = %52
  store i32 -12288, ptr %13, align 4
  br label %56

56:                                               ; preds = %55, %52
  %57 = load i32, ptr %13, align 4
  ret i32 %57
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_uppol1(i32 noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i64, align 8
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %12 = load i32, ptr %5, align 4
  %13 = sext i32 %12 to i64
  %14 = mul nsw i64 %13, 255
  %15 = ashr i64 %14, 8
  store i64 %15, ptr %9, align 8
  %16 = load i32, ptr %7, align 4
  %17 = sext i32 %16 to i64
  %18 = load i32, ptr %8, align 4
  %19 = sext i32 %18 to i64
  %20 = mul nsw i64 %17, %19
  %21 = icmp sge i64 %20, 0
  br i1 %21, label %22, label %26

22:                                               ; preds = %4
  %23 = load i64, ptr %9, align 8
  %24 = trunc i64 %23 to i32
  %25 = add nsw i32 %24, 192
  store i32 %25, ptr %11, align 4
  br label %30

26:                                               ; preds = %4
  %27 = load i64, ptr %9, align 8
  %28 = trunc i64 %27 to i32
  %29 = sub nsw i32 %28, 192
  store i32 %29, ptr %11, align 4
  br label %30

30:                                               ; preds = %26, %22
  %31 = load i32, ptr %6, align 4
  %32 = sub nsw i32 15360, %31
  store i32 %32, ptr %10, align 4
  %33 = load i32, ptr %11, align 4
  %34 = load i32, ptr %10, align 4
  %35 = icmp sgt i32 %33, %34
  br i1 %35, label %36, label %38

36:                                               ; preds = %30
  %37 = load i32, ptr %10, align 4
  store i32 %37, ptr %11, align 4
  br label %38

38:                                               ; preds = %36, %30
  %39 = load i32, ptr %11, align 4
  %40 = load i32, ptr %10, align 4
  %41 = sub nsw i32 0, %40
  %42 = icmp slt i32 %39, %41
  br i1 %42, label %43, label %46

43:                                               ; preds = %38
  %44 = load i32, ptr %10, align 4
  %45 = sub nsw i32 0, %44
  store i32 %45, ptr %11, align 4
  br label %46

46:                                               ; preds = %43, %38
  %47 = load i32, ptr %11, align 4
  ret i32 %47
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_logsch(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store i32 %0, ptr %3, align 4
  store i32 %1, ptr %4, align 4
  %6 = load i32, ptr %4, align 4
  %7 = sext i32 %6 to i64
  %8 = mul nsw i64 %7, 127
  %9 = ashr i64 %8, 7
  %10 = trunc i64 %9 to i32
  store i32 %10, ptr %5, align 4
  %11 = load i32, ptr %5, align 4
  %12 = load i32, ptr %3, align 4
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [4 x i32], ptr @adpcm_dec_wh_code_table, i64 0, i64 %13
  %15 = load i32, ptr %14, align 4
  %16 = add nsw i32 %11, %15
  store i32 %16, ptr %4, align 4
  %17 = load i32, ptr %4, align 4
  %18 = icmp slt i32 %17, 0
  br i1 %18, label %19, label %20

19:                                               ; preds = %2
  store i32 0, ptr %4, align 4
  br label %20

20:                                               ; preds = %19, %2
  %21 = load i32, ptr %4, align 4
  %22 = icmp sgt i32 %21, 22528
  br i1 %22, label %23, label %24

23:                                               ; preds = %20
  store i32 22528, ptr %4, align 4
  br label %24

24:                                               ; preds = %23, %20
  %25 = load i32, ptr %4, align 4
  ret i32 %25
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @adpcm_dec_reset() #0 {
  %1 = alloca i32, align 4
  store i32 32, ptr @adpcm_dec_dec_detl, align 4
  store i32 32, ptr @adpcm_dec_detl, align 4
  store i32 8, ptr @adpcm_dec_dec_deth, align 4
  store i32 8, ptr @adpcm_dec_deth, align 4
  store i32 0, ptr @adpcm_dec_rlt2, align 4
  store i32 0, ptr @adpcm_dec_rlt1, align 4
  store i32 0, ptr @adpcm_dec_plt2, align 4
  store i32 0, ptr @adpcm_dec_plt1, align 4
  store i32 0, ptr @adpcm_dec_al2, align 4
  store i32 0, ptr @adpcm_dec_al1, align 4
  store i32 0, ptr @adpcm_dec_nbl, align 4
  store i32 0, ptr @adpcm_dec_rh2, align 4
  store i32 0, ptr @adpcm_dec_rh1, align 4
  store i32 0, ptr @adpcm_dec_ph2, align 4
  store i32 0, ptr @adpcm_dec_ph1, align 4
  store i32 0, ptr @adpcm_dec_ah2, align 4
  store i32 0, ptr @adpcm_dec_ah1, align 4
  store i32 0, ptr @adpcm_dec_nbh, align 4
  store i32 0, ptr @adpcm_dec_dec_rlt2, align 4
  store i32 0, ptr @adpcm_dec_dec_rlt1, align 4
  store i32 0, ptr @adpcm_dec_dec_plt2, align 4
  store i32 0, ptr @adpcm_dec_dec_plt1, align 4
  store i32 0, ptr @adpcm_dec_dec_al2, align 4
  store i32 0, ptr @adpcm_dec_dec_al1, align 4
  store i32 0, ptr @adpcm_dec_dec_nbl, align 4
  store i32 0, ptr @adpcm_dec_dec_rh2, align 4
  store i32 0, ptr @adpcm_dec_dec_rh1, align 4
  store i32 0, ptr @adpcm_dec_dec_ph2, align 4
  store i32 0, ptr @adpcm_dec_dec_ph1, align 4
  store i32 0, ptr @adpcm_dec_dec_ah2, align 4
  store i32 0, ptr @adpcm_dec_dec_ah1, align 4
  store i32 0, ptr @adpcm_dec_dec_nbh, align 4
  store i32 0, ptr %1, align 4
  br label %2

2:                                                ; preds = %15, %0
  %3 = load i32, ptr %1, align 4
  %4 = icmp slt i32 %3, 6
  br i1 %4, label %5, label %18

5:                                                ; preds = %2
  %6 = load i32, ptr %1, align 4
  %7 = sext i32 %6 to i64
  %8 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_delay_dhx, i64 0, i64 %7
  store i32 0, ptr %8, align 4
  %9 = load i32, ptr %1, align 4
  %10 = sext i32 %9 to i64
  %11 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_dec_del_dltx, i64 0, i64 %10
  store i32 0, ptr %11, align 4
  %12 = load i32, ptr %1, align 4
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_dec_del_dhx, i64 0, i64 %13
  store i32 0, ptr %14, align 4
  br label %15

15:                                               ; preds = %5
  %16 = load i32, ptr %1, align 4
  %17 = add nsw i32 %16, 1
  store i32 %17, ptr %1, align 4
  br label %2, !llvm.loop !15

18:                                               ; preds = %2
  store i32 0, ptr %1, align 4
  br label %19

19:                                               ; preds = %32, %18
  %20 = load i32, ptr %1, align 4
  %21 = icmp slt i32 %20, 6
  br i1 %21, label %22, label %35

22:                                               ; preds = %19
  %23 = load i32, ptr %1, align 4
  %24 = sext i32 %23 to i64
  %25 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_delay_bph, i64 0, i64 %24
  store i32 0, ptr %25, align 4
  %26 = load i32, ptr %1, align 4
  %27 = sext i32 %26 to i64
  %28 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_dec_del_bpl, i64 0, i64 %27
  store i32 0, ptr %28, align 4
  %29 = load i32, ptr %1, align 4
  %30 = sext i32 %29 to i64
  %31 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_dec_del_bph, i64 0, i64 %30
  store i32 0, ptr %31, align 4
  br label %32

32:                                               ; preds = %22
  %33 = load i32, ptr %1, align 4
  %34 = add nsw i32 %33, 1
  store i32 %34, ptr %1, align 4
  br label %19, !llvm.loop !16

35:                                               ; preds = %19
  store i32 0, ptr %1, align 4
  br label %36

36:                                               ; preds = %46, %35
  %37 = load i32, ptr %1, align 4
  %38 = icmp slt i32 %37, 11
  br i1 %38, label %39, label %49

39:                                               ; preds = %36
  %40 = load i32, ptr %1, align 4
  %41 = sext i32 %40 to i64
  %42 = getelementptr inbounds [11 x i32], ptr @adpcm_dec_accumc, i64 0, i64 %41
  store i32 0, ptr %42, align 4
  %43 = load i32, ptr %1, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds [11 x i32], ptr @adpcm_dec_accumd, i64 0, i64 %44
  store i32 0, ptr %45, align 4
  br label %46

46:                                               ; preds = %39
  %47 = load i32, ptr %1, align 4
  %48 = add nsw i32 %47, 1
  store i32 %48, ptr %1, align 4
  br label %36, !llvm.loop !17

49:                                               ; preds = %36
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @adpcm_dec_init() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store volatile i32 0, ptr %4, align 4
  store i32 10, ptr %2, align 4
  store i32 2000, ptr %3, align 4
  call void @adpcm_dec_reset()
  store i32 0, ptr %1, align 4
  br label %5

5:                                                ; preds = %25, %0
  %6 = load i32, ptr %1, align 4
  %7 = icmp slt i32 %6, 3
  br i1 %7, label %8, label %28

8:                                                ; preds = %5
  %9 = load i32, ptr %2, align 4
  %10 = load i32, ptr %3, align 4
  %11 = mul nsw i32 %10, 3141
  %12 = load i32, ptr %1, align 4
  %13 = mul nsw i32 %11, %12
  %14 = call i32 @adpcm_dec_cos(i32 noundef %13)
  %15 = mul nsw i32 %9, %14
  %16 = load i32, ptr %1, align 4
  %17 = sext i32 %16 to i64
  %18 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_test_data, i64 0, i64 %17
  store i32 %15, ptr %18, align 4
  %19 = load volatile i32, ptr %4, align 4
  %20 = load i32, ptr %1, align 4
  %21 = sext i32 %20 to i64
  %22 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_test_data, i64 0, i64 %21
  %23 = load i32, ptr %22, align 4
  %24 = add nsw i32 %23, %19
  store i32 %24, ptr %22, align 4
  br label %25

25:                                               ; preds = %8
  %26 = load i32, ptr %1, align 4
  %27 = add nsw i32 %26, 1
  store i32 %27, ptr %1, align 4
  br label %5, !llvm.loop !18

28:                                               ; preds = %5
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @adpcm_dec_return() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %2, align 4
  store i32 0, ptr %1, align 4
  br label %3

3:                                                ; preds = %19, %0
  %4 = load i32, ptr %1, align 4
  %5 = icmp slt i32 %4, 4
  br i1 %5, label %6, label %22

6:                                                ; preds = %3
  %7 = load i32, ptr %1, align 4
  %8 = sext i32 %7 to i64
  %9 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_result, i64 0, i64 %8
  %10 = load i32, ptr %9, align 4
  %11 = load i32, ptr %1, align 4
  %12 = add nsw i32 %11, 1
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_result, i64 0, i64 %13
  %15 = load i32, ptr %14, align 4
  %16 = add nsw i32 %10, %15
  %17 = load i32, ptr %2, align 4
  %18 = add nsw i32 %17, %16
  store i32 %18, ptr %2, align 4
  br label %19

19:                                               ; preds = %6
  %20 = load i32, ptr %1, align 4
  %21 = add nsw i32 %20, 2
  store i32 %21, ptr %1, align 4
  br label %3, !llvm.loop !19

22:                                               ; preds = %3
  %23 = load i32, ptr %2, align 4
  %24 = icmp ne i32 %23, -2
  %25 = zext i1 %24 to i32
  ret i32 %25
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @adpcm_dec_main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  br label %2

2:                                                ; preds = %20, %0
  %3 = load i32, ptr %1, align 4
  %4 = icmp slt i32 %3, 4
  br i1 %4, label %5, label %23

5:                                                ; preds = %2
  %6 = load i32, ptr %1, align 4
  %7 = sdiv i32 %6, 2
  %8 = sext i32 %7 to i64
  %9 = getelementptr inbounds [3 x i32], ptr @adpcm_dec_compressed, i64 0, i64 %8
  %10 = load i32, ptr %9, align 4
  call void @adpcm_dec_decode(i32 noundef %10)
  %11 = load i32, ptr @adpcm_dec_xout1, align 4
  %12 = load i32, ptr %1, align 4
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_result, i64 0, i64 %13
  store i32 %11, ptr %14, align 4
  %15 = load i32, ptr @adpcm_dec_xout2, align 4
  %16 = load i32, ptr %1, align 4
  %17 = add nsw i32 %16, 1
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds [6 x i32], ptr @adpcm_dec_result, i64 0, i64 %18
  store i32 %15, ptr %19, align 4
  br label %20

20:                                               ; preds = %5
  %21 = load i32, ptr %1, align 4
  %22 = add nsw i32 %21, 2
  store i32 %22, ptr %1, align 4
  br label %2, !llvm.loop !20

23:                                               ; preds = %2
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @adpcm_dec_init()
  call void @adpcm_dec_main()
  %2 = call i32 @adpcm_dec_return()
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
!17 = distinct !{!17, !7}
!18 = distinct !{!18, !7}
!19 = distinct !{!19, !7}
!20 = distinct !{!20, !7}
