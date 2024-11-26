; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.cjpeg_wrbmp_jpeg_decompress_struct = type { ptr, ptr, ptr, ptr, i32, i32, ptr, i32, i32, i32, i32, i32, i32, i32, float, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, ptr, i32, i32, i32, i32, i32, ptr, [4 x ptr], [4 x ptr], [4 x ptr], i32, ptr, i32, i32, [16 x i8], [16 x i8], [16 x i8], i32, i32, i8, i8, i8, i16, i16, i32, i8, i32, ptr, i32, i32, i32, i32, ptr, i32, [4 x ptr], i32, i32, i32, [10 x i32], i32, i32, i32, i32, i32, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr }
%struct.cjpeg_wrbmp_djpeg_dest_struct = type { ptr, ptr, ptr, ptr, ptr, i32 }
%struct.cjpeg_wrbmp_bmp_dest_struct = type { %struct.cjpeg_wrbmp_djpeg_dest_struct, i32, ptr, i32, i32, i32, i32 }
%struct.cjpeg_wrbmp_cdjpeg_progress_mgr = type { %struct.cjpeg_wrbmp_jpeg_progress_mgr, i32, i32, i32 }
%struct.cjpeg_wrbmp_jpeg_progress_mgr = type { ptr, i64, i64, i32, i32 }

