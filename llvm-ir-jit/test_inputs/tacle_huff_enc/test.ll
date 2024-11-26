; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.huff_enc_t_bin_val = type { [32 x i8], i32 }
%struct.huff_enc_s_tree = type { i32, i64, ptr, ptr }

@huff_enc_input_pos = internal global i32 0, align 4
@huff_enc_output_pos = internal global i32 0, align 4
@huff_enc_encoded = internal global [419 x i8] c"\80\00\00\00P\85  \80d\04 ?\EF\FF\F0\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\04\07\A7\15\81\E8Ex\84\D9\14\A2\13\A4'\85\FC\8Ai\14\C2\13\81\F0\AC\8A\F8\96\0B\0B\F0\C9D@r5\11*%\C3\80\D4t\C2)b43\0C\84p\F4\03$!4'\87\A4!>\9CW\0En\16W2U\C6c\8E\8C\C2QN\9ET\81\FE\81\F8n\B3\9F\C0\91\85\B8\B8\1C\D2`\92I\0A\E2\15S\98J\0Do\84\C7\CA\DB\F1J\C1\A7i\DE\1F\93\067\1F\81(\E84\99\A0\94\12$\C5-\D8\CAV\1E\1F\B1Z\85\8A\F8\17Q\C3\A0d\D7]2\B9\E1\FB\17\06\E6\E1\E5pGP`\8D\CD\B0\E6U\C4\09\18]Zy\E1LD\98?\19k\8Ce\CC\D6M\1A\C2`\120M\D2\89\01\FD\04\E6\F88\F0\E0o\A3_\0A\0C\DF\07\EA\A7\81($`\87}\F5\FA\02\C6x\7F\00\91\85\D5\A7\87\95\C3C\EBl\09\18W\11f\98%\04\DE\83\BC\90I$\80I\14Q\98\B1\85\F8\1C\A5\83x\7F\F0\F2\B8h}m\81#\1E\04\91A\CAX\09\8Ag,\CDd\A7\18\98\0B\183%B\09\18\1F\AE\CA\D41\98\12`\9B\D0w\92-a08\1C\C2Z\E0\CC\90\E8\B0$`~\BB+S\0Cy\81\D1`\C5#\026\B0\F9\\\D0\CC\91\BC)\AA\B4G\10$`~\BB+S\13\00\91\81d\D1\0F+\877\06\EE\B4\C2Z\11\E5s\15\A8\FB\8C\83\A2\D9\A6]\16\04\8C\1F[\A67\19\CA\C0o\14\AB\CF'\C0", align 16
@huff_enc_output = internal global [1024 x i8] zeroinitializer, align 16
@huff_enc_plaintext = internal global ptr @.str, align 8
@huff_enc_val_to_write = internal global i8 0, align 1
@huff_enc_byte_nb_to_write = internal global i8 0, align 1
@.str = private unnamed_addr constant [602 x i8] c"You are doubtless asking \22How can I reduce the data size without losing some informations?\22. It's easy to answer to this question. I'll only take an example. I'm sure you have heard about the morse. This system established in the 19th century use a scheme very close to the huffman one. In the morse you encode the letters to transmit with two kinds of signs. If you encode these two sign possibilities in one bit, the symbol 'e' is transmitted in a single bit and the symbols 'y' and 'z' need four bits. Look at the symbols in the text you are reading, you'll fast understand the compression ratio...\00", align 1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_init() #0 {
  store i32 0, ptr @huff_enc_input_pos, align 4
  store i32 0, ptr @huff_enc_output_pos, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_enc_return() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %2, align 4
  br label %3

3:                                                ; preds = %22, %0
  %4 = load i32, ptr %2, align 4
  %5 = icmp slt i32 %4, 419
  br i1 %5, label %6, label %25

6:                                                ; preds = %3
  %7 = load i32, ptr %2, align 4
  %8 = sext i32 %7 to i64
  %9 = getelementptr inbounds [419 x i8], ptr @huff_enc_encoded, i64 0, i64 %8
  %10 = load i8, ptr %9, align 1
  %11 = zext i8 %10 to i32
  %12 = load i32, ptr %2, align 4
  %13 = sext i32 %12 to i64
  %14 = getelementptr inbounds [1024 x i8], ptr @huff_enc_output, i64 0, i64 %13
  %15 = load i8, ptr %14, align 1
  %16 = zext i8 %15 to i32
  %17 = icmp ne i32 %11, %16
  br i1 %17, label %18, label %21

18:                                               ; preds = %6
  %19 = load i32, ptr %2, align 4
  %20 = add nsw i32 %19, 1
  store i32 %20, ptr %1, align 4
  br label %26

21:                                               ; preds = %6
  br label %22

22:                                               ; preds = %21
  %23 = load i32, ptr %2, align 4
  %24 = add nsw i32 %23, 1
  store i32 %24, ptr %2, align 4
  br label %3, !llvm.loop !6

25:                                               ; preds = %3
  store i32 0, ptr %1, align 4
  br label %26

26:                                               ; preds = %25, %18
  %27 = load i32, ptr %1, align 4
  ret i32 %27
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_beginning_of_data() #0 {
  store i32 0, ptr @huff_enc_input_pos, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_enc_end_of_data() #0 {
  %1 = load i32, ptr @huff_enc_input_pos, align 4
  %2 = icmp sge i32 %1, 600
  %3 = zext i1 %2 to i32
  ret i32 %3
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_enc_read_byte() #0 {
  %1 = load ptr, ptr @huff_enc_plaintext, align 8
  %2 = load i32, ptr @huff_enc_input_pos, align 4
  %3 = add nsw i32 %2, 1
  store i32 %3, ptr @huff_enc_input_pos, align 4
  %4 = sext i32 %2 to i64
  %5 = getelementptr inbounds i8, ptr %1, i64 %4
  %6 = load i8, ptr %5, align 1
  %7 = sext i8 %6 to i32
  ret i32 %7
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_write_byte(i8 noundef signext %0) #0 {
  %2 = alloca i8, align 1
  store i8 %0, ptr %2, align 1
  %3 = load i8, ptr %2, align 1
  %4 = load i32, ptr @huff_enc_output_pos, align 4
  %5 = add nsw i32 %4, 1
  store i32 %5, ptr @huff_enc_output_pos, align 4
  %6 = sext i32 %4 to i64
  %7 = getelementptr inbounds [1024 x i8], ptr @huff_enc_output, i64 0, i64 %6
  store i8 %3, ptr %7, align 1
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %0) #0 {
  %2 = alloca i8, align 1
  %3 = alloca i8, align 1
  %4 = alloca i32, align 4
  %5 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %0, i32 0, i32 1
  %6 = load i32, ptr %5, align 8
  %7 = sub i32 %6, 1
  %8 = and i32 %7, 7
  %9 = trunc i32 %8 to i8
  store i8 %9, ptr %3, align 1
  %10 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %0, i32 0, i32 1
  %11 = load i32, ptr %10, align 8
  %12 = sub i32 %11, 1
  %13 = lshr i32 %12, 3
  store i32 %13, ptr %4, align 4
  store i8 1, ptr %2, align 1
  br label %14

