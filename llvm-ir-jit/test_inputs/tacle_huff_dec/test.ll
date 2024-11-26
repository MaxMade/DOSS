; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.t_bin_val = type { [32 x i8], i32, i8 }
%struct.s_tree = type { i32, ptr, ptr }

@huff_dec_byte_nb_to_read = dso_local global i8 0, align 1
@huff_dec_val_to_read = dso_local global i32 0, align 4
@huff_dec_input_pos = internal global i32 0, align 4
@huff_dec_output_pos = internal global i32 0, align 4
@huff_dec_plaintext = internal global ptr @.str, align 8
@huff_dec_output = internal global [1024 x i8] zeroinitializer, align 16
@huff_dec_encoded = internal global [419 x i8] c"\80\00\00\00P\85  \80d\04 ?\EF\FF\F0\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\00\04\07\A7\15\81\E8Ex\84\D9\14\A2\13\A4'\85\FC\8Ai\14\C2\13\81\F0\AC\8A\F8\96\0B\0B\F0\C9D@r5\11*%\C3\80\D4t\C2)b43\0C\84p\F4\03$!4'\87\A4!>\9CW\0En\16W2U\C6c\8E\8C\C2QN\9ET\81\FE\81\F8n\B3\9F\C0\91\85\B8\B8\1C\D2`\92I\0A\E2\15S\98J\0Do\84\C7\CA\DB\F1J\C1\A7i\DE\1F\93\067\1F\81(\E84\99\A0\94\12$\C5-\D8\CAV\1E\1F\B1Z\85\8A\F8\17Q\C3\A0d\D7]2\B9\E1\FB\17\06\E6\E1\E5pGP`\8D\CD\B0\E6U\C4\09\18]Zy\E1LD\98?\19k\8Ce\CC\D6M\1A\C2`\120M\D2\89\01\FD\04\E6\F88\F0\E0o\A3_\0A\0C\DF\07\EA\A7\81($`\87}\F5\FA\02\C6x\7F\00\91\85\D5\A7\87\95\C3C\EBl\09\18W\11f\98%\04\DE\83\BC\90I$\80I\14Q\98\B1\85\F8\1C\A5\83x\7F\F0\F2\B8h}m\81#\1E\04\91A\CAX\09\8Ag,\CDd\A7\18\98\0B\183%B\09\18\1F\AE\CA\D41\98\12`\9B\D0w\92-a08\1C\C2Z\E0\CC\90\E8\B0$`~\BB+S\0Cy\81\D1`\C5#\026\B0\F9\\\D0\CC\91\BC)\AA\B4G\10$`~\BB+S\13\00\91\81d\D1\0F+\877\06\EE\B4\C2Z\11\E5s\15\A8\FB\8C\83\A2\D9\A6]\16\04\8C\1F[\A67\19\CA\C0o\14\AB\CF'\C0", align 16
@.str = private unnamed_addr constant [602 x i8] c"You are doubtless asking \22How can I reduce the data size without losing some informations?\22. It's easy to answer to this question. I'll only take an example. I'm sure you have heard about the morse. This system established in the 19th century use a scheme very close to the huffman one. In the morse you encode the letters to transmit with two kinds of signs. If you encode these two sign possibilities in one bit, the symbol 'e' is transmitted in a single bit and the symbols 'y' and 'z' need four bits. Look at the symbols in the text you are reading, you'll fast understand the compression ratio...\00", align 1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_dec_init() #0 {
  store i32 0, ptr @huff_dec_input_pos, align 4
  store i32 0, ptr @huff_dec_output_pos, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_dec_return() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %2, align 4
  br label %3

3:                                                ; preds = %23, %0
  %4 = load i32, ptr %2, align 4
  %5 = icmp slt i32 %4, 600
  br i1 %5, label %6, label %26