@cjpeg_wrbmp_jpeg_dec_1 = dso_local global %struct.cjpeg_wrbmp_jpeg_decompress_struct zeroinitializer, align 8
@cjpeg_wrbmp_jpeg_dec_2 = dso_local global %struct.cjpeg_wrbmp_jpeg_decompress_struct zeroinitializer, align 8
@cjpeg_wrbmp_output_array = dso_local global [6144 x i8] zeroinitializer, align 16
@cjpeg_wrbmp_jpeg_stream = dso_local global ptr null, align 8
@cjpeg_wrbmp_checksum = dso_local global i32 0, align 4
@cjpeg_wrbmp_djpeg_dest = dso_local global %struct.cjpeg_wrbmp_djpeg_dest_struct zeroinitializer, align 8
@cjpeg_wrbmp_bmp_dest = dso_local global %struct.cjpeg_wrbmp_bmp_dest_struct zeroinitializer, align 8
@__const.cjpeg_wrbmp_initInput.tmp = private unnamed_addr constant [3 x [256 x i8]] [[256 x i8] c",i\99G\97\A0\BCZ\D1\83\DDr]|\D0\CF\DA6\91q\99\EF\E2S\F3\97bCr\99S\BAtH\BC\BEm\A2\DA\85\D0\D1s\FB\87Y\8F\E2\E6\F6\98\F3\98s\B4N\F6\A4\FAuL\96\98\BC\FB\C3\7Fo\E1\D0^]\8F\83\C9\D3c]\BE\9Dy\F0u\B9\A7\89\98\BC\FA;\F8\F5s\F0\C0\D1\8F\88b\E0\A7\87\84\BDH\F9\CD,j`\93\F7\F9\E4\E0\F9\BEp\87\A8_\CD\AB:pO\CEK\F2\BC\BD\E1\B9Q\DD\99\F4\C6\AB\A3\9F\D1\F0\8A\94\CF\A6\C0\BC\97b\BE\D1\9A\E1H`\F9\BF\DF\CF\A3\CF\85\FB\B7\87\89\9F\F7\A7S{\C7\CB\90\8E\EDM\80u\A9\CA\88\80\BC\A87\DE\A9t<K\AFf\D9\A8\B9\BD\E1}\C0po\A8\EF\E1\A8a\81\BE\AF\A9\E1\AA\E2\E1\E2\E0\86j\FA\DE\94\F1\A8\A6\A0_\BEf\B4\C1o\97\A5\AB\C84\86\A9\DF\A6\E1\A9o\B9m8\F4\9D\FA\E2\E7w\BC", [256 x i8] c"*\8F.[T\C9\8C[R\8C\1FX,\AB9s\CE;\91ut5\E8uP<B@u\AEY\B2\93?S;g\8B\D3@Dbv5wZ\A1\E8\ABb\B0\ECv\9D\B4MrX\1Cw(aE\BD\FC\E1w`\DBTRi\9E1\C8=uN?\93\8CElZ\A1i\BErTLF+\9C\DE`H\8FZi8\90N\81#Bed1i\82\A0\EF\81\8DS+Dj\84S\\\82\AF?\83O\C0i9\A0v\A2\8DN\C0\80\CE\C9\CB\A2\9F\A3\DD\B7\9D\B1\BD\C0\81\826h-e\FC4[\B11\DDto\8F\\\8E\9F\83\AD=\9F\ADQ\81\D6\D5\91\8F\E8C\91\82c\EDn\A0\83C2\81\83\7FL\\\CB`\CE\B0\B4Uc\A2v@N\BE\BF-e\81:H\D31ssU=dtk\8Fu\DB\9A\E1\AE\A0\A3w\BEj\BA1-\B1\93U\8A*\AE;DxG\818\95aDX\94<\EF\B3\95h", [256 x i8] c",L%8L\98z\99M\BF)L'a.m\AC+t[f1\C9DX-5_\A0\AFf\A4t2L-V\BD\D82=]\C4[d:t\DF\A6f~\DD\9EV\EB7qx4s*V7\A5\F7\C2\A0l\AAlbM\A8*\B3F`>G\D8dG\9By\92V\86ir1d2w\DA_Q\DCNf2}D\AA$>w\81,\97H\8F\F1\83\89OI7z\CCIJ\83\DD5YH\B2<@\91\9D\9C\B1e\B4p\C2\CE\B2\A8\DD\99\C9w\DE\A5\BC\D4u\B4-\86*\82\E5/k\AC(\DD\92\84\8An\90\BCp\84@\A2\91\8C\C8\B5\D7\8B\C5\B7j~tY\CC\98{\A14.\83\A7\AD>F\97\97\C5\B1\B8`ae\826?\8D\B9-~`.G\AC&rdjEv\8A\7Fc\7F\C6\CC\F2\F8\C5\F1J\BD\B2\FCA-\94\91a\A8-o+@\A4Pq/\88S*[\C5_\DE\A7\\b"], align 16
@cjpeg_wrbmp_colormap = dso_local global [3 x [256 x i8]] zeroinitializer, align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_wrbmp_init() #0 {
  call void @cjpeg_wrbmp_initInput()
  store ptr null, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_1, i32 0, i32 2), align 8
  store i32 30, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_1, i32 0, i32 28), align 4
  store i32 256, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_1, i32 0, i32 32), align 4
  store i32 2, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_1, i32 0, i32 29), align 8
  store ptr null, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_2, i32 0, i32 2), align 8
  store i32 30, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_2, i32 0, i32 28), align 4
  store i32 256, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_2, i32 0, i32 32), align 4
  store i32 3, ptr getelementptr inbounds (%struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr @cjpeg_wrbmp_jpeg_dec_2, i32 0, i32 29), align 8
  store ptr @cjpeg_wrbmp_output_array, ptr @cjpeg_wrbmp_jpeg_stream, align 8
  store i32 0, ptr @cjpeg_wrbmp_checksum, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @cjpeg_wrbmp_putc_modified(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  %3 = load i32, ptr %2, align 4
  %4 = trunc i32 %3 to i8
  %5 = load ptr, ptr @cjpeg_wrbmp_jpeg_stream, align 8
  store i8 %4, ptr %5, align 1
  %6 = load ptr, ptr @cjpeg_wrbmp_jpeg_stream, align 8
  %7 = getelementptr inbounds i8, ptr %6, i32 1
  store ptr %7, ptr @cjpeg_wrbmp_jpeg_stream, align 8
  %8 = load i32, ptr %2, align 4
  %9 = load i32, ptr @cjpeg_wrbmp_checksum, align 4
  %10 = add nsw i32 %9, %8
  store i32 %10, ptr @cjpeg_wrbmp_checksum, align 4
  %11 = load i32, ptr %2, align 4
  ret i32 %11
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_wrbmp_finish_output_bmp(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  %5 = load ptr, ptr %2, align 8
  %6 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr %5, i32 0, i32 2
  %7 = load ptr, ptr %6, align 8
  store ptr %7, ptr %4, align 8
  %8 = load ptr, ptr %2, align 8
  %9 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr %8, i32 0, i32 28
  %10 = load i32, ptr %9, align 4
  store i32 %10, ptr %3, align 4
  br label %11

11:                                               ; preds = %35, %1
  %12 = load i32, ptr %3, align 4
  %13 = icmp ugt i32 %12, 0
  br i1 %13, label %14, label %38

14:                                               ; preds = %11
  %15 = load ptr, ptr %4, align 8
  %16 = icmp ne ptr %15, null
  br i1 %16, label %17, label %34

17:                                               ; preds = %14
  %18 = load ptr, ptr %2, align 8
  %19 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr %18, i32 0, i32 28
  %20 = load i32, ptr %19, align 4
  %21 = load i32, ptr %3, align 4
  %22 = sub i32 %20, %21
  %23 = zext i32 %22 to i64
  %24 = load ptr, ptr %4, align 8
  %25 = getelementptr inbounds %struct.cjpeg_wrbmp_cdjpeg_progress_mgr, ptr %24, i32 0, i32 0
  %26 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_progress_mgr, ptr %25, i32 0, i32 1
  store i64 %23, ptr %26, align 8
  %27 = load ptr, ptr %2, align 8
  %28 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr %27, i32 0, i32 28
  %29 = load i32, ptr %28, align 4
  %30 = zext i32 %29 to i64
  %31 = load ptr, ptr %4, align 8
  %32 = getelementptr inbounds %struct.cjpeg_wrbmp_cdjpeg_progress_mgr, ptr %31, i32 0, i32 0
  %33 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_progress_mgr, ptr %32, i32 0, i32 2
  store i64 %30, ptr %33, align 8
  br label %34

34:                                               ; preds = %17, %14
  br label %35

35:                                               ; preds = %34
  %36 = load i32, ptr %3, align 4
  %37 = add i32 %36, -1
  store i32 %37, ptr %3, align 4
  br label %11, !llvm.loop !6

38:                                               ; preds = %11
  %39 = load ptr, ptr %4, align 8
  %40 = icmp ne ptr %39, null
  br i1 %40, label %41, label %46

41:                                               ; preds = %38
  %42 = load ptr, ptr %4, align 8
  %43 = getelementptr inbounds %struct.cjpeg_wrbmp_cdjpeg_progress_mgr, ptr %42, i32 0, i32 1
  %44 = load i32, ptr %43, align 8
  %45 = add nsw i32 %44, 1
  store i32 %45, ptr %43, align 8
  br label %46

46:                                               ; preds = %41, %38
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_wrbmp_write_colormap(ptr noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %11 = load ptr, ptr %5, align 8
  %12 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr %11, i32 0, i32 32
  %13 = load i32, ptr %12, align 4
  store i32 %13, ptr %9, align 4
  %14 = load i32, ptr %8, align 4
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %88

16:                                               ; preds = %4
  %17 = load ptr, ptr %5, align 8
  %18 = getelementptr inbounds %struct.cjpeg_wrbmp_jpeg_decompress_struct, ptr %17, i32 0, i32 29
  %19 = load i32, ptr %18, align 8
  %20 = icmp eq i32 %19, 3
  br i1 %20, label %21, label %54

21:                                               ; preds = %16
  store i32 0, ptr %10, align 4
  br label %22

22:                                               ; preds = %50, %21
  %23 = load i32, ptr %10, align 4
  %24 = load i32, ptr %9, align 4
  %25 = icmp slt i32 %23, %24
  br i1 %25, label %26, label %53

26:                                               ; preds = %22
  %27 = load i32, ptr %10, align 4
  %28 = sext i32 %27 to i64
  %29 = getelementptr inbounds [256 x i8], ptr getelementptr inbounds ([3 x [256 x i8]], ptr @cjpeg_wrbmp_colormap, i64 0, i64 2), i64 0, i64 %28
  %30 = load i8, ptr %29, align 1
  %31 = zext i8 %30 to i32
  %32 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %31)
  %33 = load i32, ptr %10, align 4
  %34 = sext i32 %33 to i64
  %35 = getelementptr inbounds [256 x i8], ptr getelementptr inbounds ([3 x [256 x i8]], ptr @cjpeg_wrbmp_colormap, i64 0, i64 1), i64 0, i64 %34
  %36 = load i8, ptr %35, align 1
  %37 = zext i8 %36 to i32
  %38 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %37)
  %39 = load i32, ptr %10, align 4
  %40 = sext i32 %39 to i64
  %41 = getelementptr inbounds [256 x i8], ptr @cjpeg_wrbmp_colormap, i64 0, i64 %40
  %42 = load i8, ptr %41, align 1
  %43 = zext i8 %42 to i32
  %44 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %43)
  %45 = load i32, ptr %7, align 4
  %46 = icmp eq i32 %45, 4
  br i1 %46, label %47, label %49