14:                                               ; preds = %54, %1
  %15 = load i8, ptr %2, align 1
  %16 = zext i8 %15 to i32
  %17 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %0, i32 0, i32 1
  %18 = load i32, ptr %17, align 8
  %19 = icmp ule i32 %16, %18
  br i1 %19, label %20, label %57

20:                                               ; preds = %14
  %21 = load i8, ptr @huff_enc_val_to_write, align 1
  %22 = zext i8 %21 to i32
  %23 = shl i32 %22, 1
  %24 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %0, i32 0, i32 0
  %25 = load i32, ptr %4, align 4
  %26 = zext i32 %25 to i64
  %27 = getelementptr inbounds [32 x i8], ptr %24, i64 0, i64 %26
  %28 = load i8, ptr %27, align 1
  %29 = zext i8 %28 to i32
  %30 = load i8, ptr %3, align 1
  %31 = zext i8 %30 to i32
  %32 = ashr i32 %29, %31
  %33 = and i32 %32, 1
  %34 = or i32 %23, %33
  %35 = trunc i32 %34 to i8
  store i8 %35, ptr @huff_enc_val_to_write, align 1
  %36 = load i8, ptr %3, align 1
  %37 = icmp ne i8 %36, 0
  br i1 %37, label %41, label %38

38:                                               ; preds = %20
  %39 = load i32, ptr %4, align 4
  %40 = add i32 %39, -1
  store i32 %40, ptr %4, align 4
  store i8 7, ptr %3, align 1
  br label %44

41:                                               ; preds = %20
  %42 = load i8, ptr %3, align 1
  %43 = add i8 %42, -1
  store i8 %43, ptr %3, align 1
  br label %44

44:                                               ; preds = %41, %38
  %45 = load i8, ptr @huff_enc_byte_nb_to_write, align 1
  %46 = zext i8 %45 to i32
  %47 = icmp eq i32 %46, 7
  br i1 %47, label %48, label %50

48:                                               ; preds = %44
  %49 = load i8, ptr @huff_enc_val_to_write, align 1
  call void @huff_enc_write_byte(i8 noundef signext %49)
  store i8 0, ptr @huff_enc_byte_nb_to_write, align 1
  store i8 0, ptr @huff_enc_val_to_write, align 1
  br label %53

50:                                               ; preds = %44
  %51 = load i8, ptr @huff_enc_byte_nb_to_write, align 1
  %52 = add i8 %51, 1
  store i8 %52, ptr @huff_enc_byte_nb_to_write, align 1
  br label %53

53:                                               ; preds = %50, %48
  br label %54

54:                                               ; preds = %53
  %55 = load i8, ptr %2, align 1
  %56 = add i8 %55, 1
  store i8 %56, ptr %2, align 1
  br label %14, !llvm.loop !8

57:                                               ; preds = %14
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_fill_encoding() #0 {
  %1 = load i8, ptr @huff_enc_byte_nb_to_write, align 1
  %2 = icmp ne i8 %1, 0
  br i1 %2, label %3, label %11

3:                                                ; preds = %0
  %4 = load i8, ptr @huff_enc_val_to_write, align 1
  %5 = zext i8 %4 to i32
  %6 = load i8, ptr @huff_enc_byte_nb_to_write, align 1
  %7 = zext i8 %6 to i32
  %8 = sub nsw i32 8, %7
  %9 = shl i32 %5, %8
  %10 = trunc i32 %9 to i8
  call void @huff_enc_write_byte(i8 noundef signext %10)
  br label %11

11:                                               ; preds = %3, %0
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_write_header(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca %struct.huff_enc_t_bin_val, align 8
  %6 = alloca %struct.huff_enc_t_bin_val, align 8
  %7 = alloca %struct.huff_enc_t_bin_val, align 8
  %8 = alloca %struct.huff_enc_t_bin_val, align 8
  store ptr %0, ptr %2, align 8
  %9 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %5, i32 0, i32 0
  %10 = getelementptr inbounds [32 x i8], ptr %9, i64 0, i64 0
  store i8 0, ptr %10, align 4
  %11 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %5, i32 0, i32 1
  store i32 1, ptr %11, align 4
  %12 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %6, i32 0, i32 0
  %13 = getelementptr inbounds [32 x i8], ptr %12, i64 0, i64 0
  store i8 1, ptr %13, align 4
  %14 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %6, i32 0, i32 1
  store i32 1, ptr %14, align 4
  store i32 0, ptr %3, align 4
  store i32 0, ptr %4, align 4
  br label %15

15:                                               ; preds = %30, %1
  %16 = load i32, ptr %4, align 4
  %17 = icmp ule i32 %16, 255
  br i1 %17, label %18, label %33

18:                                               ; preds = %15
  %19 = load ptr, ptr %2, align 8
  %20 = load i32, ptr %4, align 4
  %21 = zext i32 %20 to i64
  %22 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %19, i64 %21
  %23 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %22, i32 0, i32 1
  %24 = load i32, ptr %23, align 4
  %25 = icmp ne i32 %24, 0
  br i1 %25, label %26, label %29

26:                                               ; preds = %18
  %27 = load i32, ptr %3, align 4
  %28 = add i32 %27, 1
  store i32 %28, ptr %3, align 4
  br label %29

29:                                               ; preds = %26, %18
  br label %30

30:                                               ; preds = %29
  %31 = load i32, ptr %4, align 4
  %32 = add i32 %31, 1
  store i32 %32, ptr %4, align 4
  br label %15, !llvm.loop !9

33:                                               ; preds = %15
  %34 = load i32, ptr %3, align 4
  %35 = icmp ult i32 %34, 32
  br i1 %35, label %36, label %65

36:                                               ; preds = %33
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %5)
  %37 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 1
  store i32 5, ptr %37, align 4
  %38 = load i32, ptr %3, align 4
  %39 = sub i32 %38, 1
  %40 = trunc i32 %39 to i8
  %41 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 0
  %42 = getelementptr inbounds [32 x i8], ptr %41, i64 0, i64 0
  store i8 %40, ptr %42, align 4
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %7)
  %43 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 1
  store i32 8, ptr %43, align 4
  store i32 0, ptr %4, align 4
  br label %44