6:                                                ; preds = %3
  %7 = load ptr, ptr @huff_dec_plaintext, align 8
  %8 = load i32, ptr %2, align 4
  %9 = sext i32 %8 to i64
  %10 = getelementptr inbounds i8, ptr %7, i64 %9
  %11 = load i8, ptr %10, align 1
  %12 = sext i8 %11 to i32
  %13 = load i32, ptr %2, align 4
  %14 = sext i32 %13 to i64
  %15 = getelementptr inbounds [1024 x i8], ptr @huff_dec_output, i64 0, i64 %14
  %16 = load i8, ptr %15, align 1
  %17 = sext i8 %16 to i32
  %18 = icmp ne i32 %12, %17
  br i1 %18, label %19, label %22

19:                                               ; preds = %6
  %20 = load i32, ptr %2, align 4
  %21 = add nsw i32 %20, 1
  store i32 %21, ptr %1, align 4
  br label %27

22:                                               ; preds = %6
  br label %23

23:                                               ; preds = %22
  %24 = load i32, ptr %2, align 4
  %25 = add nsw i32 %24, 1
  store i32 %25, ptr %2, align 4
  br label %3, !llvm.loop !6

26:                                               ; preds = %3
  store i32 0, ptr %1, align 4
  br label %27

27:                                               ; preds = %26, %19
  %28 = load i32, ptr %1, align 4
  ret i32 %28
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_dec_end_of_data() #0 {
  %1 = load i32, ptr @huff_dec_input_pos, align 4
  %2 = icmp sge i32 %1, 419
  %3 = zext i1 %2 to i32
  ret i32 %3
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_dec_read_byte() #0 {
  %1 = load i32, ptr @huff_dec_input_pos, align 4
  %2 = add nsw i32 %1, 1
  store i32 %2, ptr @huff_dec_input_pos, align 4
  %3 = sext i32 %1 to i64
  %4 = getelementptr inbounds [419 x i8], ptr @huff_dec_encoded, i64 0, i64 %3
  %5 = load i8, ptr %4, align 1
  %6 = zext i8 %5 to i32
  ret i32 %6
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_dec_write_byte(i8 noundef signext %0) #0 {
  %2 = alloca i8, align 1
  store i8 %0, ptr %2, align 1
  %3 = load i8, ptr %2, align 1
  %4 = load i32, ptr @huff_dec_output_pos, align 4
  %5 = add nsw i32 %4, 1
  store i32 %5, ptr @huff_dec_output_pos, align 4
  %6 = sext i32 %4 to i64
  %7 = getelementptr inbounds [1024 x i8], ptr @huff_dec_output, i64 0, i64 %6
  store i8 %3, ptr %7, align 1
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local zeroext i8 @huff_dec_read_code_1_bit() #0 {
  %1 = alloca i8, align 1
  %2 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %3 = icmp ne i8 %2, 0
  br i1 %3, label %4, label %13

4:                                                ; preds = %0
  %5 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %6 = add i8 %5, -1
  store i8 %6, ptr @huff_dec_byte_nb_to_read, align 1
  %7 = load i32, ptr @huff_dec_val_to_read, align 4
  %8 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %9 = zext i8 %8 to i32
  %10 = lshr i32 %7, %9
  %11 = and i32 %10, 1
  %12 = trunc i32 %11 to i8
  store i8 %12, ptr %1, align 1
  br label %19

13:                                               ; preds = %0
  %14 = call i32 @huff_dec_read_byte()
  store i32 %14, ptr @huff_dec_val_to_read, align 4
  store i8 7, ptr @huff_dec_byte_nb_to_read, align 1
  %15 = load i32, ptr @huff_dec_val_to_read, align 4
  %16 = lshr i32 %15, 7
  %17 = and i32 %16, 1
  %18 = trunc i32 %17 to i8
  store i8 %18, ptr %1, align 1
  br label %19