47:                                               ; preds = %26
  %48 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  br label %49

49:                                               ; preds = %47, %26
  br label %50

50:                                               ; preds = %49
  %51 = load i32, ptr %10, align 4
  %52 = add nsw i32 %51, 1
  store i32 %52, ptr %10, align 4
  br label %22, !llvm.loop !8

53:                                               ; preds = %22
  br label %87

54:                                               ; preds = %16
  store i32 0, ptr %10, align 4
  br label %55

55:                                               ; preds = %83, %54
  %56 = load i32, ptr %10, align 4
  %57 = load i32, ptr %9, align 4
  %58 = icmp slt i32 %56, %57
  br i1 %58, label %59, label %86

59:                                               ; preds = %55
  %60 = load i32, ptr %10, align 4
  %61 = sext i32 %60 to i64
  %62 = getelementptr inbounds [256 x i8], ptr getelementptr inbounds ([3 x [256 x i8]], ptr @cjpeg_wrbmp_colormap, i64 0, i64 2), i64 0, i64 %61
  %63 = load i8, ptr %62, align 1
  %64 = zext i8 %63 to i32
  %65 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %64)
  %66 = load i32, ptr %10, align 4
  %67 = sext i32 %66 to i64
  %68 = getelementptr inbounds [256 x i8], ptr getelementptr inbounds ([3 x [256 x i8]], ptr @cjpeg_wrbmp_colormap, i64 0, i64 1), i64 0, i64 %67
  %69 = load i8, ptr %68, align 1
  %70 = zext i8 %69 to i32
  %71 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %70)
  %72 = load i32, ptr %10, align 4
  %73 = sext i32 %72 to i64
  %74 = getelementptr inbounds [256 x i8], ptr @cjpeg_wrbmp_colormap, i64 0, i64 %73
  %75 = load i8, ptr %74, align 1
  %76 = zext i8 %75 to i32
  %77 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %76)
  %78 = load i32, ptr %7, align 4
  %79 = icmp eq i32 %78, 4
  br i1 %79, label %80, label %82