44:                                               ; preds = %61, %36
  %45 = load i32, ptr %4, align 4
  %46 = icmp ule i32 %45, 255
  br i1 %46, label %47, label %64

47:                                               ; preds = %44
  %48 = load ptr, ptr %2, align 8
  %49 = load i32, ptr %4, align 4
  %50 = zext i32 %49 to i64
  %51 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %48, i64 %50
  %52 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %51, i32 0, i32 1
  %53 = load i32, ptr %52, align 4
  %54 = icmp ne i32 %53, 0
  br i1 %54, label %55, label %60

55:                                               ; preds = %47
  %56 = load i32, ptr %4, align 4
  %57 = trunc i32 %56 to i8
  %58 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 0
  %59 = getelementptr inbounds [32 x i8], ptr %58, i64 0, i64 0
  store i8 %57, ptr %59, align 4
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %7)
  br label %60

60:                                               ; preds = %55, %47
  br label %61

61:                                               ; preds = %60
  %62 = load i32, ptr %4, align 4
  %63 = add i32 %62, 1
  store i32 %63, ptr %4, align 4
  br label %44, !llvm.loop !10

64:                                               ; preds = %44
  br label %84

65:                                               ; preds = %33
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %6)
  store i32 0, ptr %4, align 4
  br label %66

66:                                               ; preds = %80, %65
  %67 = load i32, ptr %4, align 4
  %68 = icmp ule i32 %67, 255
  br i1 %68, label %69, label %83

69:                                               ; preds = %66
  %70 = load ptr, ptr %2, align 8
  %71 = load i32, ptr %4, align 4
  %72 = zext i32 %71 to i64
  %73 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %70, i64 %72
  %74 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %73, i32 0, i32 1
  %75 = load i32, ptr %74, align 4
  %76 = icmp ne i32 %75, 0
  br i1 %76, label %77, label %78

77:                                               ; preds = %69
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %6)
  br label %79

78:                                               ; preds = %69
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %5)
  br label %79

79:                                               ; preds = %78, %77
  br label %80

80:                                               ; preds = %79
  %81 = load i32, ptr %4, align 4
  %82 = add i32 %81, 1
  store i32 %82, ptr %4, align 4
  br label %66, !llvm.loop !11

83:                                               ; preds = %66
  br label %84

84:                                               ; preds = %83, %64
  store i32 0, ptr %3, align 4
  br label %85

85:                                               ; preds = %114, %84
  %86 = load i32, ptr %3, align 4
  %87 = icmp ule i32 %86, 256
  br i1 %87, label %88, label %117

88:                                               ; preds = %85
  %89 = load ptr, ptr %2, align 8
  %90 = load i32, ptr %3, align 4
  %91 = zext i32 %90 to i64
  %92 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %89, i64 %91
  %93 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %92, i32 0, i32 1
  %94 = load i32, ptr %93, align 4
  store i32 %94, ptr %4, align 4
  %95 = icmp ne i32 %94, 0
  br i1 %95, label %96, label %113

96:                                               ; preds = %88
  %97 = load i32, ptr %4, align 4
  %98 = icmp ult i32 %97, 33
  br i1 %98, label %99, label %101

99:                                               ; preds = %96
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %5)
  %100 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 1
  store i32 5, ptr %100, align 4
  br label %103

101:                                              ; preds = %96
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %6)
  %102 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 1
  store i32 8, ptr %102, align 4
  br label %103

103:                                              ; preds = %101, %99
  %104 = load i32, ptr %4, align 4
  %105 = sub i32 %104, 1
  %106 = trunc i32 %105 to i8
  %107 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 0
  %108 = getelementptr inbounds [32 x i8], ptr %107, i64 0, i64 0
  store i8 %106, ptr %108, align 4
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %7)
  %109 = load ptr, ptr %2, align 8
  %110 = load i32, ptr %3, align 4
  %111 = zext i32 %110 to i64
  %112 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %109, i64 %111
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %8, ptr align 4 %112, i64 36, i1 false)
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %8)
  br label %113

113:                                              ; preds = %103, %88
  br label %114

114:                                              ; preds = %113
  %115 = load i32, ptr %3, align 4
  %116 = add i32 %115, 1
  store i32 %116, ptr %3, align 4
  br label %85, !llvm.loop !12

117:                                              ; preds = %85
  ret void
}

; Function Attrs: nocallback nofree nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i64, i1 immarg) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  %7 = load ptr, ptr %3, align 8
  store ptr %7, ptr %5, align 8
  %8 = load ptr, ptr %4, align 8
  store ptr %8, ptr %6, align 8
  %9 = load ptr, ptr %6, align 8
  %10 = load ptr, ptr %9, align 8
  %11 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %10, i32 0, i32 1
  %12 = load i64, ptr %11, align 8
  %13 = load ptr, ptr %5, align 8
  %14 = load ptr, ptr %13, align 8
  %15 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %14, i32 0, i32 1
  %16 = load i64, ptr %15, align 8
  %17 = xor i64 %12, %16
  %18 = icmp ne i64 %17, 0
  br i1 %18, label %19, label %31

19:                                               ; preds = %2
  %20 = load ptr, ptr %6, align 8
  %21 = load ptr, ptr %20, align 8
  %22 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %21, i32 0, i32 1
  %23 = load i64, ptr %22, align 8
  %24 = load ptr, ptr %5, align 8
  %25 = load ptr, ptr %24, align 8
  %26 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %25, i32 0, i32 1
  %27 = load i64, ptr %26, align 8
  %28 = icmp ult i64 %23, %27
  %29 = zext i1 %28 to i64
  %30 = select i1 %28, i32 -1, i32 1
  br label %32

31:                                               ; preds = %2
  br label %32