19:                                               ; preds = %13, %4
  %20 = load i8, ptr %1, align 1
  ret i8 %20
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @huff_dec_read_code_n_bits(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  store i32 0, ptr %3, align 4
  %5 = load i32, ptr %2, align 4
  store i32 %5, ptr %4, align 4
  br label %6

6:                                                ; preds = %65, %1
  %7 = load i32, ptr %4, align 4
  %8 = icmp ne i32 %7, 0
  br i1 %8, label %9, label %66

9:                                                ; preds = %6
  br label %10

10:                                               ; preds = %20, %9
  %11 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %12 = zext i8 %11 to i32
  %13 = icmp slt i32 %12, 9
  br i1 %13, label %14, label %18

14:                                               ; preds = %10
  %15 = call i32 @huff_dec_end_of_data()
  %16 = icmp ne i32 %15, 0
  %17 = xor i1 %16, true
  br label %18

18:                                               ; preds = %14, %10
  %19 = phi i1 [ false, %10 ], [ %17, %14 ]
  br i1 %19, label %20, label %29

20:                                               ; preds = %18
  %21 = load i32, ptr @huff_dec_val_to_read, align 4
  %22 = shl i32 %21, 8
  %23 = call i32 @huff_dec_read_byte()
  %24 = add i32 %22, %23
  store i32 %24, ptr @huff_dec_val_to_read, align 4
  %25 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %26 = zext i8 %25 to i32
  %27 = add nsw i32 %26, 8
  %28 = trunc i32 %27 to i8
  store i8 %28, ptr @huff_dec_byte_nb_to_read, align 1
  br label %10, !llvm.loop !8

29:                                               ; preds = %18
  %30 = load i32, ptr %4, align 4
  %31 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %32 = zext i8 %31 to i32
  %33 = icmp uge i32 %30, %32
  br i1 %33, label %34, label %45

34:                                               ; preds = %29
  %35 = load i32, ptr %3, align 4
  %36 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %37 = zext i8 %36 to i32
  %38 = shl i32 %35, %37
  %39 = load i32, ptr @huff_dec_val_to_read, align 4
  %40 = add i32 %38, %39
  store i32 %40, ptr %3, align 4
  %41 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %42 = zext i8 %41 to i32
  %43 = load i32, ptr %4, align 4
  %44 = sub i32 %43, %42
  store i32 %44, ptr %4, align 4
  store i8 0, ptr @huff_dec_byte_nb_to_read, align 1
  br label %65

45:                                               ; preds = %29
  %46 = load i32, ptr %3, align 4
  %47 = load i32, ptr %4, align 4
  %48 = shl i32 %46, %47
  %49 = load i32, ptr @huff_dec_val_to_read, align 4
  %50 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %51 = zext i8 %50 to i32
  %52 = load i32, ptr %4, align 4
  %53 = sub i32 %51, %52
  %54 = lshr i32 %49, %53
  %55 = load i32, ptr %4, align 4
  %56 = shl i32 1, %55
  %57 = sub nsw i32 %56, 1
  %58 = and i32 %54, %57
  %59 = add i32 %48, %58
  store i32 %59, ptr %3, align 4
  %60 = load i32, ptr %4, align 4
  %61 = load i8, ptr @huff_dec_byte_nb_to_read, align 1
  %62 = zext i8 %61 to i32
  %63 = sub i32 %62, %60
  %64 = trunc i32 %63 to i8
  store i8 %64, ptr @huff_dec_byte_nb_to_read, align 1
  store i32 0, ptr %4, align 4
  br label %65

65:                                               ; preds = %45, %34
  br label %6, !llvm.loop !9

66:                                               ; preds = %6
  %67 = load i32, ptr %3, align 4
  ret i32 %67
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_dec_read_header(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %3, align 4
  br label %6

6:                                                ; preds = %31, %1
  %7 = load i32, ptr %3, align 4
  %8 = icmp ult i32 %7, 257
  br i1 %8, label %9, label %34

9:                                                ; preds = %6
  %10 = load ptr, ptr %2, align 8
  %11 = load i32, ptr %3, align 4
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds %struct.t_bin_val, ptr %10, i64 %12
  %14 = getelementptr inbounds %struct.t_bin_val, ptr %13, i32 0, i32 1
  store i32 0, ptr %14, align 4
  store i32 0, ptr %4, align 4
  br label %15

15:                                               ; preds = %27, %9
  %16 = load i32, ptr %4, align 4
  %17 = icmp ult i32 %16, 32
  br i1 %17, label %18, label %30

18:                                               ; preds = %15
  %19 = load ptr, ptr %2, align 8
  %20 = load i32, ptr %3, align 4
  %21 = zext i32 %20 to i64
  %22 = getelementptr inbounds %struct.t_bin_val, ptr %19, i64 %21
  %23 = getelementptr inbounds %struct.t_bin_val, ptr %22, i32 0, i32 0
  %24 = load i32, ptr %4, align 4
  %25 = zext i32 %24 to i64
  %26 = getelementptr inbounds [32 x i8], ptr %23, i64 0, i64 %25
  store i8 0, ptr %26, align 1
  br label %27

27:                                               ; preds = %18
  %28 = load i32, ptr %4, align 4
  %29 = add i32 %28, 1
  store i32 %29, ptr %4, align 4
  br label %15, !llvm.loop !10

30:                                               ; preds = %15
  br label %31

31:                                               ; preds = %30
  %32 = load i32, ptr %3, align 4
  %33 = add i32 %32, 1
  store i32 %33, ptr %3, align 4
  br label %6, !llvm.loop !11

34:                                               ; preds = %6
  %35 = call zeroext i8 @huff_dec_read_code_1_bit()
  %36 = icmp ne i8 %35, 0
  br i1 %36, label %37, label %52

37:                                               ; preds = %34
  store i32 0, ptr %3, align 4
  br label %38

38:                                               ; preds = %48, %37
  %39 = load i32, ptr %3, align 4
  %40 = icmp ule i32 %39, 255
  br i1 %40, label %41, label %51

41:                                               ; preds = %38
  %42 = call zeroext i8 @huff_dec_read_code_1_bit()
  %43 = load ptr, ptr %2, align 8
  %44 = load i32, ptr %3, align 4
  %45 = zext i32 %44 to i64
  %46 = getelementptr inbounds %struct.t_bin_val, ptr %43, i64 %45
  %47 = getelementptr inbounds %struct.t_bin_val, ptr %46, i32 0, i32 2
  store i8 %42, ptr %47, align 4
  br label %48

48:                                               ; preds = %41
  %49 = load i32, ptr %3, align 4
  %50 = add i32 %49, 1
  store i32 %50, ptr %3, align 4
  br label %38, !llvm.loop !12

51:                                               ; preds = %38
  br label %67

52:                                               ; preds = %34
  %53 = call i32 @huff_dec_read_code_n_bits(i32 noundef 5)
  %54 = add i32 %53, 1
  store i32 %54, ptr %3, align 4
  br label %55

55:                                               ; preds = %58, %52
  %56 = load i32, ptr %3, align 4
  %57 = icmp ne i32 %56, 0
  br i1 %57, label %58, label %66

58:                                               ; preds = %55
  %59 = load ptr, ptr %2, align 8
  %60 = call i32 @huff_dec_read_code_n_bits(i32 noundef 8)
  %61 = zext i32 %60 to i64
  %62 = getelementptr inbounds %struct.t_bin_val, ptr %59, i64 %61
  %63 = getelementptr inbounds %struct.t_bin_val, ptr %62, i32 0, i32 2
  store i8 1, ptr %63, align 4
  %64 = load i32, ptr %3, align 4
  %65 = add i32 %64, -1
  store i32 %65, ptr %3, align 4
  br label %55, !llvm.loop !13

66:                                               ; preds = %55
  br label %67

67:                                               ; preds = %66, %51
  %68 = load ptr, ptr %2, align 8
  %69 = getelementptr inbounds %struct.t_bin_val, ptr %68, i64 256
  %70 = getelementptr inbounds %struct.t_bin_val, ptr %69, i32 0, i32 2
  store i8 1, ptr %70, align 4
  store i32 0, ptr %3, align 4
  br label %71

71:                                               ; preds = %144, %67
  %72 = load i32, ptr %3, align 4
  %73 = icmp ule i32 %72, 256
  br i1 %73, label %74, label %147

74:                                               ; preds = %71
  %75 = load ptr, ptr %2, align 8
  %76 = load i32, ptr %3, align 4
  %77 = zext i32 %76 to i64
  %78 = getelementptr inbounds %struct.t_bin_val, ptr %75, i64 %77
  %79 = getelementptr inbounds %struct.t_bin_val, ptr %78, i32 0, i32 2
  %80 = load i8, ptr %79, align 4
  %81 = icmp ne i8 %80, 0
  br i1 %81, label %82, label %143

82:                                               ; preds = %74
  %83 = call zeroext i8 @huff_dec_read_code_1_bit()
  %84 = icmp ne i8 %83, 0
  br i1 %84, label %85, label %88

85:                                               ; preds = %82
  %86 = call i32 @huff_dec_read_code_n_bits(i32 noundef 8)
  %87 = add i32 %86, 1
  store i32 %87, ptr %4, align 4
  br label %91

88:                                               ; preds = %82
  %89 = call i32 @huff_dec_read_code_n_bits(i32 noundef 5)
  %90 = add i32 %89, 1
  store i32 %90, ptr %4, align 4
  br label %91

91:                                               ; preds = %88, %85
  %92 = load i32, ptr %4, align 4
  %93 = load ptr, ptr %2, align 8
  %94 = load i32, ptr %3, align 4
  %95 = zext i32 %94 to i64
  %96 = getelementptr inbounds %struct.t_bin_val, ptr %93, i64 %95
  %97 = getelementptr inbounds %struct.t_bin_val, ptr %96, i32 0, i32 1
  store i32 %92, ptr %97, align 4
  %98 = load i32, ptr %4, align 4
  %99 = sub i32 %98, 1
  %100 = lshr i32 %99, 3
  store i32 %100, ptr %5, align 4
  %101 = load i32, ptr %4, align 4
  %102 = and i32 %101, 7
  %103 = icmp ne i32 %102, 0
  br i1 %103, label %104, label %123

104:                                              ; preds = %91
  %105 = load i32, ptr %4, align 4
  %106 = and i32 %105, 7
  %107 = call i32 @huff_dec_read_code_n_bits(i32 noundef %106)
  %108 = trunc i32 %107 to i8
  %109 = load ptr, ptr %2, align 8
  %110 = load i32, ptr %3, align 4
  %111 = zext i32 %110 to i64
  %112 = getelementptr inbounds %struct.t_bin_val, ptr %109, i64 %111
  %113 = getelementptr inbounds %struct.t_bin_val, ptr %112, i32 0, i32 0
  %114 = load i32, ptr %5, align 4
  %115 = zext i32 %114 to i64
  %116 = getelementptr inbounds [32 x i8], ptr %113, i64 0, i64 %115
  store i8 %108, ptr %116, align 1
  %117 = load i32, ptr %4, align 4
  %118 = and i32 %117, 7
  %119 = load i32, ptr %4, align 4
  %120 = sub i32 %119, %118
  store i32 %120, ptr %4, align 4
  %121 = load i32, ptr %5, align 4
  %122 = add i32 %121, -1
  store i32 %122, ptr %5, align 4
  br label %123

123:                                              ; preds = %104, %91
  br label %124

124:                                              ; preds = %127, %123
  %125 = load i32, ptr %4, align 4
  %126 = icmp uge i32 %125, 8
  br i1 %126, label %127, label %142

127:                                              ; preds = %124
  %128 = call i32 @huff_dec_read_code_n_bits(i32 noundef 8)
  %129 = trunc i32 %128 to i8
  %130 = load ptr, ptr %2, align 8
  %131 = load i32, ptr %3, align 4
  %132 = zext i32 %131 to i64
  %133 = getelementptr inbounds %struct.t_bin_val, ptr %130, i64 %132
  %134 = getelementptr inbounds %struct.t_bin_val, ptr %133, i32 0, i32 0
  %135 = load i32, ptr %5, align 4
  %136 = zext i32 %135 to i64
  %137 = getelementptr inbounds [32 x i8], ptr %134, i64 0, i64 %136
  store i8 %129, ptr %137, align 1
  %138 = load i32, ptr %4, align 4
  %139 = sub i32 %138, 8
  store i32 %139, ptr %4, align 4
  %140 = load i32, ptr %5, align 4
  %141 = add i32 %140, -1
  store i32 %141, ptr %5, align 4
  br label %124, !llvm.loop !14

142:                                              ; preds = %124
  br label %143

143:                                              ; preds = %142, %74
  br label %144

144:                                              ; preds = %143
  %145 = load i32, ptr %3, align 4
  %146 = add i32 %145, 1
  store i32 %146, ptr %3, align 4
  br label %71, !llvm.loop !15

147:                                              ; preds = %71
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @huff_dec_tree_encoding(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  store i32 0, ptr %7, align 4
  %10 = load ptr, ptr %4, align 8
  %11 = load i32, ptr %7, align 4
  %12 = add i32 %11, 1
  store i32 %12, ptr %7, align 4
  %13 = zext i32 %11 to i64
  %14 = getelementptr inbounds %struct.s_tree, ptr %10, i64 %13
  store ptr %14, ptr %8, align 8
  %15 = load ptr, ptr %8, align 8
  %16 = getelementptr inbounds %struct.s_tree, ptr %15, i32 0, i32 0
  store i32 257, ptr %16, align 8
  %17 = load ptr, ptr %8, align 8
  %18 = getelementptr inbounds %struct.s_tree, ptr %17, i32 0, i32 1
  store ptr null, ptr %18, align 8
  %19 = load ptr, ptr %8, align 8
  %20 = getelementptr inbounds %struct.s_tree, ptr %19, i32 0, i32 2
  store ptr null, ptr %20, align 8
  store i32 0, ptr %5, align 4
  br label %21

21:                                               ; preds = %119, %2
  %22 = load i32, ptr %5, align 4
  %23 = icmp ule i32 %22, 256
  br i1 %23, label %24, label %122

24:                                               ; preds = %21
  %25 = load ptr, ptr %8, align 8
  store ptr %25, ptr %9, align 8
  %26 = load ptr, ptr %3, align 8
  %27 = load i32, ptr %5, align 4
  %28 = zext i32 %27 to i64
  %29 = getelementptr inbounds %struct.t_bin_val, ptr %26, i64 %28
  %30 = getelementptr inbounds %struct.t_bin_val, ptr %29, i32 0, i32 1
  %31 = load i32, ptr %30, align 4
  store i32 %31, ptr %6, align 4
  br label %32

32:                                               ; preds = %115, %24
  %33 = load i32, ptr %6, align 4
  %34 = icmp ne i32 %33, 0
  br i1 %34, label %35, label %118

35:                                               ; preds = %32
  %36 = load ptr, ptr %3, align 8
  %37 = load i32, ptr %5, align 4
  %38 = zext i32 %37 to i64
  %39 = getelementptr inbounds %struct.t_bin_val, ptr %36, i64 %38
  %40 = getelementptr inbounds %struct.t_bin_val, ptr %39, i32 0, i32 0
  %41 = load i32, ptr %6, align 4
  %42 = sub i32 %41, 1
  %43 = lshr i32 %42, 3
  %44 = zext i32 %43 to i64
  %45 = getelementptr inbounds [32 x i8], ptr %40, i64 0, i64 %44
  %46 = load i8, ptr %45, align 1
  %47 = zext i8 %46 to i32
  %48 = load i32, ptr %6, align 4
  %49 = sub i32 %48, 1
  %50 = and i32 %49, 7
  %51 = shl i32 1, %50
  %52 = and i32 %47, %51
  %53 = icmp ne i32 %52, 0
  br i1 %53, label %54, label %79

54:                                               ; preds = %35
  %55 = load ptr, ptr %9, align 8
  %56 = getelementptr inbounds %struct.s_tree, ptr %55, i32 0, i32 1
  %57 = load ptr, ptr %56, align 8
  %58 = icmp eq ptr %57, null
  br i1 %58, label %59, label %74

59:                                               ; preds = %54
  %60 = load ptr, ptr %4, align 8
  %61 = load i32, ptr %7, align 4
  %62 = add i32 %61, 1
  store i32 %62, ptr %7, align 4
  %63 = zext i32 %61 to i64
  %64 = getelementptr inbounds %struct.s_tree, ptr %60, i64 %63
  %65 = load ptr, ptr %9, align 8
  %66 = getelementptr inbounds %struct.s_tree, ptr %65, i32 0, i32 1
  store ptr %64, ptr %66, align 8
  %67 = load ptr, ptr %9, align 8
  %68 = getelementptr inbounds %struct.s_tree, ptr %67, i32 0, i32 1
  %69 = load ptr, ptr %68, align 8
  store ptr %69, ptr %9, align 8
  %70 = load ptr, ptr %9, align 8
  %71 = getelementptr inbounds %struct.s_tree, ptr %70, i32 0, i32 1
  store ptr null, ptr %71, align 8
  %72 = load ptr, ptr %9, align 8
  %73 = getelementptr inbounds %struct.s_tree, ptr %72, i32 0, i32 2
  store ptr null, ptr %73, align 8
  br label %78

74:                                               ; preds = %54
  %75 = load ptr, ptr %9, align 8
  %76 = getelementptr inbounds %struct.s_tree, ptr %75, i32 0, i32 1
  %77 = load ptr, ptr %76, align 8
  store ptr %77, ptr %9, align 8
  br label %78

78:                                               ; preds = %74, %59
  br label %104

79:                                               ; preds = %35
  %80 = load ptr, ptr %9, align 8
  %81 = getelementptr inbounds %struct.s_tree, ptr %80, i32 0, i32 2
  %82 = load ptr, ptr %81, align 8
  %83 = icmp eq ptr %82, null
  br i1 %83, label %84, label %99

84:                                               ; preds = %79
  %85 = load ptr, ptr %4, align 8
  %86 = load i32, ptr %7, align 4
  %87 = add i32 %86, 1
  store i32 %87, ptr %7, align 4
  %88 = zext i32 %86 to i64
  %89 = getelementptr inbounds %struct.s_tree, ptr %85, i64 %88
  %90 = load ptr, ptr %9, align 8
  %91 = getelementptr inbounds %struct.s_tree, ptr %90, i32 0, i32 2
  store ptr %89, ptr %91, align 8
  %92 = load ptr, ptr %9, align 8
  %93 = getelementptr inbounds %struct.s_tree, ptr %92, i32 0, i32 2
  %94 = load ptr, ptr %93, align 8
  store ptr %94, ptr %9, align 8
  %95 = load ptr, ptr %9, align 8
  %96 = getelementptr inbounds %struct.s_tree, ptr %95, i32 0, i32 1
  store ptr null, ptr %96, align 8
  %97 = load ptr, ptr %9, align 8
  %98 = getelementptr inbounds %struct.s_tree, ptr %97, i32 0, i32 2
  store ptr null, ptr %98, align 8
  br label %103

99:                                               ; preds = %79
  %100 = load ptr, ptr %9, align 8
  %101 = getelementptr inbounds %struct.s_tree, ptr %100, i32 0, i32 2
  %102 = load ptr, ptr %101, align 8
  store ptr %102, ptr %9, align 8
  br label %103

103:                                              ; preds = %99, %84
  br label %104

104:                                              ; preds = %103, %78
  %105 = load i32, ptr %6, align 4
  %106 = icmp eq i32 %105, 1
  br i1 %106, label %107, label %111

107:                                              ; preds = %104
  %108 = load i32, ptr %5, align 4
  %109 = load ptr, ptr %9, align 8
  %110 = getelementptr inbounds %struct.s_tree, ptr %109, i32 0, i32 0
  store i32 %108, ptr %110, align 8
  br label %114

111:                                              ; preds = %104
  %112 = load ptr, ptr %9, align 8
  %113 = getelementptr inbounds %struct.s_tree, ptr %112, i32 0, i32 0
  store i32 257, ptr %113, align 8
  br label %114

114:                                              ; preds = %111, %107
  br label %115

115:                                              ; preds = %114
  %116 = load i32, ptr %6, align 4
  %117 = add i32 %116, -1
  store i32 %117, ptr %6, align 4
  br label %32, !llvm.loop !16

118:                                              ; preds = %32
  br label %119

119:                                              ; preds = %118
  %120 = load i32, ptr %5, align 4
  %121 = add i32 %120, 1
  store i32 %121, ptr %5, align 4
  br label %21, !llvm.loop !17

122:                                              ; preds = %21
  %123 = load ptr, ptr %8, align 8
  ret ptr %123
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @huff_dec_main() #0 {
  %1 = alloca [257 x %struct.t_bin_val], align 16
  %2 = alloca [514 x %struct.s_tree], align 16
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = call i32 @huff_dec_end_of_data()
  %6 = icmp ne i32 %5, 0
  br i1 %6, label %48, label %7

7:                                                ; preds = %0
  %8 = getelementptr inbounds [257 x %struct.t_bin_val], ptr %1, i64 0, i64 0
  call void @huff_dec_read_header(ptr noundef %8)
  %9 = getelementptr inbounds [257 x %struct.t_bin_val], ptr %1, i64 0, i64 0
  %10 = getelementptr inbounds [514 x %struct.s_tree], ptr %2, i64 0, i64 0
  %11 = call ptr @huff_dec_tree_encoding(ptr noundef %9, ptr noundef %10)
  store ptr %11, ptr %3, align 8
  br label %12

12:                                               ; preds = %42, %7
  %13 = load ptr, ptr %3, align 8
  store ptr %13, ptr %4, align 8
  br label %14

14:                                               ; preds = %30, %12
  %15 = load ptr, ptr %4, align 8
  %16 = getelementptr inbounds %struct.s_tree, ptr %15, i32 0, i32 0
  %17 = load i32, ptr %16, align 8
  %18 = icmp eq i32 %17, 257
  br i1 %18, label %19, label %31

19:                                               ; preds = %14
  %20 = call zeroext i8 @huff_dec_read_code_1_bit()
  %21 = icmp ne i8 %20, 0
  br i1 %21, label %22, label %26

22:                                               ; preds = %19
  %23 = load ptr, ptr %4, align 8
  %24 = getelementptr inbounds %struct.s_tree, ptr %23, i32 0, i32 1
  %25 = load ptr, ptr %24, align 8
  store ptr %25, ptr %4, align 8
  br label %30

26:                                               ; preds = %19
  %27 = load ptr, ptr %4, align 8
  %28 = getelementptr inbounds %struct.s_tree, ptr %27, i32 0, i32 2
  %29 = load ptr, ptr %28, align 8
  store ptr %29, ptr %4, align 8
  br label %30

30:                                               ; preds = %26, %22
  br label %14, !llvm.loop !18

31:                                               ; preds = %14
  %32 = load ptr, ptr %4, align 8
  %33 = getelementptr inbounds %struct.s_tree, ptr %32, i32 0, i32 0
  %34 = load i32, ptr %33, align 8
  %35 = icmp ule i32 %34, 255
  br i1 %35, label %36, label %41

36:                                               ; preds = %31
  %37 = load ptr, ptr %4, align 8
  %38 = getelementptr inbounds %struct.s_tree, ptr %37, i32 0, i32 0
  %39 = load i32, ptr %38, align 8
  %40 = trunc i32 %39 to i8
  call void @huff_dec_write_byte(i8 noundef signext %40)
  br label %41

41:                                               ; preds = %36, %31
  br label %42

42:                                               ; preds = %41
  %43 = load ptr, ptr %4, align 8
  %44 = getelementptr inbounds %struct.s_tree, ptr %43, i32 0, i32 0
  %45 = load i32, ptr %44, align 8
  %46 = icmp ne i32 %45, 256
  br i1 %46, label %12, label %47, !llvm.loop !19

47:                                               ; preds = %42
  br label %48

48:                                               ; preds = %47, %0
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @huff_dec_init()
  call void @huff_dec_main()
  %2 = call i32 @huff_dec_return()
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