80:                                               ; preds = %59
  %81 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  br label %82

82:                                               ; preds = %80, %59
  br label %83

83:                                               ; preds = %82
  %84 = load i32, ptr %10, align 4
  %85 = add nsw i32 %84, 1
  store i32 %85, ptr %10, align 4
  br label %55, !llvm.loop !9

86:                                               ; preds = %55
  br label %87

87:                                               ; preds = %86, %53
  br label %108

88:                                               ; preds = %4
  store i32 0, ptr %10, align 4
  br label %89

89:                                               ; preds = %104, %88
  %90 = load i32, ptr %10, align 4
  %91 = icmp slt i32 %90, 256
  br i1 %91, label %92, label %107

92:                                               ; preds = %89
  %93 = load i32, ptr %10, align 4
  %94 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %93)
  %95 = load i32, ptr %10, align 4
  %96 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %95)
  %97 = load i32, ptr %10, align 4
  %98 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef %97)
  %99 = load i32, ptr %7, align 4
  %100 = icmp eq i32 %99, 4
  br i1 %100, label %101, label %103

101:                                              ; preds = %92
  %102 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  br label %103

103:                                              ; preds = %101, %92
  br label %104

104:                                              ; preds = %103
  %105 = load i32, ptr %10, align 4
  %106 = add nsw i32 %105, 1
  store i32 %106, ptr %10, align 4
  br label %89, !llvm.loop !10

107:                                              ; preds = %89
  br label %108

108:                                              ; preds = %107, %87
  br label %109