32:                                               ; preds = %31, %19
  %33 = phi i32 [ %30, %19 ], [ 0, %31 ]
  ret i32 %33
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_swapi(ptr noundef %0, ptr noundef %1, i64 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i8, align 1
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store i64 %2, ptr %6, align 8
  %10 = load ptr, ptr %4, align 8
  store ptr %10, ptr %7, align 8
  %11 = load ptr, ptr %5, align 8
  store ptr %11, ptr %8, align 8
  br label %12

12:                                               ; preds = %24, %3
  %13 = load ptr, ptr %7, align 8
  %14 = load i8, ptr %13, align 1
  store i8 %14, ptr %9, align 1
  %15 = load ptr, ptr %8, align 8
  %16 = load i8, ptr %15, align 1
  %17 = load ptr, ptr %7, align 8
  %18 = getelementptr inbounds i8, ptr %17, i32 1
  store ptr %18, ptr %7, align 8
  store i8 %16, ptr %17, align 1
  %19 = load i8, ptr %9, align 1
  %20 = load ptr, ptr %8, align 8
  %21 = getelementptr inbounds i8, ptr %20, i32 1
  store ptr %21, ptr %8, align 8
  store i8 %19, ptr %20, align 1
  %22 = load i64, ptr %6, align 8
  %23 = sub i64 %22, 1
  store i64 %23, ptr %6, align 8
  br label %24

24:                                               ; preds = %12
  %25 = load i64, ptr %6, align 8
  %26 = icmp ne i64 %25, 0
  br i1 %26, label %12, label %27, !llvm.loop !13

27:                                               ; preds = %24
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @huff_enc_pivot(ptr noundef %0, i64 noundef %1, i64 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  %11 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  store i64 %1, ptr %6, align 8
  store i64 %2, ptr %7, align 8
  %12 = load i64, ptr %6, align 8
  %13 = udiv i64 %12, 6
  %14 = load i64, ptr %7, align 8
  %15 = mul i64 %13, %14
  store i64 %15, ptr %8, align 8
  %16 = load ptr, ptr %5, align 8
  %17 = load i64, ptr %8, align 8
  %18 = getelementptr inbounds i8, ptr %16, i64 %17
  store ptr %18, ptr %9, align 8
  %19 = load i64, ptr %8, align 8
  %20 = load i64, ptr %8, align 8
  %21 = add nsw i64 %20, %19
  store i64 %21, ptr %8, align 8
  %22 = load ptr, ptr %9, align 8
  %23 = load i64, ptr %8, align 8
  %24 = getelementptr inbounds i8, ptr %22, i64 %23
  store ptr %24, ptr %10, align 8
  %25 = load ptr, ptr %10, align 8
  %26 = load i64, ptr %8, align 8
  %27 = getelementptr inbounds i8, ptr %25, i64 %26
  store ptr %27, ptr %11, align 8
  %28 = load ptr, ptr %9, align 8
  %29 = load ptr, ptr %10, align 8
  %30 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %28, ptr noundef %29)
  %31 = icmp slt i32 %30, 0
  br i1 %31, label %32, label %48

32:                                               ; preds = %3
  %33 = load ptr, ptr %9, align 8
  %34 = load ptr, ptr %11, align 8
  %35 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %33, ptr noundef %34)
  %36 = icmp slt i32 %35, 0
  br i1 %36, label %37, label %46

37:                                               ; preds = %32
  %38 = load ptr, ptr %10, align 8
  %39 = load ptr, ptr %11, align 8
  %40 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %38, ptr noundef %39)
  %41 = icmp slt i32 %40, 0
  br i1 %41, label %42, label %44

42:                                               ; preds = %37
  %43 = load ptr, ptr %10, align 8
  store ptr %43, ptr %4, align 8
  br label %64

44:                                               ; preds = %37
  %45 = load ptr, ptr %11, align 8
  store ptr %45, ptr %4, align 8
  br label %64

46:                                               ; preds = %32
  %47 = load ptr, ptr %9, align 8
  store ptr %47, ptr %4, align 8
  br label %64

48:                                               ; preds = %3
  %49 = load ptr, ptr %10, align 8
  %50 = load ptr, ptr %11, align 8
  %51 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %49, ptr noundef %50)
  %52 = icmp slt i32 %51, 0
  br i1 %52, label %53, label %62

53:                                               ; preds = %48
  %54 = load ptr, ptr %9, align 8
  %55 = load ptr, ptr %11, align 8
  %56 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %54, ptr noundef %55)
  %57 = icmp slt i32 %56, 0
  br i1 %57, label %58, label %60

58:                                               ; preds = %53
  %59 = load ptr, ptr %9, align 8
  store ptr %59, ptr %4, align 8
  br label %64

60:                                               ; preds = %53
  %61 = load ptr, ptr %11, align 8
  store ptr %61, ptr %4, align 8
  br label %64

62:                                               ; preds = %48
  %63 = load ptr, ptr %10, align 8
  store ptr %63, ptr %4, align 8
  br label %64

64:                                               ; preds = %62, %60, %58, %46, %44, %42
  %65 = load ptr, ptr %4, align 8
  ret ptr %65
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_qsort(ptr noundef %0, i64 noundef %1, i64 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store i64 %1, ptr %5, align 8
  store i64 %2, ptr %6, align 8
  store i32 0, ptr %11, align 4
  br label %12

12:                                               ; preds = %123, %3
  %13 = load i64, ptr %5, align 8
  %14 = icmp ugt i64 %13, 1
  br i1 %14, label %15, label %124

15:                                               ; preds = %12
  %16 = load i64, ptr %5, align 8
  %17 = icmp ugt i64 %16, 10
  br i1 %17, label %18, label %23

18:                                               ; preds = %15
  %19 = load ptr, ptr %4, align 8
  %20 = load i64, ptr %5, align 8
  %21 = load i64, ptr %6, align 8
  %22 = call ptr @huff_enc_pivot(ptr noundef %19, i64 noundef %20, i64 noundef %21)
  store ptr %22, ptr %8, align 8
  br label %30

23:                                               ; preds = %15
  %24 = load ptr, ptr %4, align 8
  %25 = load i64, ptr %5, align 8
  %26 = lshr i64 %25, 1
  %27 = load i64, ptr %6, align 8
  %28 = mul i64 %26, %27
  %29 = getelementptr inbounds i8, ptr %24, i64 %28
  store ptr %29, ptr %8, align 8
  br label %30

30:                                               ; preds = %23, %18
  %31 = load ptr, ptr %4, align 8
  %32 = load ptr, ptr %8, align 8
  %33 = load i64, ptr %6, align 8
  call void @huff_enc_swapi(ptr noundef %31, ptr noundef %32, i64 noundef %33)
  %34 = load ptr, ptr %4, align 8
  store ptr %34, ptr %8, align 8
  %35 = load ptr, ptr %4, align 8
  %36 = load i64, ptr %5, align 8
  %37 = load i64, ptr %6, align 8
  %38 = mul i64 %36, %37
  %39 = getelementptr inbounds i8, ptr %35, i64 %38
  store ptr %39, ptr %10, align 8
  %40 = load ptr, ptr %10, align 8
  store ptr %40, ptr %9, align 8
  br label %41

41:                                               ; preds = %30, %81
  %42 = load i32, ptr %11, align 4
  %43 = add i32 %42, 1
  store i32 %43, ptr %11, align 4
  br label %44

44:                                               ; preds = %57, %41
  %45 = load i64, ptr %6, align 8
  %46 = load ptr, ptr %8, align 8
  %47 = getelementptr inbounds i8, ptr %46, i64 %45
  store ptr %47, ptr %8, align 8
  br label %48

48:                                               ; preds = %44
  %49 = load ptr, ptr %8, align 8
  %50 = load ptr, ptr %10, align 8
  %51 = icmp ult ptr %49, %50
  br i1 %51, label %52, label %57

52:                                               ; preds = %48
  %53 = load ptr, ptr %8, align 8
  %54 = load ptr, ptr %4, align 8
  %55 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %53, ptr noundef %54)
  %56 = icmp slt i32 %55, 0
  br label %57