109:                                              ; preds = %122, %108
  %110 = load i32, ptr %10, align 4
  %111 = load i32, ptr %6, align 4
  %112 = icmp slt i32 %110, %111
  br i1 %112, label %113, label %125

113:                                              ; preds = %109
  %114 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  %115 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  %116 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  %117 = load i32, ptr %7, align 4
  %118 = icmp eq i32 %117, 4
  br i1 %118, label %119, label %121

119:                                              ; preds = %113
  %120 = call i32 @cjpeg_wrbmp_putc_modified(i32 noundef 0)
  br label %121

121:                                              ; preds = %119, %113
  br label %122

122:                                              ; preds = %121
  %123 = load i32, ptr %10, align 4
  %124 = add nsw i32 %123, 1
  store i32 %124, ptr %10, align 4
  br label %109, !llvm.loop !11

125:                                              ; preds = %109
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_wrbmp_main() #0 {
  call void @cjpeg_wrbmp_finish_output_bmp(ptr noundef @cjpeg_wrbmp_jpeg_dec_1)
  call void @cjpeg_wrbmp_write_colormap(ptr noundef @cjpeg_wrbmp_jpeg_dec_1, i32 noundef 768, i32 noundef 4, i32 noundef 1)
  call void @cjpeg_wrbmp_finish_output_bmp(ptr noundef @cjpeg_wrbmp_jpeg_dec_2)
  call void @cjpeg_wrbmp_write_colormap(ptr noundef @cjpeg_wrbmp_jpeg_dec_2, i32 noundef 768, i32 noundef 4, i32 noundef 1)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @cjpeg_wrbmp_return() #0 {
  %1 = load i32, ptr @cjpeg_wrbmp_checksum, align 4
  %2 = add nsw i32 %1, -209330
  %3 = icmp ne i32 %2, 0
  %4 = zext i1 %3 to i32
  ret i32 %4
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @cjpeg_wrbmp_init()
  call void @cjpeg_wrbmp_main()
  %2 = call i32 @cjpeg_wrbmp_return()
  ret i32 %2
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @cjpeg_wrbmp_initInput() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  %3 = alloca [3 x [256 x i8]], align 16
  call void @llvm.memcpy.p0.p0.i64(ptr align 16 %3, ptr align 16 @__const.cjpeg_wrbmp_initInput.tmp, i64 768, i1 true)
  store i32 0, ptr %1, align 4
  br label %4

4:                                                ; preds = %29, %0
  %5 = load i32, ptr %1, align 4
  %6 = icmp slt i32 %5, 3
  br i1 %6, label %7, label %32

7:                                                ; preds = %4
  store i32 0, ptr %2, align 4
  br label %8

8:                                                ; preds = %25, %7
  %9 = load i32, ptr %2, align 4
  %10 = icmp slt i32 %9, 256
  br i1 %10, label %11, label %28

11:                                               ; preds = %8
  %12 = load i32, ptr %1, align 4
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [3 x [256 x i8]], ptr %3, i64 0, i64 %13
  %15 = load i32, ptr %2, align 4
  %16 = sext i32 %15 to i64
  %17 = getelementptr inbounds [256 x i8], ptr %14, i64 0, i64 %16
  %18 = load volatile i8, ptr %17, align 1
  %19 = load i32, ptr %1, align 4
  %20 = sext i32 %19 to i64
  %21 = getelementptr inbounds [3 x [256 x i8]], ptr @cjpeg_wrbmp_colormap, i64 0, i64 %20
  %22 = load i32, ptr %2, align 4
  %23 = sext i32 %22 to i64
  %24 = getelementptr inbounds [256 x i8], ptr %21, i64 0, i64 %23
  store i8 %18, ptr %24, align 1
  br label %25

25:                                               ; preds = %11
  %26 = load i32, ptr %2, align 4
  %27 = add nsw i32 %26, 1
  store i32 %27, ptr %2, align 4
  br label %8, !llvm.loop !12

28:                                               ; preds = %8
  br label %29

29:                                               ; preds = %28
  %30 = load i32, ptr %1, align 4
  %31 = add nsw i32 %30, 1
  store i32 %31, ptr %1, align 4
  br label %4, !llvm.loop !13

32:                                               ; preds = %4
  ret void
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nounwind willreturn memory(argmem: readwrite) }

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