57:                                               ; preds = %52, %48
  %58 = phi i1 [ false, %48 ], [ %56, %52 ]
  br i1 %58, label %44, label %59, !llvm.loop !14

59:                                               ; preds = %57
  br label %60

60:                                               ; preds = %74, %59
  %61 = load i64, ptr %6, align 8
  %62 = load ptr, ptr %9, align 8
  %63 = sub i64 0, %61
  %64 = getelementptr inbounds i8, ptr %62, i64 %63
  store ptr %64, ptr %9, align 8
  br label %65

65:                                               ; preds = %60
  %66 = load ptr, ptr %9, align 8
  %67 = load ptr, ptr %4, align 8
  %68 = icmp ugt ptr %66, %67
  br i1 %68, label %69, label %74

69:                                               ; preds = %65
  %70 = load ptr, ptr %9, align 8
  %71 = load ptr, ptr %4, align 8
  %72 = call i32 @huff_enc_weighhuff_enc_t_tree_comp(ptr noundef %70, ptr noundef %71)
  %73 = icmp sgt i32 %72, 0
  br label %74

74:                                               ; preds = %69, %65
  %75 = phi i1 [ false, %65 ], [ %73, %69 ]
  br i1 %75, label %60, label %76, !llvm.loop !15

76:                                               ; preds = %74
  %77 = load ptr, ptr %9, align 8
  %78 = load ptr, ptr %8, align 8
  %79 = icmp ult ptr %77, %78
  br i1 %79, label %80, label %81

80:                                               ; preds = %76
  br label %85

81:                                               ; preds = %76
  %82 = load ptr, ptr %8, align 8
  %83 = load ptr, ptr %9, align 8
  %84 = load i64, ptr %6, align 8
  call void @huff_enc_swapi(ptr noundef %82, ptr noundef %83, i64 noundef %84)
  br label %41

85:                                               ; preds = %80
  %86 = load ptr, ptr %4, align 8
  %87 = load ptr, ptr %9, align 8
  %88 = load i64, ptr %6, align 8
  call void @huff_enc_swapi(ptr noundef %86, ptr noundef %87, i64 noundef %88)
  %89 = load ptr, ptr %9, align 8
  %90 = load ptr, ptr %4, align 8
  %91 = ptrtoint ptr %89 to i64
  %92 = ptrtoint ptr %90 to i64
  %93 = sub i64 %91, %92
  %94 = load i64, ptr %6, align 8
  %95 = udiv i64 %93, %94
  store i64 %95, ptr %7, align 8
  %96 = load i64, ptr %5, align 8
  %97 = load i64, ptr %7, align 8
  %98 = sub i64 %96, %97
  %99 = sub i64 %98, 1
  store i64 %99, ptr %5, align 8
  %100 = load i64, ptr %7, align 8
  %101 = load i64, ptr %5, align 8
  %102 = icmp uge i64 %100, %101
  br i1 %102, label %103, label %113

103:                                              ; preds = %85
  %104 = load ptr, ptr %4, align 8
  %105 = load i64, ptr %7, align 8
  %106 = load i64, ptr %6, align 8
  call void @huff_enc_qsort(ptr noundef %104, i64 noundef %105, i64 noundef %106)
  %107 = load i64, ptr %7, align 8
  %108 = add i64 %107, 1
  %109 = load i64, ptr %6, align 8
  %110 = mul i64 %108, %109
  %111 = load ptr, ptr %4, align 8
  %112 = getelementptr inbounds i8, ptr %111, i64 %110
  store ptr %112, ptr %4, align 8
  br label %123

113:                                              ; preds = %85
  %114 = load ptr, ptr %4, align 8
  %115 = load i64, ptr %7, align 8
  %116 = add i64 %115, 1
  %117 = load i64, ptr %6, align 8
  %118 = mul i64 %116, %117
  %119 = getelementptr inbounds i8, ptr %114, i64 %118
  %120 = load i64, ptr %5, align 8
  %121 = load i64, ptr %6, align 8
  call void @huff_enc_qsort(ptr noundef %119, i64 noundef %120, i64 noundef %121)
  %122 = load i64, ptr %7, align 8
  store i64 %122, ptr %5, align 8
  br label %123

123:                                              ; preds = %113, %103
  br label %12, !llvm.loop !16

124:                                              ; preds = %12
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @huff_enc_build_tree_encoding(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca [257 x ptr], align 16
  %6 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %4, align 4
  store i32 0, ptr %3, align 4
  br label %7

7:                                                ; preds = %40, %1
  %8 = load i32, ptr %3, align 4
  %9 = icmp ule i32 %8, 256
  br i1 %9, label %10, label %43

10:                                               ; preds = %7
  %11 = load ptr, ptr %2, align 8
  %12 = load i32, ptr %4, align 4
  %13 = add i32 %12, 1
  store i32 %13, ptr %4, align 4
  %14 = zext i32 %12 to i64
  %15 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %11, i64 %14
  %16 = load i32, ptr %3, align 4
  %17 = zext i32 %16 to i64
  %18 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %17
  store ptr %15, ptr %18, align 8
  %19 = load i32, ptr %3, align 4
  %20 = load i32, ptr %3, align 4
  %21 = zext i32 %20 to i64
  %22 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %21
  %23 = load ptr, ptr %22, align 8
  %24 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %23, i32 0, i32 0
  store i32 %19, ptr %24, align 8
  %25 = load i32, ptr %3, align 4
  %26 = zext i32 %25 to i64
  %27 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %26
  %28 = load ptr, ptr %27, align 8
  %29 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %28, i32 0, i32 1
  store i64 0, ptr %29, align 8
  %30 = load i32, ptr %3, align 4
  %31 = zext i32 %30 to i64
  %32 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %31
  %33 = load ptr, ptr %32, align 8
  %34 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %33, i32 0, i32 2
  store ptr null, ptr %34, align 8
  %35 = load i32, ptr %3, align 4
  %36 = zext i32 %35 to i64
  %37 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %36
  %38 = load ptr, ptr %37, align 8
  %39 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %38, i32 0, i32 3
  store ptr null, ptr %39, align 8
  br label %40

40:                                               ; preds = %10
  %41 = load i32, ptr %3, align 4
  %42 = add i32 %41, 1
  store i32 %42, ptr %3, align 4
  br label %7, !llvm.loop !17

43:                                               ; preds = %7
  %44 = call i32 @huff_enc_end_of_data()
  %45 = icmp ne i32 %44, 0
  br i1 %45, label %152, label %46

46:                                               ; preds = %43
  br label %47

47:                                               ; preds = %51, %46
  %48 = call i32 @huff_enc_end_of_data()
  %49 = icmp ne i32 %48, 0
  %50 = xor i1 %49, true
  br i1 %50, label %51, label %60

51:                                               ; preds = %47
  %52 = call i32 @huff_enc_read_byte()
  store i32 %52, ptr %3, align 4
  %53 = load i32, ptr %3, align 4
  %54 = zext i32 %53 to i64
  %55 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %54
  %56 = load ptr, ptr %55, align 8
  %57 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %56, i32 0, i32 1
  %58 = load i64, ptr %57, align 8
  %59 = add i64 %58, 1
  store i64 %59, ptr %57, align 8
  br label %47, !llvm.loop !18

60:                                               ; preds = %47
  %61 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 256
  %62 = load ptr, ptr %61, align 16
  %63 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %62, i32 0, i32 1
  store i64 1, ptr %63, align 8
  %64 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 0
  call void @huff_enc_qsort(ptr noundef %64, i64 noundef 257, i64 noundef 8)
  store i32 256, ptr %3, align 4
  br label %65

65:                                               ; preds = %80, %60
  %66 = load i32, ptr %3, align 4
  %67 = icmp ne i32 %66, 0
  br i1 %67, label %68, label %77

68:                                               ; preds = %65
  %69 = load i32, ptr %3, align 4
  %70 = zext i32 %69 to i64
  %71 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %70
  %72 = load ptr, ptr %71, align 8
  %73 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %72, i32 0, i32 1
  %74 = load i64, ptr %73, align 8
  %75 = icmp ne i64 %74, 0
  %76 = xor i1 %75, true
  br label %77

77:                                               ; preds = %68, %65
  %78 = phi i1 [ false, %65 ], [ %76, %68 ]
  br i1 %78, label %79, label %83

79:                                               ; preds = %77
  br label %80

80:                                               ; preds = %79
  %81 = load i32, ptr %3, align 4
  %82 = add i32 %81, -1
  store i32 %82, ptr %3, align 4
  br label %65, !llvm.loop !19

83:                                               ; preds = %77
  %84 = load i32, ptr %3, align 4
  %85 = add i32 %84, 1
  store i32 %85, ptr %3, align 4
  br label %86

86:                                               ; preds = %150, %83
  %87 = load i32, ptr %3, align 4
  %88 = icmp ugt i32 %87, 0
  br i1 %88, label %89, label %151

89:                                               ; preds = %86
  %90 = load ptr, ptr %2, align 8
  %91 = load i32, ptr %4, align 4
  %92 = add i32 %91, 1
  store i32 %92, ptr %4, align 4
  %93 = zext i32 %91 to i64
  %94 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %90, i64 %93
  store ptr %94, ptr %6, align 8
  %95 = load ptr, ptr %6, align 8
  %96 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %95, i32 0, i32 0
  store i32 257, ptr %96, align 8
  %97 = load i32, ptr %3, align 4
  %98 = add i32 %97, -1
  store i32 %98, ptr %3, align 4
  %99 = zext i32 %98 to i64
  %100 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %99
  %101 = load ptr, ptr %100, align 8
  %102 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %101, i32 0, i32 1
  %103 = load i64, ptr %102, align 8
  %104 = load ptr, ptr %6, align 8
  %105 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %104, i32 0, i32 1
  store i64 %103, ptr %105, align 8
  %106 = load i32, ptr %3, align 4
  %107 = zext i32 %106 to i64
  %108 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %107
  %109 = load ptr, ptr %108, align 8
  %110 = load ptr, ptr %6, align 8
  %111 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %110, i32 0, i32 2
  store ptr %109, ptr %111, align 8
  %112 = load i32, ptr %3, align 4
  %113 = icmp ne i32 %112, 0
  br i1 %113, label %114, label %133

114:                                              ; preds = %89
  %115 = load i32, ptr %3, align 4
  %116 = add i32 %115, -1
  store i32 %116, ptr %3, align 4
  %117 = load i32, ptr %3, align 4
  %118 = zext i32 %117 to i64
  %119 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %118
  %120 = load ptr, ptr %119, align 8
  %121 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %120, i32 0, i32 1
  %122 = load i64, ptr %121, align 8
  %123 = load ptr, ptr %6, align 8
  %124 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %123, i32 0, i32 1
  %125 = load i64, ptr %124, align 8
  %126 = add i64 %125, %122
  store i64 %126, ptr %124, align 8
  %127 = load i32, ptr %3, align 4
  %128 = zext i32 %127 to i64
  %129 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %128
  %130 = load ptr, ptr %129, align 8
  %131 = load ptr, ptr %6, align 8
  %132 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %131, i32 0, i32 3
  store ptr %130, ptr %132, align 8
  br label %136

133:                                              ; preds = %89
  %134 = load ptr, ptr %6, align 8
  %135 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %134, i32 0, i32 3
  store ptr null, ptr %135, align 8
  br label %136

136:                                              ; preds = %133, %114
  %137 = load ptr, ptr %6, align 8
  %138 = load i32, ptr %3, align 4
  %139 = zext i32 %138 to i64
  %140 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 %139
  store ptr %137, ptr %140, align 8
  %141 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 0
  %142 = load i32, ptr %3, align 4
  %143 = add i32 %142, 1
  %144 = zext i32 %143 to i64
  call void @huff_enc_qsort(ptr noundef %141, i64 noundef %144, i64 noundef 8)
  %145 = load i32, ptr %3, align 4
  %146 = icmp ne i32 %145, 0
  br i1 %146, label %147, label %150

147:                                              ; preds = %136
  %148 = load i32, ptr %3, align 4
  %149 = add i32 %148, 1
  store i32 %149, ptr %3, align 4
  br label %150

150:                                              ; preds = %147, %136
  br label %86, !llvm.loop !20

151:                                              ; preds = %86
  br label %152

152:                                              ; preds = %151, %43
  %153 = getelementptr inbounds [257 x ptr], ptr %5, i64 0, i64 0
  %154 = load ptr, ptr %153, align 16
  ret ptr %154
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_encode_codes_table(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca %struct.huff_enc_t_bin_val, align 4
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %9 = load ptr, ptr %4, align 8
  %10 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %9, i32 0, i32 0
  %11 = load i32, ptr %10, align 8
  %12 = icmp eq i32 %11, 257
  br i1 %12, label %13, label %130

13:                                               ; preds = %3
  %14 = load ptr, ptr %4, align 8
  %15 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %14, i32 0, i32 2
  %16 = load ptr, ptr %15, align 8
  %17 = icmp ne ptr %16, null
  br i1 %17, label %18, label %73

18:                                               ; preds = %13
  %19 = load ptr, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %8, ptr align 4 %19, i64 36, i1 false)
  store i32 31, ptr %7, align 4
  br label %20

20:                                               ; preds = %48, %18
  %21 = load i32, ptr %7, align 4
  %22 = icmp ugt i32 %21, 0
  br i1 %22, label %23, label %51

23:                                               ; preds = %20
  %24 = load ptr, ptr %6, align 8
  %25 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %24, i32 0, i32 0
  %26 = load i32, ptr %7, align 4
  %27 = zext i32 %26 to i64
  %28 = getelementptr inbounds [32 x i8], ptr %25, i64 0, i64 %27
  %29 = load i8, ptr %28, align 1
  %30 = zext i8 %29 to i32
  %31 = shl i32 %30, 1
  %32 = load ptr, ptr %6, align 8
  %33 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %32, i32 0, i32 0
  %34 = load i32, ptr %7, align 4
  %35 = sub i32 %34, 1
  %36 = zext i32 %35 to i64
  %37 = getelementptr inbounds [32 x i8], ptr %33, i64 0, i64 %36
  %38 = load i8, ptr %37, align 1
  %39 = zext i8 %38 to i32
  %40 = ashr i32 %39, 7
  %41 = or i32 %31, %40
  %42 = trunc i32 %41 to i8
  %43 = load ptr, ptr %6, align 8
  %44 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %43, i32 0, i32 0
  %45 = load i32, ptr %7, align 4
  %46 = zext i32 %45 to i64
  %47 = getelementptr inbounds [32 x i8], ptr %44, i64 0, i64 %46
  store i8 %42, ptr %47, align 1
  br label %48

48:                                               ; preds = %23
  %49 = load i32, ptr %7, align 4
  %50 = add i32 %49, -1
  store i32 %50, ptr %7, align 4
  br label %20, !llvm.loop !21

51:                                               ; preds = %20
  %52 = load ptr, ptr %6, align 8
  %53 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %52, i32 0, i32 0
  %54 = getelementptr inbounds [32 x i8], ptr %53, i64 0, i64 0
  %55 = load i8, ptr %54, align 4
  %56 = zext i8 %55 to i32
  %57 = shl i32 %56, 1
  %58 = or i32 %57, 1
  %59 = trunc i32 %58 to i8
  %60 = load ptr, ptr %6, align 8
  %61 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %60, i32 0, i32 0
  %62 = getelementptr inbounds [32 x i8], ptr %61, i64 0, i64 0
  store i8 %59, ptr %62, align 4
  %63 = load ptr, ptr %6, align 8
  %64 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %63, i32 0, i32 1
  %65 = load i32, ptr %64, align 4
  %66 = add i32 %65, 1
  store i32 %66, ptr %64, align 4
  %67 = load ptr, ptr %4, align 8
  %68 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %67, i32 0, i32 2
  %69 = load ptr, ptr %68, align 8
  %70 = load ptr, ptr %5, align 8
  %71 = load ptr, ptr %6, align 8
  call void @huff_enc_encode_codes_table(ptr noundef %69, ptr noundef %70, ptr noundef %71)
  %72 = load ptr, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %72, ptr align 4 %8, i64 36, i1 false)
  br label %73

73:                                               ; preds = %51, %13
  %74 = load ptr, ptr %4, align 8
  %75 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %74, i32 0, i32 3
  %76 = load ptr, ptr %75, align 8
  %77 = icmp ne ptr %76, null
  br i1 %77, label %78, label %129

78:                                               ; preds = %73
  %79 = load ptr, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %8, ptr align 4 %79, i64 36, i1 false)
  store i32 31, ptr %7, align 4
  br label %80

80:                                               ; preds = %108, %78
  %81 = load i32, ptr %7, align 4
  %82 = icmp ugt i32 %81, 0
  br i1 %82, label %83, label %111

83:                                               ; preds = %80
  %84 = load ptr, ptr %6, align 8
  %85 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %84, i32 0, i32 0
  %86 = load i32, ptr %7, align 4
  %87 = zext i32 %86 to i64
  %88 = getelementptr inbounds [32 x i8], ptr %85, i64 0, i64 %87
  %89 = load i8, ptr %88, align 1
  %90 = zext i8 %89 to i32
  %91 = shl i32 %90, 1
  %92 = load ptr, ptr %6, align 8
  %93 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %92, i32 0, i32 0
  %94 = load i32, ptr %7, align 4
  %95 = sub i32 %94, 1
  %96 = zext i32 %95 to i64
  %97 = getelementptr inbounds [32 x i8], ptr %93, i64 0, i64 %96
  %98 = load i8, ptr %97, align 1
  %99 = zext i8 %98 to i32
  %100 = ashr i32 %99, 7
  %101 = or i32 %91, %100
  %102 = trunc i32 %101 to i8
  %103 = load ptr, ptr %6, align 8
  %104 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %103, i32 0, i32 0
  %105 = load i32, ptr %7, align 4
  %106 = zext i32 %105 to i64
  %107 = getelementptr inbounds [32 x i8], ptr %104, i64 0, i64 %106
  store i8 %102, ptr %107, align 1
  br label %108

108:                                              ; preds = %83
  %109 = load i32, ptr %7, align 4
  %110 = add i32 %109, -1
  store i32 %110, ptr %7, align 4
  br label %80, !llvm.loop !22

111:                                              ; preds = %80
  %112 = load ptr, ptr %6, align 8
  %113 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %112, i32 0, i32 0
  %114 = getelementptr inbounds [32 x i8], ptr %113, i64 0, i64 0
  %115 = load i8, ptr %114, align 4
  %116 = zext i8 %115 to i32
  %117 = shl i32 %116, 1
  %118 = trunc i32 %117 to i8
  store i8 %118, ptr %114, align 4
  %119 = load ptr, ptr %6, align 8
  %120 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %119, i32 0, i32 1
  %121 = load i32, ptr %120, align 4
  %122 = add i32 %121, 1
  store i32 %122, ptr %120, align 4
  %123 = load ptr, ptr %4, align 8
  %124 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %123, i32 0, i32 3
  %125 = load ptr, ptr %124, align 8
  %126 = load ptr, ptr %5, align 8
  %127 = load ptr, ptr %6, align 8
  call void @huff_enc_encode_codes_table(ptr noundef %125, ptr noundef %126, ptr noundef %127)
  %128 = load ptr, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %128, ptr align 4 %8, i64 36, i1 false)
  br label %129

129:                                              ; preds = %111, %73
  br label %138

130:                                              ; preds = %3
  %131 = load ptr, ptr %5, align 8
  %132 = load ptr, ptr %4, align 8
  %133 = getelementptr inbounds %struct.huff_enc_s_tree, ptr %132, i32 0, i32 0
  %134 = load i32, ptr %133, align 8
  %135 = zext i32 %134 to i64
  %136 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %131, i64 %135
  %137 = load ptr, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %136, ptr align 4 %137, i64 36, i1 false)
  br label %138

138:                                              ; preds = %130, %129
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_create_codes_table(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca %struct.huff_enc_t_bin_val, align 4
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  store i32 0, ptr %5, align 4
  br label %8

8:                                                ; preds = %16, %2
  %9 = load i32, ptr %5, align 4
  %10 = icmp ult i32 %9, 32
  br i1 %10, label %11, label %19

11:                                               ; preds = %8
  %12 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 0
  %13 = load i32, ptr %5, align 4
  %14 = zext i32 %13 to i64
  %15 = getelementptr inbounds [32 x i8], ptr %12, i64 0, i64 %14
  store i8 0, ptr %15, align 1
  br label %16

16:                                               ; preds = %11
  %17 = load i32, ptr %5, align 4
  %18 = add i32 %17, 1
  store i32 %18, ptr %5, align 4
  br label %8, !llvm.loop !23

19:                                               ; preds = %8
  %20 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %7, i32 0, i32 1
  store i32 0, ptr %20, align 4
  store i32 0, ptr %6, align 4
  br label %21

21:                                               ; preds = %46, %19
  %22 = load i32, ptr %6, align 4
  %23 = icmp ult i32 %22, 257
  br i1 %23, label %24, label %49

24:                                               ; preds = %21
  store i32 0, ptr %5, align 4
  br label %25

25:                                               ; preds = %37, %24
  %26 = load i32, ptr %5, align 4
  %27 = icmp ult i32 %26, 32
  br i1 %27, label %28, label %40

28:                                               ; preds = %25
  %29 = load ptr, ptr %4, align 8
  %30 = load i32, ptr %6, align 4
  %31 = zext i32 %30 to i64
  %32 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %29, i64 %31
  %33 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %32, i32 0, i32 0
  %34 = load i32, ptr %5, align 4
  %35 = zext i32 %34 to i64
  %36 = getelementptr inbounds [32 x i8], ptr %33, i64 0, i64 %35
  store i8 0, ptr %36, align 1
  br label %37

37:                                               ; preds = %28
  %38 = load i32, ptr %5, align 4
  %39 = add i32 %38, 1
  store i32 %39, ptr %5, align 4
  br label %25, !llvm.loop !24

40:                                               ; preds = %25
  %41 = load ptr, ptr %4, align 8
  %42 = load i32, ptr %6, align 4
  %43 = zext i32 %42 to i64
  %44 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %41, i64 %43
  %45 = getelementptr inbounds %struct.huff_enc_t_bin_val, ptr %44, i32 0, i32 1
  store i32 0, ptr %45, align 4
  br label %46

46:                                               ; preds = %40
  %47 = load i32, ptr %6, align 4
  %48 = add i32 %47, 1
  store i32 %48, ptr %6, align 4
  br label %21, !llvm.loop !25

49:                                               ; preds = %21
  %50 = load ptr, ptr %3, align 8
  %51 = load ptr, ptr %4, align 8
  call void @huff_enc_encode_codes_table(ptr noundef %50, ptr noundef %51, ptr noundef %7)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_enc_main() #0 {
  %1 = alloca ptr, align 8
  %2 = alloca [514 x %struct.huff_enc_s_tree], align 16
  %3 = alloca [257 x %struct.huff_enc_t_bin_val], align 16
  %4 = alloca i8, align 1
  %5 = alloca %struct.huff_enc_t_bin_val, align 8
  %6 = call i32 @huff_enc_end_of_data()
  %7 = icmp ne i32 %6, 0
  br i1 %7, label %26, label %8

8:                                                ; preds = %0
  %9 = getelementptr inbounds [514 x %struct.huff_enc_s_tree], ptr %2, i64 0, i64 0
  %10 = call ptr @huff_enc_build_tree_encoding(ptr noundef %9)
  store ptr %10, ptr %1, align 8
  %11 = load ptr, ptr %1, align 8
  %12 = getelementptr inbounds [257 x %struct.huff_enc_t_bin_val], ptr %3, i64 0, i64 0
  call void @huff_enc_create_codes_table(ptr noundef %11, ptr noundef %12)
  %13 = getelementptr inbounds [257 x %struct.huff_enc_t_bin_val], ptr %3, i64 0, i64 0
  call void @huff_enc_write_header(ptr noundef %13)
  call void @huff_enc_beginning_of_data()
  br label %14

14:                                               ; preds = %18, %8
  %15 = call i32 @huff_enc_end_of_data()
  %16 = icmp ne i32 %15, 0
  %17 = xor i1 %16, true
  br i1 %17, label %18, label %24

18:                                               ; preds = %14
  %19 = call i32 @huff_enc_read_byte()
  %20 = trunc i32 %19 to i8
  store i8 %20, ptr %4, align 1
  %21 = load i8, ptr %4, align 1
  %22 = zext i8 %21 to i64
  %23 = getelementptr inbounds [257 x %struct.huff_enc_t_bin_val], ptr %3, i64 0, i64 %22
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %5, ptr align 4 %23, i64 36, i1 false)
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %5)
  br label %14, !llvm.loop !26

24:                                               ; preds = %14
  %25 = getelementptr inbounds [257 x %struct.huff_enc_t_bin_val], ptr %3, i64 0, i64 256
  call void @huff_enc_write_bin_val(ptr noundef byval(%struct.huff_enc_t_bin_val) align 8 %25)
  call void @huff_enc_fill_encoding()
  br label %26

26:                                               ; preds = %24, %0
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @huff_enc_init()
  call void @huff_enc_main()
  %2 = call i32 @huff_enc_return()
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
!21 = distinct !{!21, !7}
!22 = distinct !{!22, !7}
!23 = distinct !{!23, !7}
!24 = distinct !{!24, !7}
!25 = distinct !{!25, !7}
!26 = distinct !{!26, !7}
