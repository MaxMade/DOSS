; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.str = private unnamed_addr constant [12 x i8] c"-2147483649\00", align 1
@.str.1 = private unnamed_addr constant [11 x i8] c"2147483648\00", align 1
@.str.2 = private unnamed_addr constant [11 x i8] c"4294967296\00", align 1
@.str.3 = private unnamed_addr constant [2 x i8] c"1\00", align 1
@.str.4 = private unnamed_addr constant [2 x i8] c"0\00", align 1
@.str.5 = private unnamed_addr constant [2 x i8] c"2\00", align 1
@.str.6 = private unnamed_addr constant [3 x i8] c"10\00", align 1
@.str.7 = private unnamed_addr constant [5 x i8] c"1348\00", align 1
@.str.8 = private unnamed_addr constant [2 x i8] c"5\00", align 1
@.str.9 = private unnamed_addr constant [7 x i8] c"134890\00", align 1
@.str.10 = private unnamed_addr constant [3 x i8] c"16\00", align 1
@.str.11 = private unnamed_addr constant [6 x i8] c"-1348\00", align 1
@.str.12 = private unnamed_addr constant [3 x i8] c"-1\00", align 1
@.str.13 = private unnamed_addr constant [3 x i8] c"-6\00", align 1
@.str.14 = private unnamed_addr constant [8 x i8] c"-134890\00", align 1
@.str.15 = private unnamed_addr constant [4 x i8] c"-17\00", align 1
@.str.16 = private unnamed_addr constant [7 x i8] c"345088\00", align 1
@.str.17 = private unnamed_addr constant [11 x i8] c"1105018880\00", align 1
@.str.18 = private unnamed_addr constant [8 x i8] c"-345088\00", align 1
@.str.19 = private unnamed_addr constant [12 x i8] c"-1105018880\00", align 1
@.str.20 = private unnamed_addr constant [4 x i8] c"-10\00", align 1
@.str.21 = private unnamed_addr constant [9 x i8] c"-1000000\00", align 1
@.str.22 = private unnamed_addr constant [8 x i8] c"1000000\00", align 1
@.str.23 = private unnamed_addr constant [6 x i8] c"70000\00", align 1
@.str.24 = private unnamed_addr constant [6 x i8] c"30000\00", align 1
@.str.25 = private unnamed_addr constant [9 x i8] c"11230000\00", align 1
@.str.26 = private unnamed_addr constant [6 x i8] c"40000\00", align 1
@.str.27 = private unnamed_addr constant [7 x i8] c"-33000\00", align 1
@.str.28 = private unnamed_addr constant [7 x i8] c"-30000\00", align 1
@.str.29 = private unnamed_addr constant [10 x i8] c"-11230000\00", align 1
@.str.30 = private unnamed_addr constant [11 x i8] c"4294967295\00", align 1
@.str.31 = private unnamed_addr constant [3 x i8] c"96\00", align 1
@.str.32 = private unnamed_addr constant [5 x i8] c"1380\00", align 1
@.str.33 = private unnamed_addr constant [3 x i8] c"64\00", align 1
@.str.34 = private unnamed_addr constant [11 x i8] c"4294965947\00", align 1
@.str.35 = private unnamed_addr constant [6 x i8] c"-1349\00", align 1
@ammunition_result = dso_local global i32 0, align 4
@ammunition_overflow_bit = dso_local global i32 0, align 4

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_reset_str_bits(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  store i32 0, ptr %5, align 4
  br label %6

6:                                                ; preds = %18, %2
  %7 = load i32, ptr %5, align 4
  %8 = icmp slt i32 %7, 8
  br i1 %8, label %9, label %21

9:                                                ; preds = %6
  %10 = load ptr, ptr %3, align 8
  %11 = load i32, ptr %5, align 4
  %12 = sext i32 %11 to i64
  %13 = getelementptr inbounds i8, ptr %10, i64 %12
  store i8 0, ptr %13, align 1
  %14 = load ptr, ptr %4, align 8
  %15 = load i32, ptr %5, align 4
  %16 = sext i32 %15 to i64
  %17 = getelementptr inbounds i8, ptr %14, i64 %16
  store i8 0, ptr %17, align 1
  br label %18

18:                                               ; preds = %9
  %19 = load i32, ptr %5, align 4
  %20 = add nsw i32 %19, 1
  store i32 %20, ptr %5, align 4
  br label %6, !llvm.loop !6

21:                                               ; preds = %6
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_reset_str_arithm(ptr noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3, ptr noundef %4) #0 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  store ptr %1, ptr %7, align 8
  store ptr %2, ptr %8, align 8
  store ptr %3, ptr %9, align 8
  store ptr %4, ptr %10, align 8
  store i32 0, ptr %11, align 4
  br label %12

12:                                               ; preds = %24, %5
  %13 = load i32, ptr %11, align 4
  %14 = icmp slt i32 %13, 20
  br i1 %14, label %15, label %27

15:                                               ; preds = %12
  %16 = load ptr, ptr %6, align 8
  %17 = load i32, ptr %11, align 4
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds i8, ptr %16, i64 %18
  store i8 0, ptr %19, align 1
  %20 = load ptr, ptr %7, align 8
  %21 = load i32, ptr %11, align 4
  %22 = sext i32 %21 to i64
  %23 = getelementptr inbounds i8, ptr %20, i64 %22
  store i8 0, ptr %23, align 1
  br label %24

24:                                               ; preds = %15
  %25 = load i32, ptr %11, align 4
  %26 = add nsw i32 %25, 1
  store i32 %26, ptr %11, align 4
  br label %12, !llvm.loop !8

27:                                               ; preds = %12
  store i32 0, ptr %11, align 4
  br label %28

28:                                               ; preds = %40, %27
  %29 = load i32, ptr %11, align 4
  %30 = icmp slt i32 %29, 4
  br i1 %30, label %31, label %43

31:                                               ; preds = %28
  %32 = load ptr, ptr %8, align 8
  %33 = load i32, ptr %11, align 4
  %34 = sext i32 %33 to i64
  %35 = getelementptr inbounds i8, ptr %32, i64 %34
  store i8 0, ptr %35, align 1
  %36 = load ptr, ptr %9, align 8
  %37 = load i32, ptr %11, align 4
  %38 = sext i32 %37 to i64
  %39 = getelementptr inbounds i8, ptr %36, i64 %38
  store i8 0, ptr %39, align 1
  br label %40

40:                                               ; preds = %31
  %41 = load i32, ptr %11, align 4
  %42 = add nsw i32 %41, 1
  store i32 %42, ptr %11, align 4
  br label %28, !llvm.loop !9

43:                                               ; preds = %28
  store i32 0, ptr %11, align 4
  br label %44

44:                                               ; preds = %52, %43
  %45 = load i32, ptr %11, align 4
  %46 = icmp slt i32 %45, 6
  br i1 %46, label %47, label %55

47:                                               ; preds = %44
  %48 = load ptr, ptr %10, align 8
  %49 = load i32, ptr %11, align 4
  %50 = sext i32 %49 to i64
  %51 = getelementptr inbounds i8, ptr %48, i64 %50
  store i8 0, ptr %51, align 1
  br label %52

52:                                               ; preds = %47
  %53 = load i32, ptr %11, align 4
  %54 = add nsw i32 %53, 1
  store i32 %54, ptr %11, align 4
  br label %44, !llvm.loop !10

55:                                               ; preds = %44
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_bits_test() #0 {
  %1 = alloca [8 x i8], align 1
  %2 = alloca [8 x i8], align 1
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store i32 0, ptr %3, align 4
  %6 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %7 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %6, ptr noundef %7)
  store i32 0, ptr %4, align 4
  br label %8

8:                                                ; preds = %28, %0
  %9 = load i32, ptr %4, align 4
  %10 = zext i32 %9 to i64
  %11 = icmp ult i64 %10, 64
  br i1 %11, label %12, label %31

12:                                               ; preds = %8
  %13 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %14 = load i32, ptr %4, align 4
  %15 = udiv i32 %14, 8
  %16 = zext i32 %15 to i64
  %17 = getelementptr inbounds i8, ptr %13, i64 %16
  %18 = load i8, ptr %17, align 1
  %19 = sext i8 %18 to i32
  %20 = load i32, ptr %4, align 4
  %21 = urem i32 %20, 8
  %22 = sub i32 7, %21
  %23 = ashr i32 %19, %22
  %24 = and i32 %23, 1
  %25 = icmp ne i32 %24, 0
  br i1 %25, label %26, label %27

26:                                               ; preds = %12
  store i32 1, ptr %3, align 4
  br label %27

27:                                               ; preds = %26, %12
  br label %28

28:                                               ; preds = %27
  %29 = load i32, ptr %4, align 4
  %30 = add i32 %29, 1
  store i32 %30, ptr %4, align 4
  br label %8, !llvm.loop !11

31:                                               ; preds = %8
  store i32 0, ptr %4, align 4
  br label %32

32:                                               ; preds = %106, %31
  %33 = load i32, ptr %4, align 4
  %34 = zext i32 %33 to i64
  %35 = icmp ult i64 %34, 64
  br i1 %35, label %36, label %109

36:                                               ; preds = %32
  %37 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %38 = load i32, ptr %4, align 4
  %39 = udiv i32 %38, 8
  %40 = zext i32 %39 to i64
  %41 = getelementptr inbounds i8, ptr %37, i64 %40
  %42 = load i8, ptr %41, align 1
  %43 = sext i8 %42 to i32
  %44 = load i32, ptr %4, align 4
  %45 = urem i32 %44, 8
  %46 = sub i32 7, %45
  %47 = shl i32 1, %46
  %48 = xor i32 %47, -1
  %49 = and i32 %43, %48
  %50 = load i32, ptr %4, align 4
  %51 = urem i32 %50, 8
  %52 = sub i32 7, %51
  %53 = shl i32 1, %52
  %54 = or i32 %49, %53
  %55 = trunc i32 %54 to i8
  %56 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %57 = load i32, ptr %4, align 4
  %58 = udiv i32 %57, 8
  %59 = zext i32 %58 to i64
  %60 = getelementptr inbounds i8, ptr %56, i64 %59
  store i8 %55, ptr %60, align 1
  store i32 0, ptr %5, align 4
  br label %61

61:                                               ; preds = %102, %36
  %62 = load i32, ptr %5, align 4
  %63 = zext i32 %62 to i64
  %64 = icmp ult i64 %63, 64
  br i1 %64, label %65, label %105

65:                                               ; preds = %61
  %66 = load i32, ptr %5, align 4
  %67 = load i32, ptr %4, align 4
  %68 = icmp ule i32 %66, %67
  br i1 %68, label %69, label %85

69:                                               ; preds = %65
  %70 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %71 = load i32, ptr %5, align 4
  %72 = udiv i32 %71, 8
  %73 = zext i32 %72 to i64
  %74 = getelementptr inbounds i8, ptr %70, i64 %73
  %75 = load i8, ptr %74, align 1
  %76 = sext i8 %75 to i32
  %77 = load i32, ptr %5, align 4
  %78 = urem i32 %77, 8
  %79 = sub i32 7, %78
  %80 = ashr i32 %76, %79
  %81 = and i32 %80, 1
  %82 = icmp eq i32 %81, 0
  br i1 %82, label %83, label %84

83:                                               ; preds = %69
  store i32 1, ptr %3, align 4
  br label %84

84:                                               ; preds = %83, %69
  br label %101

85:                                               ; preds = %65
  %86 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %87 = load i32, ptr %5, align 4
  %88 = udiv i32 %87, 8
  %89 = zext i32 %88 to i64
  %90 = getelementptr inbounds i8, ptr %86, i64 %89
  %91 = load i8, ptr %90, align 1
  %92 = sext i8 %91 to i32
  %93 = load i32, ptr %5, align 4
  %94 = urem i32 %93, 8
  %95 = sub i32 7, %94
  %96 = ashr i32 %92, %95
  %97 = and i32 %96, 1
  %98 = icmp ne i32 %97, 0
  br i1 %98, label %99, label %100

99:                                               ; preds = %85
  store i32 1, ptr %3, align 4
  br label %100

100:                                              ; preds = %99, %85
  br label %101

101:                                              ; preds = %100, %84
  br label %102

102:                                              ; preds = %101
  %103 = load i32, ptr %5, align 4
  %104 = add i32 %103, 1
  store i32 %104, ptr %5, align 4
  br label %61, !llvm.loop !12

105:                                              ; preds = %61
  br label %106

106:                                              ; preds = %105
  %107 = load i32, ptr %4, align 4
  %108 = add i32 %107, 1
  store i32 %108, ptr %4, align 4
  br label %32, !llvm.loop !13

109:                                              ; preds = %32
  %110 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %111 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %110, ptr noundef %111)
  store i32 0, ptr %4, align 4
  br label %112

112:                                              ; preds = %129, %109
  %113 = load i32, ptr %4, align 4
  %114 = zext i32 %113 to i64
  %115 = icmp ult i64 %114, 64
  br i1 %115, label %116, label %132

116:                                              ; preds = %112
  %117 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %118 = load i32, ptr %4, align 4
  %119 = load i32, ptr %4, align 4
  %120 = zext i32 %119 to i64
  %121 = sub i64 64, %120
  %122 = udiv i64 %121, 2
  %123 = add i64 %122, 1
  %124 = trunc i64 %123 to i32
  %125 = call i32 @ammunition_is_zero_bit_string(ptr noundef %117, i32 noundef %118, i32 noundef %124)
  %126 = icmp ne i32 %125, 0
  br i1 %126, label %128, label %127

127:                                              ; preds = %116
  store i32 1, ptr %3, align 4
  br label %128

128:                                              ; preds = %127, %116
  br label %129

129:                                              ; preds = %128
  %130 = load i32, ptr %4, align 4
  %131 = add i32 %130, 1
  store i32 %131, ptr %4, align 4
  br label %112, !llvm.loop !14

132:                                              ; preds = %112
  %133 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %133, i32 noundef 13, i32 noundef 1, i32 noundef 35)
  store i32 0, ptr %4, align 4
  br label %134

134:                                              ; preds = %146, %132
  %135 = load i32, ptr %4, align 4
  %136 = icmp ult i32 %135, 13
  br i1 %136, label %137, label %149

137:                                              ; preds = %134
  %138 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %139 = load i32, ptr %4, align 4
  %140 = load i32, ptr %4, align 4
  %141 = sub i32 13, %140
  %142 = call i32 @ammunition_is_zero_bit_string(ptr noundef %138, i32 noundef %139, i32 noundef %141)
  %143 = icmp ne i32 %142, 0
  br i1 %143, label %145, label %144

144:                                              ; preds = %137
  store i32 1, ptr %3, align 4
  br label %145

145:                                              ; preds = %144, %137
  br label %146

146:                                              ; preds = %145
  %147 = load i32, ptr %4, align 4
  %148 = add i32 %147, 1
  store i32 %148, ptr %4, align 4
  br label %134, !llvm.loop !15

149:                                              ; preds = %134
  store i32 13, ptr %4, align 4
  br label %150

150:                                              ; preds = %162, %149
  %151 = load i32, ptr %4, align 4
  %152 = icmp ult i32 %151, 48
  br i1 %152, label %153, label %165

153:                                              ; preds = %150
  %154 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %155 = load i32, ptr %4, align 4
  %156 = load i32, ptr %4, align 4
  %157 = sub i32 48, %156
  %158 = call i32 @ammunition_is_zero_bit_string(ptr noundef %154, i32 noundef %155, i32 noundef %157)
  %159 = icmp ne i32 %158, 0
  br i1 %159, label %160, label %161

160:                                              ; preds = %153
  store i32 1, ptr %3, align 4
  br label %161

161:                                              ; preds = %160, %153
  br label %162

162:                                              ; preds = %161
  %163 = load i32, ptr %4, align 4
  %164 = add i32 %163, 1
  store i32 %164, ptr %4, align 4
  br label %150, !llvm.loop !16

165:                                              ; preds = %150
  store i32 48, ptr %4, align 4
  br label %166

166:                                              ; preds = %181, %165
  %167 = load i32, ptr %4, align 4
  %168 = zext i32 %167 to i64
  %169 = icmp ult i64 %168, 64
  br i1 %169, label %170, label %184

170:                                              ; preds = %166
  %171 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %172 = load i32, ptr %4, align 4
  %173 = load i32, ptr %4, align 4
  %174 = zext i32 %173 to i64
  %175 = sub i64 64, %174
  %176 = trunc i64 %175 to i32
  %177 = call i32 @ammunition_is_zero_bit_string(ptr noundef %171, i32 noundef %172, i32 noundef %176)
  %178 = icmp ne i32 %177, 0
  br i1 %178, label %180, label %179

179:                                              ; preds = %170
  store i32 1, ptr %3, align 4
  br label %180

180:                                              ; preds = %179, %170
  br label %181

181:                                              ; preds = %180
  %182 = load i32, ptr %4, align 4
  %183 = add i32 %182, 1
  store i32 %183, ptr %4, align 4
  br label %166, !llvm.loop !17

184:                                              ; preds = %166
  %185 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %186 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %185, ptr noundef %186)
  store i32 0, ptr %4, align 4
  br label %187

187:                                              ; preds = %236, %184
  %188 = load i32, ptr %4, align 4
  %189 = load i32, ptr %4, align 4
  %190 = udiv i32 %189, 2
  %191 = add i32 %188, %190
  %192 = add i32 %191, 1
  %193 = zext i32 %192 to i64
  %194 = icmp ult i64 %193, 64
  br i1 %194, label %195, label %239

195:                                              ; preds = %187
  %196 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %197 = load i32, ptr %4, align 4
  %198 = load i32, ptr %4, align 4
  %199 = udiv i32 %198, 2
  %200 = add i32 %199, 1
  call void @ammunition_bit_string_set(ptr noundef %196, i32 noundef %197, i32 noundef 1, i32 noundef %200)
  %201 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %202 = load i32, ptr %4, align 4
  %203 = sub i32 %202, 1
  %204 = call i32 @ammunition_is_zero_bit_string(ptr noundef %201, i32 noundef 0, i32 noundef %203)
  %205 = icmp ne i32 %204, 0
  br i1 %205, label %207, label %206

206:                                              ; preds = %195
  store i32 1, ptr %3, align 4
  br label %207

207:                                              ; preds = %206, %195
  %208 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %209 = load i32, ptr %4, align 4
  %210 = load i32, ptr %4, align 4
  %211 = udiv i32 %210, 2
  %212 = add i32 %211, 1
  %213 = call i32 @ammunition_is_zero_bit_string(ptr noundef %208, i32 noundef %209, i32 noundef %212)
  %214 = icmp ne i32 %213, 0
  br i1 %214, label %215, label %216

215:                                              ; preds = %207
  store i32 1, ptr %3, align 4
  br label %216

216:                                              ; preds = %215, %207
  %217 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %218 = load i32, ptr %4, align 4
  %219 = load i32, ptr %4, align 4
  %220 = udiv i32 %219, 2
  %221 = add i32 %218, %220
  %222 = add i32 %221, 1
  %223 = load i32, ptr %4, align 4
  %224 = load i32, ptr %4, align 4
  %225 = udiv i32 %224, 2
  %226 = add i32 %223, %225
  %227 = add i32 %226, 1
  %228 = zext i32 %227 to i64
  %229 = sub i64 64, %228
  %230 = trunc i64 %229 to i32
  %231 = call i32 @ammunition_is_zero_bit_string(ptr noundef %217, i32 noundef %222, i32 noundef %230)
  %232 = icmp ne i32 %231, 0
  br i1 %232, label %234, label %233

233:                                              ; preds = %216
  store i32 1, ptr %3, align 4
  br label %234

234:                                              ; preds = %233, %216
  %235 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %235, i32 noundef 0, i32 noundef 0, i32 noundef 64)
  br label %236

236:                                              ; preds = %234
  %237 = load i32, ptr %4, align 4
  %238 = add i32 %237, 1
  store i32 %238, ptr %4, align 4
  br label %187, !llvm.loop !18

239:                                              ; preds = %187
  %240 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %241 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %240, ptr noundef %241)
  %242 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %242, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  %243 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %243, i32 noundef 2, i32 noundef 1, i32 noundef 40)
  store i32 0, ptr %4, align 4
  br label %244

244:                                              ; preds = %258, %239
  %245 = load i32, ptr %4, align 4
  %246 = icmp ult i32 %245, 42
  br i1 %246, label %247, label %261

247:                                              ; preds = %244
  %248 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %249 = load i32, ptr %4, align 4
  %250 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %251 = load i32, ptr %4, align 4
  %252 = load i32, ptr %4, align 4
  %253 = sub i32 42, %252
  %254 = call i32 @ammunition_bit_string_comparison(ptr noundef %248, i32 noundef %249, ptr noundef %250, i32 noundef %251, i32 noundef %253)
  %255 = icmp ne i32 %254, 0
  br i1 %255, label %256, label %257

256:                                              ; preds = %247
  store i32 1, ptr %3, align 4
  br label %257

257:                                              ; preds = %256, %247
  br label %258

258:                                              ; preds = %257
  %259 = load i32, ptr %4, align 4
  %260 = add i32 %259, 1
  store i32 %260, ptr %4, align 4
  br label %244, !llvm.loop !19

261:                                              ; preds = %244
  store i32 0, ptr %4, align 4
  br label %262

262:                                              ; preds = %278, %261
  %263 = load i32, ptr %4, align 4
  %264 = icmp ult i32 %263, 43
  br i1 %264, label %265, label %281

265:                                              ; preds = %262
  %266 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %267 = load i32, ptr %4, align 4
  %268 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %269 = load i32, ptr %4, align 4
  %270 = load i32, ptr %4, align 4
  %271 = zext i32 %270 to i64
  %272 = sub i64 64, %271
  %273 = trunc i64 %272 to i32
  %274 = call i32 @ammunition_bit_string_comparison(ptr noundef %266, i32 noundef %267, ptr noundef %268, i32 noundef %269, i32 noundef %273)
  %275 = icmp sle i32 %274, 0
  br i1 %275, label %276, label %277

276:                                              ; preds = %265
  store i32 1, ptr %3, align 4
  br label %277

277:                                              ; preds = %276, %265
  br label %278

278:                                              ; preds = %277
  %279 = load i32, ptr %4, align 4
  %280 = add i32 %279, 1
  store i32 %280, ptr %4, align 4
  br label %262, !llvm.loop !20

281:                                              ; preds = %262
  store i32 0, ptr %4, align 4
  br label %282

282:                                              ; preds = %298, %281
  %283 = load i32, ptr %4, align 4
  %284 = icmp ult i32 %283, 43
  br i1 %284, label %285, label %301

285:                                              ; preds = %282
  %286 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %287 = load i32, ptr %4, align 4
  %288 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %289 = load i32, ptr %4, align 4
  %290 = load i32, ptr %4, align 4
  %291 = zext i32 %290 to i64
  %292 = sub i64 64, %291
  %293 = trunc i64 %292 to i32
  %294 = call i32 @ammunition_bit_string_comparison(ptr noundef %286, i32 noundef %287, ptr noundef %288, i32 noundef %289, i32 noundef %293)
  %295 = icmp sge i32 %294, 0
  br i1 %295, label %296, label %297

296:                                              ; preds = %285
  store i32 1, ptr %3, align 4
  br label %297

297:                                              ; preds = %296, %285
  br label %298

298:                                              ; preds = %297
  %299 = load i32, ptr %4, align 4
  %300 = add i32 %299, 1
  store i32 %300, ptr %4, align 4
  br label %282, !llvm.loop !21

301:                                              ; preds = %282
  %302 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %303 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %302, ptr noundef %303)
  %304 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %304, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  store i32 0, ptr %4, align 4
  br label %305

305:                                              ; preds = %335, %301
  %306 = load i32, ptr %4, align 4
  %307 = add i32 %306, 5
  %308 = zext i32 %307 to i64
  %309 = icmp ult i64 %308, 64
  br i1 %309, label %310, label %338

310:                                              ; preds = %305
  %311 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %312 = load i32, ptr %4, align 4
  %313 = add i32 %312, 5
  %314 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %315 = load i32, ptr %4, align 4
  %316 = load i32, ptr %4, align 4
  %317 = zext i32 %316 to i64
  %318 = sub i64 64, %317
  %319 = sub i64 %318, 5
  %320 = trunc i64 %319 to i32
  call void @ammunition_bit_string_copy(ptr noundef %311, i32 noundef %313, ptr noundef %314, i32 noundef %315, i32 noundef %320)
  %321 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %322 = load i32, ptr %4, align 4
  %323 = add i32 %322, 5
  %324 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %325 = load i32, ptr %4, align 4
  %326 = load i32, ptr %4, align 4
  %327 = zext i32 %326 to i64
  %328 = sub i64 64, %327
  %329 = sub i64 %328, 5
  %330 = trunc i64 %329 to i32
  %331 = call i32 @ammunition_bit_string_comparison(ptr noundef %321, i32 noundef %323, ptr noundef %324, i32 noundef %325, i32 noundef %330)
  %332 = icmp ne i32 %331, 0
  br i1 %332, label %333, label %334

333:                                              ; preds = %310
  store i32 1, ptr %3, align 4
  br label %334

334:                                              ; preds = %333, %310
  br label %335

335:                                              ; preds = %334
  %336 = load i32, ptr %4, align 4
  %337 = add i32 %336, 1
  store i32 %337, ptr %4, align 4
  br label %305, !llvm.loop !22

338:                                              ; preds = %305
  %339 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %340 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %339, ptr noundef %340)
  %341 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %341, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  %342 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %342, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  store i32 0, ptr %4, align 4
  br label %343

343:                                              ; preds = %375, %338
  %344 = load i32, ptr %4, align 4
  %345 = add i32 %344, 5
  %346 = zext i32 %345 to i64
  %347 = icmp ult i64 %346, 64
  br i1 %347, label %348, label %378

348:                                              ; preds = %343
  %349 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %349, i32 noundef 0, i32 noundef 0, i32 noundef 64)
  %350 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %350, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  %351 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %352 = load i32, ptr %4, align 4
  %353 = add i32 %352, 5
  %354 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %355 = load i32, ptr %4, align 4
  %356 = load i32, ptr %4, align 4
  %357 = zext i32 %356 to i64
  %358 = sub i64 64, %357
  %359 = sub i64 %358, 5
  %360 = trunc i64 %359 to i32
  call void @ammunition_bit_string_move(ptr noundef %351, i32 noundef %353, ptr noundef %354, i32 noundef %355, i32 noundef %360)
  %361 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %362 = load i32, ptr %4, align 4
  %363 = add i32 %362, 5
  %364 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %365 = load i32, ptr %4, align 4
  %366 = load i32, ptr %4, align 4
  %367 = zext i32 %366 to i64
  %368 = sub i64 64, %367
  %369 = sub i64 %368, 5
  %370 = trunc i64 %369 to i32
  %371 = call i32 @ammunition_bit_string_comparison(ptr noundef %361, i32 noundef %363, ptr noundef %364, i32 noundef %365, i32 noundef %370)
  %372 = icmp ne i32 %371, 0
  br i1 %372, label %373, label %374

373:                                              ; preds = %348
  store i32 1, ptr %3, align 4
  br label %374

374:                                              ; preds = %373, %348
  br label %375

375:                                              ; preds = %374
  %376 = load i32, ptr %4, align 4
  %377 = add i32 %376, 1
  store i32 %377, ptr %4, align 4
  br label %343, !llvm.loop !23

378:                                              ; preds = %343
  %379 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %380 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_reset_str_bits(ptr noundef %379, ptr noundef %380)
  %381 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %381, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  %382 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %382, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  store i32 0, ptr %4, align 4
  br label %383

383:                                              ; preds = %415, %378
  %384 = load i32, ptr %4, align 4
  %385 = add i32 %384, 5
  %386 = zext i32 %385 to i64
  %387 = icmp ult i64 %386, 64
  br i1 %387, label %388, label %418

388:                                              ; preds = %383
  %389 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %389, i32 noundef 0, i32 noundef 0, i32 noundef 64)
  %390 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  call void @ammunition_bit_string_set(ptr noundef %390, i32 noundef 2, i32 noundef 1, i32 noundef 43)
  %391 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %392 = load i32, ptr %4, align 4
  %393 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %394 = load i32, ptr %4, align 4
  %395 = add i32 %394, 5
  %396 = load i32, ptr %4, align 4
  %397 = zext i32 %396 to i64
  %398 = sub i64 64, %397
  %399 = sub i64 %398, 5
  %400 = trunc i64 %399 to i32
  call void @ammunition_bit_string_move(ptr noundef %391, i32 noundef %392, ptr noundef %393, i32 noundef %395, i32 noundef %400)
  %401 = getelementptr inbounds [8 x i8], ptr %1, i64 0, i64 0
  %402 = load i32, ptr %4, align 4
  %403 = getelementptr inbounds [8 x i8], ptr %2, i64 0, i64 0
  %404 = load i32, ptr %4, align 4
  %405 = add i32 %404, 5
  %406 = load i32, ptr %4, align 4
  %407 = zext i32 %406 to i64
  %408 = sub i64 64, %407
  %409 = sub i64 %408, 5
  %410 = trunc i64 %409 to i32
  %411 = call i32 @ammunition_bit_string_comparison(ptr noundef %401, i32 noundef %402, ptr noundef %403, i32 noundef %405, i32 noundef %410)
  %412 = icmp ne i32 %411, 0
  br i1 %412, label %413, label %414

413:                                              ; preds = %388
  store i32 1, ptr %3, align 4
  br label %414

414:                                              ; preds = %413, %388
  br label %415

415:                                              ; preds = %414
  %416 = load i32, ptr %4, align 4
  %417 = add i32 %416, 1
  store i32 %417, ptr %4, align 4
  br label %383, !llvm.loop !24

418:                                              ; preds = %383
  %419 = load i32, ptr %3, align 4
  ret i32 %419
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_arithm_test() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  %3 = alloca [20 x i8], align 16
  %4 = alloca [20 x i8], align 16
  %5 = alloca [4 x i8], align 1
  %6 = alloca [4 x i8], align 1
  %7 = alloca [6 x i8], align 1
  store i32 0, ptr %1, align 4
  %8 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %9 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str, ptr noundef %8)
  %10 = load i32, ptr @ammunition_overflow_bit, align 4
  %11 = icmp ne i32 %10, 0
  br i1 %11, label %13, label %12

12:                                               ; preds = %0
  store i32 1, ptr %1, align 4
  br label %13

13:                                               ; preds = %12, %0
  %14 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %15 = call i32 @ammunition_sprintf_d(ptr noundef %14, i32 noundef -2147483648)
  %16 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %17 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %18 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %16, ptr noundef %17)
  %19 = load i32, ptr @ammunition_overflow_bit, align 4
  %20 = icmp ne i32 %19, 0
  br i1 %20, label %21, label %22

21:                                               ; preds = %13
  store i32 1, ptr %1, align 4
  br label %22

22:                                               ; preds = %21, %13
  %23 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %24 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %25 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %23, ptr noundef %24)
  %26 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %27 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %28 = call i32 @ammunition_strcmp(ptr noundef %26, ptr noundef %27)
  %29 = icmp ne i32 %28, 0
  br i1 %29, label %30, label %31

30:                                               ; preds = %22
  store i32 1, ptr %1, align 4
  br label %31

31:                                               ; preds = %30, %22
  %32 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %33 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.1, ptr noundef %32)
  %34 = load i32, ptr @ammunition_overflow_bit, align 4
  %35 = icmp ne i32 %34, 0
  br i1 %35, label %37, label %36

36:                                               ; preds = %31
  store i32 1, ptr %1, align 4
  br label %37

37:                                               ; preds = %36, %31
  %38 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %39 = call i32 @ammunition_sprintf_d(ptr noundef %38, i32 noundef 2147483647)
  %40 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %41 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %42 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %40, ptr noundef %41)
  %43 = load i32, ptr @ammunition_overflow_bit, align 4
  %44 = icmp ne i32 %43, 0
  br i1 %44, label %45, label %46

45:                                               ; preds = %37
  store i32 1, ptr %1, align 4
  br label %46

46:                                               ; preds = %45, %37
  %47 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %48 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %49 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %47, ptr noundef %48)
  %50 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %51 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %52 = call i32 @ammunition_strcmp(ptr noundef %50, ptr noundef %51)
  %53 = icmp ne i32 %52, 0
  br i1 %53, label %54, label %55

54:                                               ; preds = %46
  store i32 1, ptr %1, align 4
  br label %55

55:                                               ; preds = %54, %46
  store i32 -2000, ptr %2, align 4
  br label %56

56:                                               ; preds = %79, %55
  %57 = load i32, ptr %2, align 4
  %58 = icmp slt i32 %57, 2000
  br i1 %58, label %59, label %82

59:                                               ; preds = %56
  %60 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %61 = load i32, ptr %2, align 4
  %62 = call i32 @ammunition_sprintf_d(ptr noundef %60, i32 noundef %61)
  %63 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %64 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %65 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %63, ptr noundef %64)
  %66 = load i32, ptr @ammunition_overflow_bit, align 4
  %67 = icmp ne i32 %66, 0
  br i1 %67, label %68, label %69

68:                                               ; preds = %59
  store i32 1, ptr %1, align 4
  br label %69

69:                                               ; preds = %68, %59
  %70 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %71 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %72 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %70, ptr noundef %71)
  %73 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %74 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %75 = call i32 @ammunition_strcmp(ptr noundef %73, ptr noundef %74)
  %76 = icmp ne i32 %75, 0
  br i1 %76, label %77, label %78

77:                                               ; preds = %69
  store i32 1, ptr %1, align 4
  br label %78

78:                                               ; preds = %77, %69
  br label %79

79:                                               ; preds = %78
  %80 = load i32, ptr %2, align 4
  %81 = add nsw i32 %80, 1
  store i32 %81, ptr %2, align 4
  br label %56, !llvm.loop !25

82:                                               ; preds = %56
  %83 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %84 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %85 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %86 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %87 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %83, ptr noundef %84, ptr noundef %85, ptr noundef %86, ptr noundef %87)
  %88 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %89 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.2, ptr noundef %88)
  %90 = load i32, ptr @ammunition_overflow_bit, align 4
  %91 = icmp ne i32 %90, 0
  br i1 %91, label %93, label %92

92:                                               ; preds = %82
  store i32 1, ptr %1, align 4
  br label %93

93:                                               ; preds = %92, %82
  %94 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %95 = call i32 @ammunition_sprintf_u(ptr noundef %94, i32 noundef -1)
  %96 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %97 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %98 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %96, ptr noundef %97)
  %99 = load i32, ptr @ammunition_overflow_bit, align 4
  %100 = icmp ne i32 %99, 0
  br i1 %100, label %101, label %102

101:                                              ; preds = %93
  store i32 1, ptr %1, align 4
  br label %102

102:                                              ; preds = %101, %93
  %103 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %104 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %105 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %103, ptr noundef %104)
  %106 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %107 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %108 = call i32 @ammunition_strcmp(ptr noundef %106, ptr noundef %107)
  %109 = icmp ne i32 %108, 0
  br i1 %109, label %110, label %111

110:                                              ; preds = %102
  store i32 1, ptr %1, align 4
  br label %111

111:                                              ; preds = %110, %102
  store i32 0, ptr %2, align 4
  br label %112

112:                                              ; preds = %135, %111
  %113 = load i32, ptr %2, align 4
  %114 = icmp slt i32 %113, 4000
  br i1 %114, label %115, label %138

115:                                              ; preds = %112
  %116 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %117 = load i32, ptr %2, align 4
  %118 = call i32 @ammunition_sprintf_u(ptr noundef %116, i32 noundef %117)
  %119 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %120 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %121 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %119, ptr noundef %120)
  %122 = load i32, ptr @ammunition_overflow_bit, align 4
  %123 = icmp ne i32 %122, 0
  br i1 %123, label %124, label %125

124:                                              ; preds = %115
  store i32 1, ptr %1, align 4
  br label %125

125:                                              ; preds = %124, %115
  %126 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %127 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %128 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %126, ptr noundef %127)
  %129 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %130 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %131 = call i32 @ammunition_strcmp(ptr noundef %129, ptr noundef %130)
  %132 = icmp ne i32 %131, 0
  br i1 %132, label %133, label %134

133:                                              ; preds = %125
  store i32 1, ptr %1, align 4
  br label %134

134:                                              ; preds = %133, %125
  br label %135

135:                                              ; preds = %134
  %136 = load i32, ptr %2, align 4
  %137 = add nsw i32 %136, 1
  store i32 %137, ptr %2, align 4
  br label %112, !llvm.loop !26

138:                                              ; preds = %112
  %139 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %140 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %141 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %142 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %143 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %139, ptr noundef %140, ptr noundef %141, ptr noundef %142, ptr noundef %143)
  %144 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %145 = call i32 @ammunition_sprintf_d(ptr noundef %144, i32 noundef 2147483647)
  %146 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %147 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %148 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %146, ptr noundef %147)
  %149 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %150 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.3, ptr noundef %149)
  %151 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %152 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %153 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_add_integer(i32 noundef 4, ptr noundef %151, ptr noundef %152, ptr noundef %153)
  %154 = load i32, ptr @ammunition_overflow_bit, align 4
  %155 = icmp ne i32 %154, 0
  br i1 %155, label %157, label %156

156:                                              ; preds = %138
  store i32 1, ptr %1, align 4
  br label %157

157:                                              ; preds = %156, %138
  %158 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %159 = call i32 @ammunition_sprintf_d(ptr noundef %158, i32 noundef 2147483643)
  %160 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %161 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %162 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %160, ptr noundef %161)
  %163 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %164 = call i32 @ammunition_sprintf_d(ptr noundef %163, i32 noundef 4)
  %165 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %166 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %167 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %165, ptr noundef %166)
  %168 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %169 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %170 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_add_integer(i32 noundef 4, ptr noundef %168, ptr noundef %169, ptr noundef %170)
  %171 = load i32, ptr @ammunition_overflow_bit, align 4
  %172 = icmp ne i32 %171, 0
  br i1 %172, label %173, label %174

173:                                              ; preds = %157
  store i32 1, ptr %1, align 4
  br label %174

174:                                              ; preds = %173, %157
  %175 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %176 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %177 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %175, ptr noundef %176)
  %178 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %179 = call i32 @ammunition_sprintf_d(ptr noundef %178, i32 noundef 2147483647)
  %180 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %181 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %182 = call i32 @ammunition_strcmp(ptr noundef %180, ptr noundef %181)
  %183 = icmp ne i32 %182, 0
  br i1 %183, label %184, label %185

184:                                              ; preds = %174
  store i32 1, ptr %1, align 4
  br label %185

185:                                              ; preds = %184, %174
  store i32 -2000, ptr %2, align 4
  br label %186

186:                                              ; preds = %222, %185
  %187 = load i32, ptr %2, align 4
  %188 = icmp slt i32 %187, 2000
  br i1 %188, label %189, label %225

189:                                              ; preds = %186
  %190 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %191 = load i32, ptr %2, align 4
  %192 = call i32 @ammunition_sprintf_d(ptr noundef %190, i32 noundef %191)
  %193 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %194 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %195 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %193, ptr noundef %194)
  %196 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %197 = load i32, ptr %2, align 4
  %198 = add nsw i32 %197, 1
  %199 = call i32 @ammunition_sprintf_d(ptr noundef %196, i32 noundef %198)
  %200 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %201 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %202 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %200, ptr noundef %201)
  %203 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %204 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %205 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_add_integer(i32 noundef 4, ptr noundef %203, ptr noundef %204, ptr noundef %205)
  %206 = load i32, ptr @ammunition_overflow_bit, align 4
  %207 = icmp ne i32 %206, 0
  br i1 %207, label %208, label %209

208:                                              ; preds = %189
  store i32 1, ptr %1, align 4
  br label %209

209:                                              ; preds = %208, %189
  %210 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %211 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %212 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %210, ptr noundef %211)
  %213 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %214 = call i32 @ammunition_atoi(ptr noundef %213)
  %215 = load i32, ptr %2, align 4
  %216 = load i32, ptr %2, align 4
  %217 = add nsw i32 %215, %216
  %218 = add nsw i32 %217, 1
  %219 = icmp ne i32 %214, %218
  br i1 %219, label %220, label %221

220:                                              ; preds = %209
  store i32 1, ptr %1, align 4
  br label %221

221:                                              ; preds = %220, %209
  br label %222

222:                                              ; preds = %221
  %223 = load i32, ptr %2, align 4
  %224 = add nsw i32 %223, 1
  store i32 %224, ptr %2, align 4
  br label %186, !llvm.loop !27

225:                                              ; preds = %186
  %226 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %227 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %228 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %229 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %230 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %226, ptr noundef %227, ptr noundef %228, ptr noundef %229, ptr noundef %230)
  %231 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %232 = call i32 @ammunition_sprintf_u(ptr noundef %231, i32 noundef -1)
  %233 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %234 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %235 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %233, ptr noundef %234)
  %236 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %237 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.3, ptr noundef %236)
  %238 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %239 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %240 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_add_unsigned_integer(i32 noundef 4, ptr noundef %238, ptr noundef %239, ptr noundef %240)
  %241 = load i32, ptr @ammunition_overflow_bit, align 4
  %242 = icmp ne i32 %241, 0
  br i1 %242, label %244, label %243

243:                                              ; preds = %225
  store i32 1, ptr %1, align 4
  br label %244

244:                                              ; preds = %243, %225
  %245 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %246 = call i32 @ammunition_sprintf_u(ptr noundef %245, i32 noundef -5)
  %247 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %248 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %249 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %247, ptr noundef %248)
  %250 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %251 = call i32 @ammunition_sprintf_u(ptr noundef %250, i32 noundef 4)
  %252 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %253 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %254 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %252, ptr noundef %253)
  %255 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %256 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %257 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_add_unsigned_integer(i32 noundef 4, ptr noundef %255, ptr noundef %256, ptr noundef %257)
  %258 = load i32, ptr @ammunition_overflow_bit, align 4
  %259 = icmp ne i32 %258, 0
  br i1 %259, label %260, label %261

260:                                              ; preds = %244
  store i32 1, ptr %1, align 4
  br label %261

261:                                              ; preds = %260, %244
  %262 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %263 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %264 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %262, ptr noundef %263)
  %265 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %266 = call i32 @ammunition_sprintf_u(ptr noundef %265, i32 noundef -1)
  %267 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %268 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %269 = call i32 @ammunition_strcmp(ptr noundef %267, ptr noundef %268)
  %270 = icmp ne i32 %269, 0
  br i1 %270, label %271, label %272

271:                                              ; preds = %261
  store i32 1, ptr %1, align 4
  br label %272

272:                                              ; preds = %271, %261
  store i32 0, ptr %2, align 4
  br label %273

273:                                              ; preds = %309, %272
  %274 = load i32, ptr %2, align 4
  %275 = icmp slt i32 %274, 4000
  br i1 %275, label %276, label %312

276:                                              ; preds = %273
  %277 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %278 = load i32, ptr %2, align 4
  %279 = call i32 @ammunition_sprintf_u(ptr noundef %277, i32 noundef %278)
  %280 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %281 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %282 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %280, ptr noundef %281)
  %283 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %284 = load i32, ptr %2, align 4
  %285 = add nsw i32 %284, 1
  %286 = call i32 @ammunition_sprintf_u(ptr noundef %283, i32 noundef %285)
  %287 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %288 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %289 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %287, ptr noundef %288)
  %290 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %291 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %292 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_add_unsigned_integer(i32 noundef 4, ptr noundef %290, ptr noundef %291, ptr noundef %292)
  %293 = load i32, ptr @ammunition_overflow_bit, align 4
  %294 = icmp ne i32 %293, 0
  br i1 %294, label %295, label %296

295:                                              ; preds = %276
  store i32 1, ptr %1, align 4
  br label %296

296:                                              ; preds = %295, %276
  %297 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %298 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %299 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %297, ptr noundef %298)
  %300 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %301 = call i32 @ammunition_atoi(ptr noundef %300)
  %302 = load i32, ptr %2, align 4
  %303 = load i32, ptr %2, align 4
  %304 = add nsw i32 %302, %303
  %305 = add nsw i32 %304, 1
  %306 = icmp ne i32 %301, %305
  br i1 %306, label %307, label %308

307:                                              ; preds = %296
  store i32 1, ptr %1, align 4
  br label %308

308:                                              ; preds = %307, %296
  br label %309

309:                                              ; preds = %308
  %310 = load i32, ptr %2, align 4
  %311 = add nsw i32 %310, 1
  store i32 %311, ptr %2, align 4
  br label %273, !llvm.loop !28

312:                                              ; preds = %273
  %313 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %314 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %315 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %316 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %317 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %313, ptr noundef %314, ptr noundef %315, ptr noundef %316, ptr noundef %317)
  %318 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %319 = call i32 @ammunition_sprintf_d(ptr noundef %318, i32 noundef -2147483648)
  %320 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %321 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %322 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %320, ptr noundef %321)
  %323 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %324 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.3, ptr noundef %323)
  %325 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %326 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %327 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_subtract_integer(i32 noundef 4, ptr noundef %325, ptr noundef %326, ptr noundef %327)
  %328 = load i32, ptr @ammunition_overflow_bit, align 4
  %329 = icmp ne i32 %328, 0
  br i1 %329, label %331, label %330

330:                                              ; preds = %312
  store i32 1, ptr %1, align 4
  br label %331

331:                                              ; preds = %330, %312
  %332 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %333 = call i32 @ammunition_sprintf_d(ptr noundef %332, i32 noundef -2147483644)
  %334 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %335 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %336 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %334, ptr noundef %335)
  %337 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %338 = call i32 @ammunition_sprintf_d(ptr noundef %337, i32 noundef 4)
  %339 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %340 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %341 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %339, ptr noundef %340)
  %342 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %343 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %344 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_subtract_integer(i32 noundef 4, ptr noundef %342, ptr noundef %343, ptr noundef %344)
  %345 = load i32, ptr @ammunition_overflow_bit, align 4
  %346 = icmp ne i32 %345, 0
  br i1 %346, label %347, label %348

347:                                              ; preds = %331
  store i32 1, ptr %1, align 4
  br label %348

348:                                              ; preds = %347, %331
  %349 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %350 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %351 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %349, ptr noundef %350)
  %352 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %353 = call i32 @ammunition_sprintf_d(ptr noundef %352, i32 noundef -2147483648)
  %354 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %355 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %356 = call i32 @ammunition_strcmp(ptr noundef %354, ptr noundef %355)
  %357 = icmp ne i32 %356, 0
  br i1 %357, label %358, label %359

358:                                              ; preds = %348
  store i32 1, ptr %1, align 4
  br label %359

359:                                              ; preds = %358, %348
  store i32 -2000, ptr %2, align 4
  br label %360

360:                                              ; preds = %396, %359
  %361 = load i32, ptr %2, align 4
  %362 = icmp slt i32 %361, 2000
  br i1 %362, label %363, label %399

363:                                              ; preds = %360
  %364 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %365 = load i32, ptr %2, align 4
  %366 = call i32 @ammunition_sprintf_d(ptr noundef %364, i32 noundef %365)
  %367 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %368 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %369 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %367, ptr noundef %368)
  %370 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %371 = load i32, ptr %2, align 4
  %372 = sub nsw i32 10, %371
  %373 = call i32 @ammunition_sprintf_d(ptr noundef %370, i32 noundef %372)
  %374 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %375 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %376 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %374, ptr noundef %375)
  %377 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %378 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %379 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_subtract_integer(i32 noundef 4, ptr noundef %377, ptr noundef %378, ptr noundef %379)
  %380 = load i32, ptr @ammunition_overflow_bit, align 4
  %381 = icmp ne i32 %380, 0
  br i1 %381, label %382, label %383

382:                                              ; preds = %363
  store i32 1, ptr %1, align 4
  br label %383

383:                                              ; preds = %382, %363
  %384 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %385 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %386 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %384, ptr noundef %385)
  %387 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %388 = call i32 @ammunition_atoi(ptr noundef %387)
  %389 = load i32, ptr %2, align 4
  %390 = load i32, ptr %2, align 4
  %391 = add nsw i32 %389, %390
  %392 = sub nsw i32 %391, 10
  %393 = icmp ne i32 %388, %392
  br i1 %393, label %394, label %395

394:                                              ; preds = %383
  store i32 1, ptr %1, align 4
  br label %395

395:                                              ; preds = %394, %383
  br label %396

396:                                              ; preds = %395
  %397 = load i32, ptr %2, align 4
  %398 = add nsw i32 %397, 1
  store i32 %398, ptr %2, align 4
  br label %360, !llvm.loop !29

399:                                              ; preds = %360
  %400 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %401 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %402 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %403 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %404 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %400, ptr noundef %401, ptr noundef %402, ptr noundef %403, ptr noundef %404)
  %405 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %406 = call i32 @ammunition_sprintf_u(ptr noundef %405, i32 noundef -3)
  %407 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %408 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %409 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %407, ptr noundef %408)
  %410 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %411 = call i32 @ammunition_sprintf_u(ptr noundef %410, i32 noundef -2)
  %412 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %413 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %414 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %412, ptr noundef %413)
  %415 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %416 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %417 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_subtract_unsigned_integer(i32 noundef 4, ptr noundef %415, ptr noundef %416, ptr noundef %417)
  %418 = load i32, ptr @ammunition_overflow_bit, align 4
  %419 = icmp ne i32 %418, 0
  br i1 %419, label %421, label %420

420:                                              ; preds = %399
  store i32 1, ptr %1, align 4
  br label %421

421:                                              ; preds = %420, %399
  %422 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %423 = call i32 @ammunition_sprintf_u(ptr noundef %422, i32 noundef -1)
  %424 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %425 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %426 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %424, ptr noundef %425)
  %427 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %428 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %429 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_subtract_unsigned_integer(i32 noundef 4, ptr noundef %427, ptr noundef %428, ptr noundef %429)
  %430 = load i32, ptr @ammunition_overflow_bit, align 4
  %431 = icmp ne i32 %430, 0
  br i1 %431, label %432, label %433

432:                                              ; preds = %421
  store i32 1, ptr %1, align 4
  br label %433

433:                                              ; preds = %432, %421
  %434 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %435 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %436 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %434, ptr noundef %435)
  %437 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %438 = call i32 @ammunition_strcmp(ptr noundef %437, ptr noundef @.str.4)
  %439 = icmp ne i32 %438, 0
  br i1 %439, label %440, label %441

440:                                              ; preds = %433
  store i32 1, ptr %1, align 4
  br label %441

441:                                              ; preds = %440, %433
  store i32 0, ptr %2, align 4
  br label %442

442:                                              ; preds = %478, %441
  %443 = load i32, ptr %2, align 4
  %444 = icmp slt i32 %443, 4000
  br i1 %444, label %445, label %481

445:                                              ; preds = %442
  %446 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %447 = load i32, ptr %2, align 4
  %448 = call i32 @ammunition_sprintf_u(ptr noundef %446, i32 noundef %447)
  %449 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %450 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %451 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %449, ptr noundef %450)
  %452 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %453 = load i32, ptr %2, align 4
  %454 = sdiv i32 %453, 2
  %455 = call i32 @ammunition_sprintf_u(ptr noundef %452, i32 noundef %454)
  %456 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %457 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %458 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %456, ptr noundef %457)
  %459 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %460 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %461 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_subtract_unsigned_integer(i32 noundef 4, ptr noundef %459, ptr noundef %460, ptr noundef %461)
  %462 = load i32, ptr @ammunition_overflow_bit, align 4
  %463 = icmp ne i32 %462, 0
  br i1 %463, label %464, label %465

464:                                              ; preds = %445
  store i32 1, ptr %1, align 4
  br label %465

465:                                              ; preds = %464, %445
  %466 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %467 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %468 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %466, ptr noundef %467)
  %469 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %470 = call i32 @ammunition_atoi(ptr noundef %469)
  %471 = load i32, ptr %2, align 4
  %472 = load i32, ptr %2, align 4
  %473 = sdiv i32 %472, 2
  %474 = sub nsw i32 %471, %473
  %475 = icmp ne i32 %470, %474
  br i1 %475, label %476, label %477

476:                                              ; preds = %465
  store i32 1, ptr %1, align 4
  br label %477

477:                                              ; preds = %476, %465
  br label %478

478:                                              ; preds = %477
  %479 = load i32, ptr %2, align 4
  %480 = add nsw i32 %479, 1
  store i32 %480, ptr %2, align 4
  br label %442, !llvm.loop !30

481:                                              ; preds = %442
  %482 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %483 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %484 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %485 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %486 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %482, ptr noundef %483, ptr noundef %484, ptr noundef %485, ptr noundef %486)
  %487 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %488 = call i32 @ammunition_sprintf_d(ptr noundef %487, i32 noundef 1073741824)
  %489 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %490 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %491 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %489, ptr noundef %490)
  %492 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %493 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.5, ptr noundef %492)
  %494 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %495 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %496 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_integer(i32 noundef 4, ptr noundef %494, ptr noundef %495, ptr noundef %496)
  %497 = load i32, ptr @ammunition_overflow_bit, align 4
  %498 = icmp ne i32 %497, 0
  br i1 %498, label %500, label %499

499:                                              ; preds = %481
  store i32 1, ptr %1, align 4
  br label %500

500:                                              ; preds = %499, %481
  %501 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %502 = call i32 @ammunition_sprintf_d(ptr noundef %501, i32 noundef -1073741825)
  %503 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %504 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %505 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %503, ptr noundef %504)
  %506 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %507 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.5, ptr noundef %506)
  %508 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %509 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %510 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_integer(i32 noundef 4, ptr noundef %508, ptr noundef %509, ptr noundef %510)
  %511 = load i32, ptr @ammunition_overflow_bit, align 4
  %512 = icmp ne i32 %511, 0
  br i1 %512, label %514, label %513

513:                                              ; preds = %500
  store i32 1, ptr %1, align 4
  br label %514

514:                                              ; preds = %513, %500
  %515 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %516 = call i32 @ammunition_sprintf_d(ptr noundef %515, i32 noundef 715827882)
  %517 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %518 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %519 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %517, ptr noundef %518)
  %520 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %521 = call i32 @ammunition_sprintf_d(ptr noundef %520, i32 noundef 3)
  %522 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %523 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %524 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %522, ptr noundef %523)
  %525 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %526 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %527 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_integer(i32 noundef 4, ptr noundef %525, ptr noundef %526, ptr noundef %527)
  %528 = load i32, ptr @ammunition_overflow_bit, align 4
  %529 = icmp ne i32 %528, 0
  br i1 %529, label %530, label %531

530:                                              ; preds = %514
  store i32 1, ptr %1, align 4
  br label %531

531:                                              ; preds = %530, %514
  %532 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %533 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %534 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %532, ptr noundef %533)
  %535 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %536 = call i32 @ammunition_sprintf_d(ptr noundef %535, i32 noundef 2147483646)
  %537 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %538 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %539 = call i32 @ammunition_strcmp(ptr noundef %537, ptr noundef %538)
  %540 = icmp ne i32 %539, 0
  br i1 %540, label %541, label %542

541:                                              ; preds = %531
  store i32 1, ptr %1, align 4
  br label %542

542:                                              ; preds = %541, %531
  %543 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %544 = call i32 @ammunition_sprintf_d(ptr noundef %543, i32 noundef -1073741824)
  %545 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %546 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %547 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %545, ptr noundef %546)
  %548 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %549 = call i32 @ammunition_sprintf_d(ptr noundef %548, i32 noundef 2)
  %550 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %551 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %552 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %550, ptr noundef %551)
  %553 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %554 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %555 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_integer(i32 noundef 4, ptr noundef %553, ptr noundef %554, ptr noundef %555)
  %556 = load i32, ptr @ammunition_overflow_bit, align 4
  %557 = icmp ne i32 %556, 0
  br i1 %557, label %558, label %559

558:                                              ; preds = %542
  store i32 1, ptr %1, align 4
  br label %559

559:                                              ; preds = %558, %542
  %560 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %561 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %562 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %560, ptr noundef %561)
  %563 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %564 = call i32 @ammunition_sprintf_d(ptr noundef %563, i32 noundef -2147483648)
  %565 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %566 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %567 = call i32 @ammunition_strcmp(ptr noundef %565, ptr noundef %566)
  %568 = icmp ne i32 %567, 0
  br i1 %568, label %569, label %570

569:                                              ; preds = %559
  store i32 1, ptr %1, align 4
  br label %570

570:                                              ; preds = %569, %559
  store i32 -2000, ptr %2, align 4
  br label %571

571:                                              ; preds = %607, %570
  %572 = load i32, ptr %2, align 4
  %573 = icmp slt i32 %572, 2000
  br i1 %573, label %574, label %610

574:                                              ; preds = %571
  %575 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %576 = load i32, ptr %2, align 4
  %577 = call i32 @ammunition_sprintf_d(ptr noundef %575, i32 noundef %576)
  %578 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %579 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %580 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %578, ptr noundef %579)
  %581 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %582 = load i32, ptr %2, align 4
  %583 = add nsw i32 %582, 1000
  %584 = call i32 @ammunition_sprintf_d(ptr noundef %581, i32 noundef %583)
  %585 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %586 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %587 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %585, ptr noundef %586)
  %588 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %589 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %590 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_integer(i32 noundef 4, ptr noundef %588, ptr noundef %589, ptr noundef %590)
  %591 = load i32, ptr @ammunition_overflow_bit, align 4
  %592 = icmp ne i32 %591, 0
  br i1 %592, label %593, label %594

593:                                              ; preds = %574
  store i32 1, ptr %1, align 4
  br label %594

594:                                              ; preds = %593, %574
  %595 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %596 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %597 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %595, ptr noundef %596)
  %598 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %599 = call i32 @ammunition_atoi(ptr noundef %598)
  %600 = load i32, ptr %2, align 4
  %601 = load i32, ptr %2, align 4
  %602 = add nsw i32 %601, 1000
  %603 = mul nsw i32 %600, %602
  %604 = icmp ne i32 %599, %603
  br i1 %604, label %605, label %606

605:                                              ; preds = %594
  store i32 1, ptr %1, align 4
  br label %606

606:                                              ; preds = %605, %594
  br label %607

607:                                              ; preds = %606
  %608 = load i32, ptr %2, align 4
  %609 = add nsw i32 %608, 1
  store i32 %609, ptr %2, align 4
  br label %571, !llvm.loop !31

610:                                              ; preds = %571
  %611 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %612 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %613 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %614 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %615 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %611, ptr noundef %612, ptr noundef %613, ptr noundef %614, ptr noundef %615)
  %616 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %617 = call i32 @ammunition_sprintf_u(ptr noundef %616, i32 noundef 858993460)
  %618 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %619 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %620 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %618, ptr noundef %619)
  %621 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %622 = call i32 @ammunition_sprintf_u(ptr noundef %621, i32 noundef 5)
  %623 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %624 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %625 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %623, ptr noundef %624)
  %626 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %627 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %628 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_unsigned_integer(i32 noundef 4, ptr noundef %626, ptr noundef %627, ptr noundef %628)
  %629 = load i32, ptr @ammunition_overflow_bit, align 4
  %630 = icmp ne i32 %629, 0
  br i1 %630, label %632, label %631

631:                                              ; preds = %610
  store i32 1, ptr %1, align 4
  br label %632

632:                                              ; preds = %631, %610
  %633 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %634 = call i32 @ammunition_sprintf_u(ptr noundef %633, i32 noundef 2147483647)
  %635 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %636 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %637 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %635, ptr noundef %636)
  %638 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %639 = call i32 @ammunition_sprintf_u(ptr noundef %638, i32 noundef 2)
  %640 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %641 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %642 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %640, ptr noundef %641)
  %643 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %644 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %645 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_unsigned_integer(i32 noundef 4, ptr noundef %643, ptr noundef %644, ptr noundef %645)
  %646 = load i32, ptr @ammunition_overflow_bit, align 4
  %647 = icmp ne i32 %646, 0
  br i1 %647, label %648, label %649

648:                                              ; preds = %632
  store i32 1, ptr %1, align 4
  br label %649

649:                                              ; preds = %648, %632
  %650 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %651 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %652 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %650, ptr noundef %651)
  %653 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %654 = call i32 @ammunition_sprintf_u(ptr noundef %653, i32 noundef -2)
  %655 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %656 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %657 = call i32 @ammunition_strcmp(ptr noundef %655, ptr noundef %656)
  %658 = icmp ne i32 %657, 0
  br i1 %658, label %659, label %660

659:                                              ; preds = %649
  store i32 1, ptr %1, align 4
  br label %660

660:                                              ; preds = %659, %649
  store i32 0, ptr %2, align 4
  br label %661

661:                                              ; preds = %697, %660
  %662 = load i32, ptr %2, align 4
  %663 = icmp slt i32 %662, 4000
  br i1 %663, label %664, label %700

664:                                              ; preds = %661
  %665 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %666 = load i32, ptr %2, align 4
  %667 = call i32 @ammunition_sprintf_u(ptr noundef %665, i32 noundef %666)
  %668 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %669 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %670 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %668, ptr noundef %669)
  %671 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %672 = load i32, ptr %2, align 4
  %673 = sdiv i32 %672, 2
  %674 = call i32 @ammunition_sprintf_u(ptr noundef %671, i32 noundef %673)
  %675 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %676 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %677 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %675, ptr noundef %676)
  %678 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %679 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %680 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_multiply_unsigned_integer(i32 noundef 4, ptr noundef %678, ptr noundef %679, ptr noundef %680)
  %681 = load i32, ptr @ammunition_overflow_bit, align 4
  %682 = icmp ne i32 %681, 0
  br i1 %682, label %683, label %684

683:                                              ; preds = %664
  store i32 1, ptr %1, align 4
  br label %684

684:                                              ; preds = %683, %664
  %685 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %686 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %687 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %685, ptr noundef %686)
  %688 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %689 = call i32 @ammunition_atoi(ptr noundef %688)
  %690 = load i32, ptr %2, align 4
  %691 = load i32, ptr %2, align 4
  %692 = sdiv i32 %691, 2
  %693 = mul nsw i32 %690, %692
  %694 = icmp ne i32 %689, %693
  br i1 %694, label %695, label %696

695:                                              ; preds = %684
  store i32 1, ptr %1, align 4
  br label %696

696:                                              ; preds = %695, %684
  br label %697

697:                                              ; preds = %696
  %698 = load i32, ptr %2, align 4
  %699 = add nsw i32 %698, 1
  store i32 %699, ptr %2, align 4
  br label %661, !llvm.loop !32

700:                                              ; preds = %661
  %701 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %702 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %703 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %704 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %705 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %701, ptr noundef %702, ptr noundef %703, ptr noundef %704, ptr noundef %705)
  %706 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %707 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %706)
  %708 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %709 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %708)
  %710 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %711 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %712 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_divide_integer(i32 noundef 4, ptr noundef %710, ptr noundef %711, ptr noundef %712)
  %713 = load i32, ptr @ammunition_overflow_bit, align 4
  %714 = icmp ne i32 %713, 0
  br i1 %714, label %716, label %715

715:                                              ; preds = %700
  store i32 1, ptr %1, align 4
  br label %716

716:                                              ; preds = %715, %700
  store i32 -2000, ptr %2, align 4
  br label %717

717:                                              ; preds = %814, %716
  %718 = load i32, ptr %2, align 4
  %719 = icmp slt i32 %718, 2000
  br i1 %719, label %720, label %817

720:                                              ; preds = %717
  %721 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %722 = load i32, ptr %2, align 4
  %723 = call i32 @ammunition_sprintf_d(ptr noundef %721, i32 noundef %722)
  %724 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %725 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %726 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %724, ptr noundef %725)
  %727 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %728 = load i32, ptr %2, align 4
  %729 = icmp slt i32 %728, 0
  br i1 %729, label %730, label %735

730:                                              ; preds = %720
  %731 = load i32, ptr %2, align 4
  %732 = sub nsw i32 0, %731
  %733 = sdiv i32 %732, 20
  %734 = add nsw i32 %733, 1
  br label %740

735:                                              ; preds = %720
  %736 = load i32, ptr %2, align 4
  %737 = sub nsw i32 0, %736
  %738 = sdiv i32 %737, 20
  %739 = sub nsw i32 %738, 1
  br label %740

740:                                              ; preds = %735, %730
  %741 = phi i32 [ %734, %730 ], [ %739, %735 ]
  %742 = call i32 @ammunition_sprintf_d(ptr noundef %727, i32 noundef %741)
  %743 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %744 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %745 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %743, ptr noundef %744)
  %746 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %747 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %748 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_divide_integer(i32 noundef 4, ptr noundef %746, ptr noundef %747, ptr noundef %748)
  %749 = load i32, ptr @ammunition_overflow_bit, align 4
  %750 = icmp ne i32 %749, 0
  br i1 %750, label %751, label %752

751:                                              ; preds = %740
  store i32 1, ptr %1, align 4
  br label %752

752:                                              ; preds = %751, %740
  %753 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %754 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %755 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %753, ptr noundef %754)
  %756 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %757 = call i32 @ammunition_atoi(ptr noundef %756)
  %758 = load i32, ptr %2, align 4
  %759 = load i32, ptr %2, align 4
  %760 = icmp slt i32 %759, 0
  br i1 %760, label %761, label %766

761:                                              ; preds = %752
  %762 = load i32, ptr %2, align 4
  %763 = sub nsw i32 0, %762
  %764 = sdiv i32 %763, 20
  %765 = add nsw i32 %764, 1
  br label %771

766:                                              ; preds = %752
  %767 = load i32, ptr %2, align 4
  %768 = sub nsw i32 0, %767
  %769 = sdiv i32 %768, 20
  %770 = sub nsw i32 %769, 1
  br label %771

771:                                              ; preds = %766, %761
  %772 = phi i32 [ %765, %761 ], [ %770, %766 ]
  %773 = sdiv i32 %758, %772
  %774 = icmp ne i32 %757, %773
  br i1 %774, label %775, label %776

775:                                              ; preds = %771
  store i32 1, ptr %1, align 4
  br label %776

776:                                              ; preds = %775, %771
  %777 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %778 = load i32, ptr %2, align 4
  %779 = call i32 @ammunition_sprintf_d(ptr noundef %777, i32 noundef %778)
  %780 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %781 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %782 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef %780, ptr noundef %781)
  %783 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %784 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %785 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_divide_integer(i32 noundef 4, ptr noundef %783, ptr noundef %784, ptr noundef %785)
  %786 = load i32, ptr @ammunition_overflow_bit, align 4
  %787 = icmp ne i32 %786, 0
  br i1 %787, label %788, label %789

788:                                              ; preds = %776
  store i32 1, ptr %1, align 4
  br label %789

789:                                              ; preds = %788, %776
  %790 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %791 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %792 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %790, ptr noundef %791)
  %793 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %794 = call i32 @ammunition_atoi(ptr noundef %793)
  %795 = load i32, ptr %2, align 4
  %796 = load i32, ptr %2, align 4
  %797 = icmp slt i32 %796, 0
  br i1 %797, label %798, label %803

798:                                              ; preds = %789
  %799 = load i32, ptr %2, align 4
  %800 = sub nsw i32 0, %799
  %801 = sdiv i32 %800, 20
  %802 = add nsw i32 %801, 1
  br label %808

803:                                              ; preds = %789
  %804 = load i32, ptr %2, align 4
  %805 = sub nsw i32 0, %804
  %806 = sdiv i32 %805, 20
  %807 = sub nsw i32 %806, 1
  br label %808

808:                                              ; preds = %803, %798
  %809 = phi i32 [ %802, %798 ], [ %807, %803 ]
  %810 = sdiv i32 %795, %809
  %811 = icmp ne i32 %794, %810
  br i1 %811, label %812, label %813

812:                                              ; preds = %808
  store i32 1, ptr %1, align 4
  br label %813

813:                                              ; preds = %812, %808
  br label %814

814:                                              ; preds = %813
  %815 = load i32, ptr %2, align 4
  %816 = add nsw i32 %815, 1
  store i32 %816, ptr %2, align 4
  br label %717, !llvm.loop !33

817:                                              ; preds = %717
  %818 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %819 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %820 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %821 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %822 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %818, ptr noundef %819, ptr noundef %820, ptr noundef %821, ptr noundef %822)
  %823 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %824 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %823)
  %825 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %826 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %825)
  %827 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %828 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %829 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_divide_unsigned_integer(i32 noundef 4, ptr noundef %827, ptr noundef %828, ptr noundef %829)
  %830 = load i32, ptr @ammunition_overflow_bit, align 4
  %831 = icmp ne i32 %830, 0
  br i1 %831, label %833, label %832

832:                                              ; preds = %817
  store i32 1, ptr %1, align 4
  br label %833

833:                                              ; preds = %832, %817
  store i32 0, ptr %2, align 4
  br label %834

834:                                              ; preds = %872, %833
  %835 = load i32, ptr %2, align 4
  %836 = icmp slt i32 %835, 4000
  br i1 %836, label %837, label %875

837:                                              ; preds = %834
  %838 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %839 = load i32, ptr %2, align 4
  %840 = call i32 @ammunition_sprintf_u(ptr noundef %838, i32 noundef %839)
  %841 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %842 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %843 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %841, ptr noundef %842)
  %844 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %845 = load i32, ptr %2, align 4
  %846 = sdiv i32 %845, 20
  %847 = add nsw i32 %846, 1
  %848 = call i32 @ammunition_sprintf_u(ptr noundef %844, i32 noundef %847)
  %849 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %850 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %851 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %849, ptr noundef %850)
  %852 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %853 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %854 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_divide_unsigned_integer(i32 noundef 4, ptr noundef %852, ptr noundef %853, ptr noundef %854)
  %855 = load i32, ptr @ammunition_overflow_bit, align 4
  %856 = icmp ne i32 %855, 0
  br i1 %856, label %857, label %858

857:                                              ; preds = %837
  store i32 1, ptr %1, align 4
  br label %858

858:                                              ; preds = %857, %837
  %859 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %860 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %861 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %859, ptr noundef %860)
  %862 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %863 = call i32 @ammunition_atoi(ptr noundef %862)
  %864 = load i32, ptr %2, align 4
  %865 = load i32, ptr %2, align 4
  %866 = sdiv i32 %865, 20
  %867 = add nsw i32 %866, 1
  %868 = sdiv i32 %864, %867
  %869 = icmp ne i32 %863, %868
  br i1 %869, label %870, label %871

870:                                              ; preds = %858
  store i32 1, ptr %1, align 4
  br label %871

871:                                              ; preds = %870, %858
  br label %872

872:                                              ; preds = %871
  %873 = load i32, ptr %2, align 4
  %874 = add nsw i32 %873, 1
  store i32 %874, ptr %2, align 4
  br label %834, !llvm.loop !34

875:                                              ; preds = %834
  %876 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %877 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %878 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %879 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %880 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %876, ptr noundef %877, ptr noundef %878, ptr noundef %879, ptr noundef %880)
  %881 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %882 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %881)
  %883 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %884 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %883)
  %885 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %886 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %887 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_remainder(i32 noundef 4, ptr noundef %885, ptr noundef %886, ptr noundef %887)
  %888 = load i32, ptr @ammunition_overflow_bit, align 4
  %889 = icmp ne i32 %888, 0
  br i1 %889, label %891, label %890

890:                                              ; preds = %875
  store i32 1, ptr %1, align 4
  br label %891

891:                                              ; preds = %890, %875
  store i32 0, ptr %2, align 4
  br label %892

892:                                              ; preds = %930, %891
  %893 = load i32, ptr %2, align 4
  %894 = icmp slt i32 %893, 4000
  br i1 %894, label %895, label %933

895:                                              ; preds = %892
  %896 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %897 = load i32, ptr %2, align 4
  %898 = call i32 @ammunition_sprintf_u(ptr noundef %896, i32 noundef %897)
  %899 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %900 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %901 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %899, ptr noundef %900)
  %902 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %903 = load i32, ptr %2, align 4
  %904 = sdiv i32 %903, 20
  %905 = add nsw i32 %904, 1
  %906 = call i32 @ammunition_sprintf_u(ptr noundef %902, i32 noundef %905)
  %907 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %908 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %909 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef %907, ptr noundef %908)
  %910 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %911 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %912 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_remainder(i32 noundef 4, ptr noundef %910, ptr noundef %911, ptr noundef %912)
  %913 = load i32, ptr @ammunition_overflow_bit, align 4
  %914 = icmp ne i32 %913, 0
  br i1 %914, label %915, label %916

915:                                              ; preds = %895
  store i32 1, ptr %1, align 4
  br label %916

916:                                              ; preds = %915, %895
  %917 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %918 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %919 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %917, ptr noundef %918)
  %920 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %921 = call i32 @ammunition_atoi(ptr noundef %920)
  %922 = load i32, ptr %2, align 4
  %923 = load i32, ptr %2, align 4
  %924 = sdiv i32 %923, 20
  %925 = add nsw i32 %924, 1
  %926 = srem i32 %922, %925
  %927 = icmp ne i32 %921, %926
  br i1 %927, label %928, label %929

928:                                              ; preds = %916
  store i32 1, ptr %1, align 4
  br label %929

929:                                              ; preds = %928, %916
  br label %930

930:                                              ; preds = %929
  %931 = load i32, ptr %2, align 4
  %932 = add nsw i32 %931, 1
  store i32 %932, ptr %2, align 4
  br label %892, !llvm.loop !35

933:                                              ; preds = %892
  %934 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %935 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %936 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %937 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %938 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %934, ptr noundef %935, ptr noundef %936, ptr noundef %937, ptr noundef %938)
  %939 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %940 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %939)
  %941 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %942 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_right(i32 noundef 4, ptr noundef %941, i32 noundef 0, ptr noundef %942)
  %943 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %944 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %945 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %943, ptr noundef %944)
  %946 = load i32, ptr @ammunition_overflow_bit, align 4
  %947 = icmp ne i32 %946, 0
  br i1 %947, label %952, label %948

948:                                              ; preds = %933
  %949 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %950 = call i32 @ammunition_strcmp(ptr noundef %949, ptr noundef @.str.7)
  %951 = icmp ne i32 %950, 0
  br i1 %951, label %952, label %953

952:                                              ; preds = %948, %933
  store i32 1, ptr %1, align 4
  br label %953

953:                                              ; preds = %952, %948
  %954 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %955 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %954)
  %956 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %957 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_right(i32 noundef 4, ptr noundef %956, i32 noundef 32, ptr noundef %957)
  %958 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %959 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %960 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %958, ptr noundef %959)
  %961 = load i32, ptr @ammunition_overflow_bit, align 4
  %962 = icmp ne i32 %961, 0
  br i1 %962, label %963, label %967

963:                                              ; preds = %953
  %964 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %965 = call i32 @ammunition_strcmp(ptr noundef %964, ptr noundef @.str.4)
  %966 = icmp ne i32 %965, 0
  br i1 %966, label %967, label %968

967:                                              ; preds = %963, %953
  store i32 1, ptr %1, align 4
  br label %968

968:                                              ; preds = %967, %963
  %969 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %970 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %969)
  %971 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %972 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_right(i32 noundef 4, ptr noundef %971, i32 noundef 8, ptr noundef %972)
  %973 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %974 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %975 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %973, ptr noundef %974)
  %976 = load i32, ptr @ammunition_overflow_bit, align 4
  %977 = icmp ne i32 %976, 0
  br i1 %977, label %978, label %982

978:                                              ; preds = %968
  %979 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %980 = call i32 @ammunition_strcmp(ptr noundef %979, ptr noundef @.str.8)
  %981 = icmp ne i32 %980, 0
  br i1 %981, label %982, label %983

982:                                              ; preds = %978, %968
  store i32 1, ptr %1, align 4
  br label %983

983:                                              ; preds = %982, %978
  %984 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %985 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %984)
  %986 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %987 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_right(i32 noundef 4, ptr noundef %986, i32 noundef 13, ptr noundef %987)
  %988 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %989 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %990 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %988, ptr noundef %989)
  %991 = load i32, ptr @ammunition_overflow_bit, align 4
  %992 = icmp ne i32 %991, 0
  br i1 %992, label %993, label %997

993:                                              ; preds = %983
  %994 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %995 = call i32 @ammunition_strcmp(ptr noundef %994, ptr noundef @.str.10)
  %996 = icmp ne i32 %995, 0
  br i1 %996, label %997, label %998

997:                                              ; preds = %993, %983
  store i32 1, ptr %1, align 4
  br label %998

998:                                              ; preds = %997, %993
  %999 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1000 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %999)
  %1001 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1002 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_left(i32 noundef 4, ptr noundef %1001, i32 noundef -13, ptr noundef %1002)
  %1003 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1004 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1005 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1003, ptr noundef %1004)
  %1006 = load i32, ptr @ammunition_overflow_bit, align 4
  %1007 = icmp ne i32 %1006, 0
  br i1 %1007, label %1008, label %1012

1008:                                             ; preds = %998
  %1009 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1010 = call i32 @ammunition_strcmp(ptr noundef %1009, ptr noundef @.str.10)
  %1011 = icmp ne i32 %1010, 0
  br i1 %1011, label %1012, label %1013

1012:                                             ; preds = %1008, %998
  store i32 1, ptr %1, align 4
  br label %1013

1013:                                             ; preds = %1012, %1008
  %1014 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1015 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1016 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1017 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1018 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1014, ptr noundef %1015, ptr noundef %1016, ptr noundef %1017, ptr noundef %1018)
  %1019 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1020 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1019)
  %1021 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1022 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1021, i32 noundef 0, ptr noundef %1022)
  %1023 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1024 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1025 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1023, ptr noundef %1024)
  %1026 = load i32, ptr @ammunition_overflow_bit, align 4
  %1027 = icmp ne i32 %1026, 0
  br i1 %1027, label %1032, label %1028

1028:                                             ; preds = %1013
  %1029 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1030 = call i32 @ammunition_strcmp(ptr noundef %1029, ptr noundef @.str.7)
  %1031 = icmp ne i32 %1030, 0
  br i1 %1031, label %1032, label %1033

1032:                                             ; preds = %1028, %1013
  store i32 1, ptr %1, align 4
  br label %1033

1033:                                             ; preds = %1032, %1028
  %1034 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1035 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1034)
  %1036 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1037 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1036, i32 noundef 32, ptr noundef %1037)
  %1038 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1039 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1040 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1038, ptr noundef %1039)
  %1041 = load i32, ptr @ammunition_overflow_bit, align 4
  %1042 = icmp ne i32 %1041, 0
  br i1 %1042, label %1043, label %1047

1043:                                             ; preds = %1033
  %1044 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1045 = call i32 @ammunition_strcmp(ptr noundef %1044, ptr noundef @.str.4)
  %1046 = icmp ne i32 %1045, 0
  br i1 %1046, label %1047, label %1048

1047:                                             ; preds = %1043, %1033
  store i32 1, ptr %1, align 4
  br label %1048

1048:                                             ; preds = %1047, %1043
  %1049 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1050 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1049)
  %1051 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1052 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1051, i32 noundef 8, ptr noundef %1052)
  %1053 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1054 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1055 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1053, ptr noundef %1054)
  %1056 = load i32, ptr @ammunition_overflow_bit, align 4
  %1057 = icmp ne i32 %1056, 0
  br i1 %1057, label %1058, label %1062

1058:                                             ; preds = %1048
  %1059 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1060 = call i32 @ammunition_strcmp(ptr noundef %1059, ptr noundef @.str.8)
  %1061 = icmp ne i32 %1060, 0
  br i1 %1061, label %1062, label %1063

1062:                                             ; preds = %1058, %1048
  store i32 1, ptr %1, align 4
  br label %1063

1063:                                             ; preds = %1062, %1058
  %1064 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1065 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %1064)
  %1066 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1067 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1066, i32 noundef 13, ptr noundef %1067)
  %1068 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1069 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1070 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1068, ptr noundef %1069)
  %1071 = load i32, ptr @ammunition_overflow_bit, align 4
  %1072 = icmp ne i32 %1071, 0
  br i1 %1072, label %1073, label %1077

1073:                                             ; preds = %1063
  %1074 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1075 = call i32 @ammunition_strcmp(ptr noundef %1074, ptr noundef @.str.10)
  %1076 = icmp ne i32 %1075, 0
  br i1 %1076, label %1077, label %1078

1077:                                             ; preds = %1073, %1063
  store i32 1, ptr %1, align 4
  br label %1078

1078:                                             ; preds = %1077, %1073
  %1079 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1080 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %1079)
  %1081 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1082 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1081, i32 noundef -13, ptr noundef %1082)
  %1083 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1084 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1085 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1083, ptr noundef %1084)
  %1086 = load i32, ptr @ammunition_overflow_bit, align 4
  %1087 = icmp ne i32 %1086, 0
  br i1 %1087, label %1088, label %1092

1088:                                             ; preds = %1078
  %1089 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1090 = call i32 @ammunition_strcmp(ptr noundef %1089, ptr noundef @.str.10)
  %1091 = icmp ne i32 %1090, 0
  br i1 %1091, label %1092, label %1093

1092:                                             ; preds = %1088, %1078
  store i32 1, ptr %1, align 4
  br label %1093

1093:                                             ; preds = %1092, %1088
  %1094 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1095 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1094)
  %1096 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1097 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1096, i32 noundef 0, ptr noundef %1097)
  %1098 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1099 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1100 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1098, ptr noundef %1099)
  %1101 = load i32, ptr @ammunition_overflow_bit, align 4
  %1102 = icmp ne i32 %1101, 0
  br i1 %1102, label %1107, label %1103

1103:                                             ; preds = %1093
  %1104 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1105 = call i32 @ammunition_strcmp(ptr noundef %1104, ptr noundef @.str.11)
  %1106 = icmp ne i32 %1105, 0
  br i1 %1106, label %1107, label %1108

1107:                                             ; preds = %1103, %1093
  store i32 1, ptr %1, align 4
  br label %1108

1108:                                             ; preds = %1107, %1103
  %1109 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1110 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1109)
  %1111 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1112 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1111, i32 noundef 32, ptr noundef %1112)
  %1113 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1114 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1115 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1113, ptr noundef %1114)
  %1116 = load i32, ptr @ammunition_overflow_bit, align 4
  %1117 = icmp ne i32 %1116, 0
  br i1 %1117, label %1118, label %1122

1118:                                             ; preds = %1108
  %1119 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1120 = call i32 @ammunition_strcmp(ptr noundef %1119, ptr noundef @.str.12)
  %1121 = icmp ne i32 %1120, 0
  br i1 %1121, label %1122, label %1123

1122:                                             ; preds = %1118, %1108
  store i32 1, ptr %1, align 4
  br label %1123

1123:                                             ; preds = %1122, %1118
  %1124 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1125 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1124)
  %1126 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1127 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1126, i32 noundef 8, ptr noundef %1127)
  %1128 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1129 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1130 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1128, ptr noundef %1129)
  %1131 = load i32, ptr @ammunition_overflow_bit, align 4
  %1132 = icmp ne i32 %1131, 0
  br i1 %1132, label %1133, label %1137

1133:                                             ; preds = %1123
  %1134 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1135 = call i32 @ammunition_strcmp(ptr noundef %1134, ptr noundef @.str.13)
  %1136 = icmp ne i32 %1135, 0
  br i1 %1136, label %1137, label %1138

1137:                                             ; preds = %1133, %1123
  store i32 1, ptr %1, align 4
  br label %1138

1138:                                             ; preds = %1137, %1133
  %1139 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1140 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.14, ptr noundef %1139)
  %1141 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1142 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1141, i32 noundef 13, ptr noundef %1142)
  %1143 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1144 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1145 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1143, ptr noundef %1144)
  %1146 = load i32, ptr @ammunition_overflow_bit, align 4
  %1147 = icmp ne i32 %1146, 0
  br i1 %1147, label %1148, label %1152

1148:                                             ; preds = %1138
  %1149 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1150 = call i32 @ammunition_strcmp(ptr noundef %1149, ptr noundef @.str.15)
  %1151 = icmp ne i32 %1150, 0
  br i1 %1151, label %1152, label %1153

1152:                                             ; preds = %1148, %1138
  store i32 1, ptr %1, align 4
  br label %1153

1153:                                             ; preds = %1152, %1148
  %1154 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1155 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.14, ptr noundef %1154)
  %1156 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1157 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1156, i32 noundef -13, ptr noundef %1157)
  %1158 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1159 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1160 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1158, ptr noundef %1159)
  %1161 = load i32, ptr @ammunition_overflow_bit, align 4
  %1162 = icmp ne i32 %1161, 0
  br i1 %1162, label %1163, label %1167

1163:                                             ; preds = %1153
  %1164 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1165 = call i32 @ammunition_strcmp(ptr noundef %1164, ptr noundef @.str.15)
  %1166 = icmp ne i32 %1165, 0
  br i1 %1166, label %1167, label %1168

1167:                                             ; preds = %1163, %1153
  store i32 1, ptr %1, align 4
  br label %1168

1168:                                             ; preds = %1167, %1163
  %1169 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1170 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1171 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1172 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1173 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1169, ptr noundef %1170, ptr noundef %1171, ptr noundef %1172, ptr noundef %1173)
  %1174 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1175 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1174)
  %1176 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1177 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_left(i32 noundef 4, ptr noundef %1176, i32 noundef 0, ptr noundef %1177)
  %1178 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1179 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1180 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1178, ptr noundef %1179)
  %1181 = load i32, ptr @ammunition_overflow_bit, align 4
  %1182 = icmp ne i32 %1181, 0
  br i1 %1182, label %1187, label %1183

1183:                                             ; preds = %1168
  %1184 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1185 = call i32 @ammunition_strcmp(ptr noundef %1184, ptr noundef @.str.7)
  %1186 = icmp ne i32 %1185, 0
  br i1 %1186, label %1187, label %1188

1187:                                             ; preds = %1183, %1168
  store i32 1, ptr %1, align 4
  br label %1188

1188:                                             ; preds = %1187, %1183
  %1189 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1190 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1189)
  %1191 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1192 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_left(i32 noundef 4, ptr noundef %1191, i32 noundef 22, ptr noundef %1192)
  %1193 = load i32, ptr @ammunition_overflow_bit, align 4
  %1194 = icmp ne i32 %1193, 0
  br i1 %1194, label %1196, label %1195

1195:                                             ; preds = %1188
  store i32 1, ptr %1, align 4
  br label %1196

1196:                                             ; preds = %1195, %1188
  %1197 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1198 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1197)
  %1199 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1200 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_left(i32 noundef 4, ptr noundef %1199, i32 noundef 8, ptr noundef %1200)
  %1201 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1202 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1203 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1201, ptr noundef %1202)
  %1204 = load i32, ptr @ammunition_overflow_bit, align 4
  %1205 = icmp ne i32 %1204, 0
  br i1 %1205, label %1210, label %1206

1206:                                             ; preds = %1196
  %1207 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1208 = call i32 @ammunition_strcmp(ptr noundef %1207, ptr noundef @.str.16)
  %1209 = icmp ne i32 %1208, 0
  br i1 %1209, label %1210, label %1211

1210:                                             ; preds = %1206, %1196
  store i32 1, ptr %1, align 4
  br label %1211

1211:                                             ; preds = %1210, %1206
  %1212 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1213 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %1212)
  %1214 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1215 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_left(i32 noundef 4, ptr noundef %1214, i32 noundef 13, ptr noundef %1215)
  %1216 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1217 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1218 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1216, ptr noundef %1217)
  %1219 = load i32, ptr @ammunition_overflow_bit, align 4
  %1220 = icmp ne i32 %1219, 0
  br i1 %1220, label %1225, label %1221

1221:                                             ; preds = %1211
  %1222 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1223 = call i32 @ammunition_strcmp(ptr noundef %1222, ptr noundef @.str.17)
  %1224 = icmp ne i32 %1223, 0
  br i1 %1224, label %1225, label %1226

1225:                                             ; preds = %1221, %1211
  store i32 1, ptr %1, align 4
  br label %1226

1226:                                             ; preds = %1225, %1221
  %1227 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1228 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %1227)
  %1229 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1230 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_shift_right(i32 noundef 4, ptr noundef %1229, i32 noundef -13, ptr noundef %1230)
  %1231 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1232 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1233 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1231, ptr noundef %1232)
  %1234 = load i32, ptr @ammunition_overflow_bit, align 4
  %1235 = icmp ne i32 %1234, 0
  br i1 %1235, label %1240, label %1236

1236:                                             ; preds = %1226
  %1237 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1238 = call i32 @ammunition_strcmp(ptr noundef %1237, ptr noundef @.str.17)
  %1239 = icmp ne i32 %1238, 0
  br i1 %1239, label %1240, label %1241

1240:                                             ; preds = %1236, %1226
  store i32 1, ptr %1, align 4
  br label %1241

1241:                                             ; preds = %1240, %1236
  %1242 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1243 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1244 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1245 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1246 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1242, ptr noundef %1243, ptr noundef %1244, ptr noundef %1245, ptr noundef %1246)
  %1247 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1248 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1247)
  %1249 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1250 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1249, i32 noundef 0, ptr noundef %1250)
  %1251 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1252 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1253 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1251, ptr noundef %1252)
  %1254 = load i32, ptr @ammunition_overflow_bit, align 4
  %1255 = icmp ne i32 %1254, 0
  br i1 %1255, label %1260, label %1256

1256:                                             ; preds = %1241
  %1257 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1258 = call i32 @ammunition_strcmp(ptr noundef %1257, ptr noundef @.str.7)
  %1259 = icmp ne i32 %1258, 0
  br i1 %1259, label %1260, label %1261

1260:                                             ; preds = %1256, %1241
  store i32 1, ptr %1, align 4
  br label %1261

1261:                                             ; preds = %1260, %1256
  %1262 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1263 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1262)
  %1264 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1265 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1264, i32 noundef 21, ptr noundef %1265)
  %1266 = load i32, ptr @ammunition_overflow_bit, align 4
  %1267 = icmp ne i32 %1266, 0
  br i1 %1267, label %1269, label %1268

1268:                                             ; preds = %1261
  store i32 1, ptr %1, align 4
  br label %1269

1269:                                             ; preds = %1268, %1261
  %1270 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1271 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1270)
  %1272 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1273 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1272, i32 noundef 8, ptr noundef %1273)
  %1274 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1275 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1276 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1274, ptr noundef %1275)
  %1277 = load i32, ptr @ammunition_overflow_bit, align 4
  %1278 = icmp ne i32 %1277, 0
  br i1 %1278, label %1283, label %1279

1279:                                             ; preds = %1269
  %1280 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1281 = call i32 @ammunition_strcmp(ptr noundef %1280, ptr noundef @.str.16)
  %1282 = icmp ne i32 %1281, 0
  br i1 %1282, label %1283, label %1284

1283:                                             ; preds = %1279, %1269
  store i32 1, ptr %1, align 4
  br label %1284

1284:                                             ; preds = %1283, %1279
  %1285 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1286 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %1285)
  %1287 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1288 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1287, i32 noundef 13, ptr noundef %1288)
  %1289 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1290 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1291 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1289, ptr noundef %1290)
  %1292 = load i32, ptr @ammunition_overflow_bit, align 4
  %1293 = icmp ne i32 %1292, 0
  br i1 %1293, label %1298, label %1294

1294:                                             ; preds = %1284
  %1295 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1296 = call i32 @ammunition_strcmp(ptr noundef %1295, ptr noundef @.str.17)
  %1297 = icmp ne i32 %1296, 0
  br i1 %1297, label %1298, label %1299

1298:                                             ; preds = %1294, %1284
  store i32 1, ptr %1, align 4
  br label %1299

1299:                                             ; preds = %1298, %1294
  %1300 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1301 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.9, ptr noundef %1300)
  %1302 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1303 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1302, i32 noundef -13, ptr noundef %1303)
  %1304 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1305 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1306 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1304, ptr noundef %1305)
  %1307 = load i32, ptr @ammunition_overflow_bit, align 4
  %1308 = icmp ne i32 %1307, 0
  br i1 %1308, label %1313, label %1309

1309:                                             ; preds = %1299
  %1310 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1311 = call i32 @ammunition_strcmp(ptr noundef %1310, ptr noundef @.str.17)
  %1312 = icmp ne i32 %1311, 0
  br i1 %1312, label %1313, label %1314

1313:                                             ; preds = %1309, %1299
  store i32 1, ptr %1, align 4
  br label %1314

1314:                                             ; preds = %1313, %1309
  %1315 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1316 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1315)
  %1317 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1318 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1317, i32 noundef 0, ptr noundef %1318)
  %1319 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1320 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1321 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1319, ptr noundef %1320)
  %1322 = load i32, ptr @ammunition_overflow_bit, align 4
  %1323 = icmp ne i32 %1322, 0
  br i1 %1323, label %1328, label %1324

1324:                                             ; preds = %1314
  %1325 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1326 = call i32 @ammunition_strcmp(ptr noundef %1325, ptr noundef @.str.11)
  %1327 = icmp ne i32 %1326, 0
  br i1 %1327, label %1328, label %1329

1328:                                             ; preds = %1324, %1314
  store i32 1, ptr %1, align 4
  br label %1329

1329:                                             ; preds = %1328, %1324
  %1330 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1331 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1330)
  %1332 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1333 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1332, i32 noundef 21, ptr noundef %1333)
  %1334 = load i32, ptr @ammunition_overflow_bit, align 4
  %1335 = icmp ne i32 %1334, 0
  br i1 %1335, label %1337, label %1336

1336:                                             ; preds = %1329
  store i32 1, ptr %1, align 4
  br label %1337

1337:                                             ; preds = %1336, %1329
  %1338 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1339 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1338)
  %1340 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1341 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1340, i32 noundef 8, ptr noundef %1341)
  %1342 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1343 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1344 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1342, ptr noundef %1343)
  %1345 = load i32, ptr @ammunition_overflow_bit, align 4
  %1346 = icmp ne i32 %1345, 0
  br i1 %1346, label %1351, label %1347

1347:                                             ; preds = %1337
  %1348 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1349 = call i32 @ammunition_strcmp(ptr noundef %1348, ptr noundef @.str.18)
  %1350 = icmp ne i32 %1349, 0
  br i1 %1350, label %1351, label %1352

1351:                                             ; preds = %1347, %1337
  store i32 1, ptr %1, align 4
  br label %1352

1352:                                             ; preds = %1351, %1347
  %1353 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1354 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.14, ptr noundef %1353)
  %1355 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1356 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_left(i32 noundef 4, ptr noundef %1355, i32 noundef 13, ptr noundef %1356)
  %1357 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1358 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1359 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1357, ptr noundef %1358)
  %1360 = load i32, ptr @ammunition_overflow_bit, align 4
  %1361 = icmp ne i32 %1360, 0
  br i1 %1361, label %1366, label %1362

1362:                                             ; preds = %1352
  %1363 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1364 = call i32 @ammunition_strcmp(ptr noundef %1363, ptr noundef @.str.19)
  %1365 = icmp ne i32 %1364, 0
  br i1 %1365, label %1366, label %1367

1366:                                             ; preds = %1362, %1352
  store i32 1, ptr %1, align 4
  br label %1367

1367:                                             ; preds = %1366, %1362
  %1368 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1369 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.14, ptr noundef %1368)
  %1370 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1371 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_shift_right(i32 noundef 4, ptr noundef %1370, i32 noundef -13, ptr noundef %1371)
  %1372 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1373 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1374 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %1372, ptr noundef %1373)
  %1375 = load i32, ptr @ammunition_overflow_bit, align 4
  %1376 = icmp ne i32 %1375, 0
  br i1 %1376, label %1381, label %1377

1377:                                             ; preds = %1367
  %1378 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1379 = call i32 @ammunition_strcmp(ptr noundef %1378, ptr noundef @.str.19)
  %1380 = icmp ne i32 %1379, 0
  br i1 %1380, label %1381, label %1382

1381:                                             ; preds = %1377, %1367
  store i32 1, ptr %1, align 4
  br label %1382

1382:                                             ; preds = %1381, %1377
  %1383 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1384 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1385 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1386 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1387 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1383, ptr noundef %1384, ptr noundef %1385, ptr noundef %1386, ptr noundef %1387)
  %1388 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1389 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.20, ptr noundef %1388)
  %1390 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1391 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1390)
  %1392 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1393 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1394 = call i32 @ammunition_eq_integer(i32 noundef 4, ptr noundef %1392, ptr noundef %1393)
  %1395 = icmp ne i32 %1394, 0
  br i1 %1395, label %1396, label %1397

1396:                                             ; preds = %1382
  store i32 1, ptr %1, align 4
  br label %1397

1397:                                             ; preds = %1396, %1382
  %1398 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1399 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1398)
  %1400 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1401 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1400)
  %1402 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1403 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1404 = call i32 @ammunition_eq_integer(i32 noundef 4, ptr noundef %1402, ptr noundef %1403)
  %1405 = icmp ne i32 %1404, 0
  br i1 %1405, label %1407, label %1406

1406:                                             ; preds = %1397
  store i32 1, ptr %1, align 4
  br label %1407

1407:                                             ; preds = %1406, %1397
  %1408 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1409 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1410 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1411 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1412 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1408, ptr noundef %1409, ptr noundef %1410, ptr noundef %1411, ptr noundef %1412)
  %1413 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1414 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %1413)
  %1415 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1416 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1415)
  %1417 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1418 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1419 = call i32 @ammunition_eq_unsigned_integer(i32 noundef 4, ptr noundef %1417, ptr noundef %1418)
  %1420 = icmp ne i32 %1419, 0
  br i1 %1420, label %1421, label %1422

1421:                                             ; preds = %1407
  store i32 1, ptr %1, align 4
  br label %1422

1422:                                             ; preds = %1421, %1407
  %1423 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1424 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1423)
  %1425 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1426 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1425)
  %1427 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1428 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1429 = call i32 @ammunition_eq_unsigned_integer(i32 noundef 4, ptr noundef %1427, ptr noundef %1428)
  %1430 = icmp ne i32 %1429, 0
  br i1 %1430, label %1432, label %1431

1431:                                             ; preds = %1422
  store i32 1, ptr %1, align 4
  br label %1432

1432:                                             ; preds = %1431, %1422
  %1433 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1434 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1435 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1436 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1437 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1433, ptr noundef %1434, ptr noundef %1435, ptr noundef %1436, ptr noundef %1437)
  %1438 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1439 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.20, ptr noundef %1438)
  %1440 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1441 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1440)
  %1442 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1443 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1444 = call i32 @ammunition_ne_integer(i32 noundef 4, ptr noundef %1442, ptr noundef %1443)
  %1445 = icmp ne i32 %1444, 0
  br i1 %1445, label %1447, label %1446

1446:                                             ; preds = %1432
  store i32 1, ptr %1, align 4
  br label %1447

1447:                                             ; preds = %1446, %1432
  %1448 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1449 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1448)
  %1450 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1451 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1450)
  %1452 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1453 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1454 = call i32 @ammunition_ne_integer(i32 noundef 4, ptr noundef %1452, ptr noundef %1453)
  %1455 = icmp ne i32 %1454, 0
  br i1 %1455, label %1456, label %1457

1456:                                             ; preds = %1447
  store i32 1, ptr %1, align 4
  br label %1457

1457:                                             ; preds = %1456, %1447
  %1458 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1459 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1460 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1461 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1462 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1458, ptr noundef %1459, ptr noundef %1460, ptr noundef %1461, ptr noundef %1462)
  %1463 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1464 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %1463)
  %1465 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1466 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1465)
  %1467 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1468 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1469 = call i32 @ammunition_ne_unsigned_integer(i32 noundef 4, ptr noundef %1467, ptr noundef %1468)
  %1470 = icmp ne i32 %1469, 0
  br i1 %1470, label %1472, label %1471

1471:                                             ; preds = %1457
  store i32 1, ptr %1, align 4
  br label %1472

1472:                                             ; preds = %1471, %1457
  %1473 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1474 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1473)
  %1475 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1476 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1475)
  %1477 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1478 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1479 = call i32 @ammunition_ne_unsigned_integer(i32 noundef 4, ptr noundef %1477, ptr noundef %1478)
  %1480 = icmp ne i32 %1479, 0
  br i1 %1480, label %1481, label %1482

1481:                                             ; preds = %1472
  store i32 1, ptr %1, align 4
  br label %1482

1482:                                             ; preds = %1481, %1472
  %1483 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1484 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1485 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1486 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1487 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1483, ptr noundef %1484, ptr noundef %1485, ptr noundef %1486, ptr noundef %1487)
  %1488 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1489 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.20, ptr noundef %1488)
  %1490 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1491 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1490)
  %1492 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1493 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1494 = call i32 @ammunition_gt_integer(i32 noundef 4, ptr noundef %1492, ptr noundef %1493)
  %1495 = icmp ne i32 %1494, 0
  br i1 %1495, label %1496, label %1497

1496:                                             ; preds = %1482
  store i32 1, ptr %1, align 4
  br label %1497

1497:                                             ; preds = %1496, %1482
  %1498 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1499 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1498)
  %1500 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1501 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1500)
  %1502 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1503 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1504 = call i32 @ammunition_gt_integer(i32 noundef 4, ptr noundef %1502, ptr noundef %1503)
  %1505 = icmp ne i32 %1504, 0
  br i1 %1505, label %1506, label %1507

1506:                                             ; preds = %1497
  store i32 1, ptr %1, align 4
  br label %1507

1507:                                             ; preds = %1506, %1497
  %1508 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1509 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.21, ptr noundef %1508)
  %1510 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1511 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1510)
  %1512 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1513 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1514 = call i32 @ammunition_gt_integer(i32 noundef 4, ptr noundef %1512, ptr noundef %1513)
  %1515 = icmp ne i32 %1514, 0
  br i1 %1515, label %1516, label %1517

1516:                                             ; preds = %1507
  store i32 1, ptr %1, align 4
  br label %1517

1517:                                             ; preds = %1516, %1507
  %1518 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1519 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1518)
  %1520 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1521 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1520)
  %1522 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1523 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1524 = call i32 @ammunition_gt_integer(i32 noundef 4, ptr noundef %1522, ptr noundef %1523)
  %1525 = icmp ne i32 %1524, 0
  br i1 %1525, label %1527, label %1526

1526:                                             ; preds = %1517
  store i32 1, ptr %1, align 4
  br label %1527

1527:                                             ; preds = %1526, %1517
  %1528 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1529 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1530 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1531 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1532 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1528, ptr noundef %1529, ptr noundef %1530, ptr noundef %1531, ptr noundef %1532)
  %1533 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1534 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %1533)
  %1535 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1536 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1535)
  %1537 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1538 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1539 = call i32 @ammunition_gt_unsigned_integer(i32 noundef 4, ptr noundef %1537, ptr noundef %1538)
  %1540 = icmp ne i32 %1539, 0
  br i1 %1540, label %1541, label %1542

1541:                                             ; preds = %1527
  store i32 1, ptr %1, align 4
  br label %1542

1542:                                             ; preds = %1541, %1527
  %1543 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1544 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1543)
  %1545 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1546 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1545)
  %1547 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1548 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1549 = call i32 @ammunition_gt_unsigned_integer(i32 noundef 4, ptr noundef %1547, ptr noundef %1548)
  %1550 = icmp ne i32 %1549, 0
  br i1 %1550, label %1551, label %1552

1551:                                             ; preds = %1542
  store i32 1, ptr %1, align 4
  br label %1552

1552:                                             ; preds = %1551, %1542
  %1553 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1554 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1553)
  %1555 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1556 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1555)
  %1557 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1558 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1559 = call i32 @ammunition_gt_unsigned_integer(i32 noundef 4, ptr noundef %1557, ptr noundef %1558)
  %1560 = icmp ne i32 %1559, 0
  br i1 %1560, label %1562, label %1561

1561:                                             ; preds = %1552
  store i32 1, ptr %1, align 4
  br label %1562

1562:                                             ; preds = %1561, %1552
  %1563 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1564 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1565 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1566 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1567 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1563, ptr noundef %1564, ptr noundef %1565, ptr noundef %1566, ptr noundef %1567)
  %1568 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1569 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.20, ptr noundef %1568)
  %1570 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1571 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1570)
  %1572 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1573 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1574 = call i32 @ammunition_lt_integer(i32 noundef 4, ptr noundef %1572, ptr noundef %1573)
  %1575 = icmp ne i32 %1574, 0
  br i1 %1575, label %1577, label %1576

1576:                                             ; preds = %1562
  store i32 1, ptr %1, align 4
  br label %1577

1577:                                             ; preds = %1576, %1562
  %1578 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1579 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1578)
  %1580 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1581 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1580)
  %1582 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1583 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1584 = call i32 @ammunition_lt_integer(i32 noundef 4, ptr noundef %1582, ptr noundef %1583)
  %1585 = icmp ne i32 %1584, 0
  br i1 %1585, label %1586, label %1587

1586:                                             ; preds = %1577
  store i32 1, ptr %1, align 4
  br label %1587

1587:                                             ; preds = %1586, %1577
  %1588 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1589 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.21, ptr noundef %1588)
  %1590 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1591 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1590)
  %1592 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1593 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1594 = call i32 @ammunition_lt_integer(i32 noundef 4, ptr noundef %1592, ptr noundef %1593)
  %1595 = icmp ne i32 %1594, 0
  br i1 %1595, label %1597, label %1596

1596:                                             ; preds = %1587
  store i32 1, ptr %1, align 4
  br label %1597

1597:                                             ; preds = %1596, %1587
  %1598 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1599 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1598)
  %1600 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1601 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1600)
  %1602 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1603 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1604 = call i32 @ammunition_lt_integer(i32 noundef 4, ptr noundef %1602, ptr noundef %1603)
  %1605 = icmp ne i32 %1604, 0
  br i1 %1605, label %1606, label %1607

1606:                                             ; preds = %1597
  store i32 1, ptr %1, align 4
  br label %1607

1607:                                             ; preds = %1606, %1597
  %1608 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1609 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1610 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1611 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1612 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1608, ptr noundef %1609, ptr noundef %1610, ptr noundef %1611, ptr noundef %1612)
  %1613 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1614 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %1613)
  %1615 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1616 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1615)
  %1617 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1618 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1619 = call i32 @ammunition_lt_unsigned_integer(i32 noundef 4, ptr noundef %1617, ptr noundef %1618)
  %1620 = icmp ne i32 %1619, 0
  br i1 %1620, label %1622, label %1621

1621:                                             ; preds = %1607
  store i32 1, ptr %1, align 4
  br label %1622

1622:                                             ; preds = %1621, %1607
  %1623 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1624 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1623)
  %1625 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1626 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1625)
  %1627 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1628 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1629 = call i32 @ammunition_lt_unsigned_integer(i32 noundef 4, ptr noundef %1627, ptr noundef %1628)
  %1630 = icmp ne i32 %1629, 0
  br i1 %1630, label %1631, label %1632

1631:                                             ; preds = %1622
  store i32 1, ptr %1, align 4
  br label %1632

1632:                                             ; preds = %1631, %1622
  %1633 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1634 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1633)
  %1635 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1636 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1635)
  %1637 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1638 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1639 = call i32 @ammunition_lt_unsigned_integer(i32 noundef 4, ptr noundef %1637, ptr noundef %1638)
  %1640 = icmp ne i32 %1639, 0
  br i1 %1640, label %1641, label %1642

1641:                                             ; preds = %1632
  store i32 1, ptr %1, align 4
  br label %1642

1642:                                             ; preds = %1641, %1632
  %1643 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1644 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1645 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1646 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1647 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1643, ptr noundef %1644, ptr noundef %1645, ptr noundef %1646, ptr noundef %1647)
  %1648 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1649 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.20, ptr noundef %1648)
  %1650 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1651 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1650)
  %1652 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1653 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1654 = call i32 @ammunition_ge_integer(i32 noundef 4, ptr noundef %1652, ptr noundef %1653)
  %1655 = icmp ne i32 %1654, 0
  br i1 %1655, label %1656, label %1657

1656:                                             ; preds = %1642
  store i32 1, ptr %1, align 4
  br label %1657

1657:                                             ; preds = %1656, %1642
  %1658 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1659 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1658)
  %1660 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1661 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1660)
  %1662 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1663 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1664 = call i32 @ammunition_ge_integer(i32 noundef 4, ptr noundef %1662, ptr noundef %1663)
  %1665 = icmp ne i32 %1664, 0
  br i1 %1665, label %1667, label %1666

1666:                                             ; preds = %1657
  store i32 1, ptr %1, align 4
  br label %1667

1667:                                             ; preds = %1666, %1657
  %1668 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1669 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.21, ptr noundef %1668)
  %1670 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1671 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1670)
  %1672 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1673 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1674 = call i32 @ammunition_ge_integer(i32 noundef 4, ptr noundef %1672, ptr noundef %1673)
  %1675 = icmp ne i32 %1674, 0
  br i1 %1675, label %1676, label %1677

1676:                                             ; preds = %1667
  store i32 1, ptr %1, align 4
  br label %1677

1677:                                             ; preds = %1676, %1667
  %1678 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1679 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1678)
  %1680 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1681 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1680)
  %1682 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1683 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1684 = call i32 @ammunition_ge_integer(i32 noundef 4, ptr noundef %1682, ptr noundef %1683)
  %1685 = icmp ne i32 %1684, 0
  br i1 %1685, label %1687, label %1686

1686:                                             ; preds = %1677
  store i32 1, ptr %1, align 4
  br label %1687

1687:                                             ; preds = %1686, %1677
  %1688 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1689 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1690 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1691 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1692 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1688, ptr noundef %1689, ptr noundef %1690, ptr noundef %1691, ptr noundef %1692)
  %1693 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1694 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %1693)
  %1695 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1696 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1695)
  %1697 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1698 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1699 = call i32 @ammunition_ge_unsigned_integer(i32 noundef 4, ptr noundef %1697, ptr noundef %1698)
  %1700 = icmp ne i32 %1699, 0
  br i1 %1700, label %1701, label %1702

1701:                                             ; preds = %1687
  store i32 1, ptr %1, align 4
  br label %1702

1702:                                             ; preds = %1701, %1687
  %1703 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1704 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1703)
  %1705 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1706 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1705)
  %1707 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1708 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1709 = call i32 @ammunition_ge_unsigned_integer(i32 noundef 4, ptr noundef %1707, ptr noundef %1708)
  %1710 = icmp ne i32 %1709, 0
  br i1 %1710, label %1712, label %1711

1711:                                             ; preds = %1702
  store i32 1, ptr %1, align 4
  br label %1712

1712:                                             ; preds = %1711, %1702
  %1713 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1714 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1713)
  %1715 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1716 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1715)
  %1717 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1718 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1719 = call i32 @ammunition_ge_unsigned_integer(i32 noundef 4, ptr noundef %1717, ptr noundef %1718)
  %1720 = icmp ne i32 %1719, 0
  br i1 %1720, label %1722, label %1721

1721:                                             ; preds = %1712
  store i32 1, ptr %1, align 4
  br label %1722

1722:                                             ; preds = %1721, %1712
  %1723 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1724 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1725 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1726 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1727 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1723, ptr noundef %1724, ptr noundef %1725, ptr noundef %1726, ptr noundef %1727)
  %1728 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1729 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.20, ptr noundef %1728)
  %1730 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1731 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1730)
  %1732 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1733 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1734 = call i32 @ammunition_le_integer(i32 noundef 4, ptr noundef %1732, ptr noundef %1733)
  %1735 = icmp ne i32 %1734, 0
  br i1 %1735, label %1737, label %1736

1736:                                             ; preds = %1722
  store i32 1, ptr %1, align 4
  br label %1737

1737:                                             ; preds = %1736, %1722
  %1738 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1739 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1738)
  %1740 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1741 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1740)
  %1742 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1743 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1744 = call i32 @ammunition_le_integer(i32 noundef 4, ptr noundef %1742, ptr noundef %1743)
  %1745 = icmp ne i32 %1744, 0
  br i1 %1745, label %1747, label %1746

1746:                                             ; preds = %1737
  store i32 1, ptr %1, align 4
  br label %1747

1747:                                             ; preds = %1746, %1737
  %1748 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1749 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.21, ptr noundef %1748)
  %1750 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1751 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.11, ptr noundef %1750)
  %1752 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1753 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1754 = call i32 @ammunition_le_integer(i32 noundef 4, ptr noundef %1752, ptr noundef %1753)
  %1755 = icmp ne i32 %1754, 0
  br i1 %1755, label %1757, label %1756

1756:                                             ; preds = %1747
  store i32 1, ptr %1, align 4
  br label %1757

1757:                                             ; preds = %1756, %1747
  %1758 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1759 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1758)
  %1760 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1761 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1760)
  %1762 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1763 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1764 = call i32 @ammunition_le_integer(i32 noundef 4, ptr noundef %1762, ptr noundef %1763)
  %1765 = icmp ne i32 %1764, 0
  br i1 %1765, label %1766, label %1767

1766:                                             ; preds = %1757
  store i32 1, ptr %1, align 4
  br label %1767

1767:                                             ; preds = %1766, %1757
  %1768 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1769 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1770 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1771 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1772 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1768, ptr noundef %1769, ptr noundef %1770, ptr noundef %1771, ptr noundef %1772)
  %1773 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1774 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.6, ptr noundef %1773)
  %1775 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1776 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1775)
  %1777 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1778 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1779 = call i32 @ammunition_le_unsigned_integer(i32 noundef 4, ptr noundef %1777, ptr noundef %1778)
  %1780 = icmp ne i32 %1779, 0
  br i1 %1780, label %1782, label %1781

1781:                                             ; preds = %1767
  store i32 1, ptr %1, align 4
  br label %1782

1782:                                             ; preds = %1781, %1767
  %1783 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1784 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1783)
  %1785 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1786 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1785)
  %1787 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1788 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1789 = call i32 @ammunition_le_unsigned_integer(i32 noundef 4, ptr noundef %1787, ptr noundef %1788)
  %1790 = icmp ne i32 %1789, 0
  br i1 %1790, label %1792, label %1791

1791:                                             ; preds = %1782
  store i32 1, ptr %1, align 4
  br label %1792

1792:                                             ; preds = %1791, %1782
  %1793 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1794 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.22, ptr noundef %1793)
  %1795 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1796 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1795)
  %1797 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1798 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1799 = call i32 @ammunition_le_unsigned_integer(i32 noundef 4, ptr noundef %1797, ptr noundef %1798)
  %1800 = icmp ne i32 %1799, 0
  br i1 %1800, label %1801, label %1802

1801:                                             ; preds = %1792
  store i32 1, ptr %1, align 4
  br label %1802

1802:                                             ; preds = %1801, %1792
  %1803 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1804 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1805 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1806 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1807 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1803, ptr noundef %1804, ptr noundef %1805, ptr noundef %1806, ptr noundef %1807)
  %1808 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1809 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.23, ptr noundef %1808)
  %1810 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1811 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_change_unsigned_integer_size(i32 noundef 4, ptr noundef %1810, i32 noundef 2, ptr noundef %1811)
  %1812 = load i32, ptr @ammunition_overflow_bit, align 4
  %1813 = icmp ne i32 %1812, 0
  br i1 %1813, label %1815, label %1814

1814:                                             ; preds = %1802
  store i32 1, ptr %1, align 4
  br label %1815

1815:                                             ; preds = %1814, %1802
  %1816 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1817 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.24, ptr noundef %1816)
  %1818 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1819 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_change_unsigned_integer_size(i32 noundef 4, ptr noundef %1818, i32 noundef 2, ptr noundef %1819)
  %1820 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1821 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1822 = call ptr @ammunition_integer_to_string(i32 noundef 2, ptr noundef %1820, ptr noundef %1821)
  %1823 = load i32, ptr @ammunition_overflow_bit, align 4
  %1824 = icmp ne i32 %1823, 0
  br i1 %1824, label %1829, label %1825

1825:                                             ; preds = %1815
  %1826 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1827 = call i32 @ammunition_strcmp(ptr noundef %1826, ptr noundef @.str.24)
  %1828 = icmp ne i32 %1827, 0
  br i1 %1828, label %1829, label %1830

1829:                                             ; preds = %1825, %1815
  store i32 1, ptr %1, align 4
  br label %1830

1830:                                             ; preds = %1829, %1825
  %1831 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1832 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.25, ptr noundef %1831)
  %1833 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1834 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_change_unsigned_integer_size(i32 noundef 4, ptr noundef %1833, i32 noundef 6, ptr noundef %1834)
  %1835 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1836 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1837 = call ptr @ammunition_integer_to_string(i32 noundef 6, ptr noundef %1835, ptr noundef %1836)
  %1838 = load i32, ptr @ammunition_overflow_bit, align 4
  %1839 = icmp ne i32 %1838, 0
  br i1 %1839, label %1844, label %1840

1840:                                             ; preds = %1830
  %1841 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1842 = call i32 @ammunition_strcmp(ptr noundef %1841, ptr noundef @.str.25)
  %1843 = icmp ne i32 %1842, 0
  br i1 %1843, label %1844, label %1845

1844:                                             ; preds = %1840, %1830
  store i32 1, ptr %1, align 4
  br label %1845

1845:                                             ; preds = %1844, %1840
  %1846 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1847 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1848 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1849 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1850 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1846, ptr noundef %1847, ptr noundef %1848, ptr noundef %1849, ptr noundef %1850)
  %1851 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1852 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.26, ptr noundef %1851)
  %1853 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1854 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_change_integer_size(i32 noundef 4, ptr noundef %1853, i32 noundef 2, ptr noundef %1854)
  %1855 = load i32, ptr @ammunition_overflow_bit, align 4
  %1856 = icmp ne i32 %1855, 0
  br i1 %1856, label %1858, label %1857

1857:                                             ; preds = %1845
  store i32 1, ptr %1, align 4
  br label %1858

1858:                                             ; preds = %1857, %1845
  %1859 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1860 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.27, ptr noundef %1859)
  %1861 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1862 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_change_integer_size(i32 noundef 4, ptr noundef %1861, i32 noundef 2, ptr noundef %1862)
  %1863 = load i32, ptr @ammunition_overflow_bit, align 4
  %1864 = icmp ne i32 %1863, 0
  br i1 %1864, label %1866, label %1865

1865:                                             ; preds = %1858
  store i32 1, ptr %1, align 4
  br label %1866

1866:                                             ; preds = %1865, %1858
  %1867 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1868 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.24, ptr noundef %1867)
  %1869 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1870 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_change_integer_size(i32 noundef 4, ptr noundef %1869, i32 noundef 2, ptr noundef %1870)
  %1871 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1872 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1873 = call ptr @ammunition_integer_to_string(i32 noundef 2, ptr noundef %1871, ptr noundef %1872)
  %1874 = load i32, ptr @ammunition_overflow_bit, align 4
  %1875 = icmp ne i32 %1874, 0
  br i1 %1875, label %1880, label %1876

1876:                                             ; preds = %1866
  %1877 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1878 = call i32 @ammunition_strcmp(ptr noundef %1877, ptr noundef @.str.24)
  %1879 = icmp ne i32 %1878, 0
  br i1 %1879, label %1880, label %1881

1880:                                             ; preds = %1876, %1866
  store i32 1, ptr %1, align 4
  br label %1881

1881:                                             ; preds = %1880, %1876
  %1882 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1883 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.28, ptr noundef %1882)
  %1884 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1885 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_change_integer_size(i32 noundef 4, ptr noundef %1884, i32 noundef 2, ptr noundef %1885)
  %1886 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1887 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1888 = call ptr @ammunition_integer_to_string(i32 noundef 2, ptr noundef %1886, ptr noundef %1887)
  %1889 = load i32, ptr @ammunition_overflow_bit, align 4
  %1890 = icmp ne i32 %1889, 0
  br i1 %1890, label %1895, label %1891

1891:                                             ; preds = %1881
  %1892 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1893 = call i32 @ammunition_strcmp(ptr noundef %1892, ptr noundef @.str.28)
  %1894 = icmp ne i32 %1893, 0
  br i1 %1894, label %1895, label %1896

1895:                                             ; preds = %1891, %1881
  store i32 1, ptr %1, align 4
  br label %1896

1896:                                             ; preds = %1895, %1891
  %1897 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1898 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.25, ptr noundef %1897)
  %1899 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1900 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_change_integer_size(i32 noundef 4, ptr noundef %1899, i32 noundef 6, ptr noundef %1900)
  %1901 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1902 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1903 = call ptr @ammunition_integer_to_string(i32 noundef 6, ptr noundef %1901, ptr noundef %1902)
  %1904 = load i32, ptr @ammunition_overflow_bit, align 4
  %1905 = icmp ne i32 %1904, 0
  br i1 %1905, label %1910, label %1906

1906:                                             ; preds = %1896
  %1907 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1908 = call i32 @ammunition_strcmp(ptr noundef %1907, ptr noundef @.str.25)
  %1909 = icmp ne i32 %1908, 0
  br i1 %1909, label %1910, label %1911

1910:                                             ; preds = %1906, %1896
  store i32 1, ptr %1, align 4
  br label %1911

1911:                                             ; preds = %1910, %1906
  %1912 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1913 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.29, ptr noundef %1912)
  %1914 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1915 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_change_integer_size(i32 noundef 4, ptr noundef %1914, i32 noundef 6, ptr noundef %1915)
  %1916 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  %1917 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1918 = call ptr @ammunition_integer_to_string(i32 noundef 6, ptr noundef %1916, ptr noundef %1917)
  %1919 = load i32, ptr @ammunition_overflow_bit, align 4
  %1920 = icmp ne i32 %1919, 0
  br i1 %1920, label %1925, label %1921

1921:                                             ; preds = %1911
  %1922 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1923 = call i32 @ammunition_strcmp(ptr noundef %1922, ptr noundef @.str.29)
  %1924 = icmp ne i32 %1923, 0
  br i1 %1924, label %1925, label %1926

1925:                                             ; preds = %1921, %1911
  store i32 1, ptr %1, align 4
  br label %1926

1926:                                             ; preds = %1925, %1921
  %1927 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1928 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1929 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1930 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1931 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1927, ptr noundef %1928, ptr noundef %1929, ptr noundef %1930, ptr noundef %1931)
  %1932 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1933 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1932)
  %1934 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1935 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1934)
  %1936 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1937 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1938 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_or(i32 noundef 4, ptr noundef %1936, ptr noundef %1937, ptr noundef %1938)
  %1939 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1940 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1941 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1939, ptr noundef %1940)
  %1942 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1943 = call i32 @ammunition_strcmp(ptr noundef %1942, ptr noundef @.str.7)
  %1944 = icmp ne i32 %1943, 0
  br i1 %1944, label %1945, label %1946

1945:                                             ; preds = %1926
  store i32 1, ptr %1, align 4
  br label %1946

1946:                                             ; preds = %1945, %1926
  %1947 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1948 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1947)
  %1949 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1950 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %1949)
  %1951 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1952 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1953 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_or(i32 noundef 4, ptr noundef %1951, ptr noundef %1952, ptr noundef %1953)
  %1954 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1955 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1956 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1954, ptr noundef %1955)
  %1957 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1958 = call i32 @ammunition_strcmp(ptr noundef %1957, ptr noundef @.str.7)
  %1959 = icmp ne i32 %1958, 0
  br i1 %1959, label %1960, label %1961

1960:                                             ; preds = %1946
  store i32 1, ptr %1, align 4
  br label %1961

1961:                                             ; preds = %1960, %1946
  %1962 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1963 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1962)
  %1964 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1965 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.30, ptr noundef %1964)
  %1966 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1967 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1968 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_or(i32 noundef 4, ptr noundef %1966, ptr noundef %1967, ptr noundef %1968)
  %1969 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1970 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1971 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1969, ptr noundef %1970)
  %1972 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1973 = call i32 @ammunition_strcmp(ptr noundef %1972, ptr noundef @.str.30)
  %1974 = icmp ne i32 %1973, 0
  br i1 %1974, label %1975, label %1976

1975:                                             ; preds = %1961
  store i32 1, ptr %1, align 4
  br label %1976

1976:                                             ; preds = %1975, %1961
  %1977 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1978 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1977)
  %1979 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1980 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.31, ptr noundef %1979)
  %1981 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1982 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1983 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_or(i32 noundef 4, ptr noundef %1981, ptr noundef %1982, ptr noundef %1983)
  %1984 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1985 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1986 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %1984, ptr noundef %1985)
  %1987 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1988 = call i32 @ammunition_strcmp(ptr noundef %1987, ptr noundef @.str.32)
  %1989 = icmp ne i32 %1988, 0
  br i1 %1989, label %1990, label %1991

1990:                                             ; preds = %1976
  store i32 1, ptr %1, align 4
  br label %1991

1991:                                             ; preds = %1990, %1976
  %1992 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %1993 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %1994 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1995 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %1996 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %1992, ptr noundef %1993, ptr noundef %1994, ptr noundef %1995, ptr noundef %1996)
  %1997 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %1998 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1997)
  %1999 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2000 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %1999)
  %2001 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2002 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2003 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_or(i32 noundef 4, ptr noundef %2001, ptr noundef %2002, ptr noundef %2003)
  %2004 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2005 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2006 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2004, ptr noundef %2005)
  %2007 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2008 = call i32 @ammunition_strcmp(ptr noundef %2007, ptr noundef @.str.7)
  %2009 = icmp ne i32 %2008, 0
  br i1 %2009, label %2010, label %2011

2010:                                             ; preds = %1991
  store i32 1, ptr %1, align 4
  br label %2011

2011:                                             ; preds = %2010, %1991
  %2012 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2013 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2012)
  %2014 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2015 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %2014)
  %2016 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2017 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2018 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_or(i32 noundef 4, ptr noundef %2016, ptr noundef %2017, ptr noundef %2018)
  %2019 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2020 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2021 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2019, ptr noundef %2020)
  %2022 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2023 = call i32 @ammunition_strcmp(ptr noundef %2022, ptr noundef @.str.7)
  %2024 = icmp ne i32 %2023, 0
  br i1 %2024, label %2025, label %2026

2025:                                             ; preds = %2011
  store i32 1, ptr %1, align 4
  br label %2026

2026:                                             ; preds = %2025, %2011
  %2027 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2028 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2027)
  %2029 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2030 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.12, ptr noundef %2029)
  %2031 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2032 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2033 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_or(i32 noundef 4, ptr noundef %2031, ptr noundef %2032, ptr noundef %2033)
  %2034 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2035 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2036 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2034, ptr noundef %2035)
  %2037 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2038 = call i32 @ammunition_strcmp(ptr noundef %2037, ptr noundef @.str.12)
  %2039 = icmp ne i32 %2038, 0
  br i1 %2039, label %2040, label %2041

2040:                                             ; preds = %2026
  store i32 1, ptr %1, align 4
  br label %2041

2041:                                             ; preds = %2040, %2026
  %2042 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2043 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2042)
  %2044 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2045 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.31, ptr noundef %2044)
  %2046 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2047 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2048 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_or(i32 noundef 4, ptr noundef %2046, ptr noundef %2047, ptr noundef %2048)
  %2049 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2050 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2051 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2049, ptr noundef %2050)
  %2052 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2053 = call i32 @ammunition_strcmp(ptr noundef %2052, ptr noundef @.str.32)
  %2054 = icmp ne i32 %2053, 0
  br i1 %2054, label %2055, label %2056

2055:                                             ; preds = %2041
  store i32 1, ptr %1, align 4
  br label %2056

2056:                                             ; preds = %2055, %2041
  %2057 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %2058 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2059 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2060 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2061 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %2057, ptr noundef %2058, ptr noundef %2059, ptr noundef %2060, ptr noundef %2061)
  %2062 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2063 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2062)
  %2064 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2065 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2064)
  %2066 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2067 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2068 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_and(i32 noundef 4, ptr noundef %2066, ptr noundef %2067, ptr noundef %2068)
  %2069 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2070 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2071 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2069, ptr noundef %2070)
  %2072 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2073 = call i32 @ammunition_strcmp(ptr noundef %2072, ptr noundef @.str.7)
  %2074 = icmp ne i32 %2073, 0
  br i1 %2074, label %2075, label %2076

2075:                                             ; preds = %2056
  store i32 1, ptr %1, align 4
  br label %2076

2076:                                             ; preds = %2075, %2056
  %2077 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2078 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2077)
  %2079 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2080 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %2079)
  %2081 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2082 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2083 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_and(i32 noundef 4, ptr noundef %2081, ptr noundef %2082, ptr noundef %2083)
  %2084 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2085 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2086 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2084, ptr noundef %2085)
  %2087 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2088 = call i32 @ammunition_strcmp(ptr noundef %2087, ptr noundef @.str.4)
  %2089 = icmp ne i32 %2088, 0
  br i1 %2089, label %2090, label %2091

2090:                                             ; preds = %2076
  store i32 1, ptr %1, align 4
  br label %2091

2091:                                             ; preds = %2090, %2076
  %2092 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2093 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2092)
  %2094 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2095 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.30, ptr noundef %2094)
  %2096 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2097 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2098 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_and(i32 noundef 4, ptr noundef %2096, ptr noundef %2097, ptr noundef %2098)
  %2099 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2100 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2101 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2099, ptr noundef %2100)
  %2102 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2103 = call i32 @ammunition_strcmp(ptr noundef %2102, ptr noundef @.str.7)
  %2104 = icmp ne i32 %2103, 0
  br i1 %2104, label %2105, label %2106

2105:                                             ; preds = %2091
  store i32 1, ptr %1, align 4
  br label %2106

2106:                                             ; preds = %2105, %2091
  %2107 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2108 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2107)
  %2109 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2110 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.31, ptr noundef %2109)
  %2111 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2112 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2113 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_unsigned_integer_and(i32 noundef 4, ptr noundef %2111, ptr noundef %2112, ptr noundef %2113)
  %2114 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2115 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2116 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2114, ptr noundef %2115)
  %2117 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2118 = call i32 @ammunition_strcmp(ptr noundef %2117, ptr noundef @.str.33)
  %2119 = icmp ne i32 %2118, 0
  br i1 %2119, label %2120, label %2121

2120:                                             ; preds = %2106
  store i32 1, ptr %1, align 4
  br label %2121

2121:                                             ; preds = %2120, %2106
  %2122 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %2123 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2124 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2125 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2126 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %2122, ptr noundef %2123, ptr noundef %2124, ptr noundef %2125, ptr noundef %2126)
  %2127 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2128 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2127)
  %2129 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2130 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2129)
  %2131 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2132 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2133 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_and(i32 noundef 4, ptr noundef %2131, ptr noundef %2132, ptr noundef %2133)
  %2134 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2135 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2136 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2134, ptr noundef %2135)
  %2137 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2138 = call i32 @ammunition_strcmp(ptr noundef %2137, ptr noundef @.str.7)
  %2139 = icmp ne i32 %2138, 0
  br i1 %2139, label %2140, label %2141

2140:                                             ; preds = %2121
  store i32 1, ptr %1, align 4
  br label %2141

2141:                                             ; preds = %2140, %2121
  %2142 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2143 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2142)
  %2144 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2145 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %2144)
  %2146 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2147 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2148 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_and(i32 noundef 4, ptr noundef %2146, ptr noundef %2147, ptr noundef %2148)
  %2149 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2150 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2151 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2149, ptr noundef %2150)
  %2152 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2153 = call i32 @ammunition_strcmp(ptr noundef %2152, ptr noundef @.str.4)
  %2154 = icmp ne i32 %2153, 0
  br i1 %2154, label %2155, label %2156

2155:                                             ; preds = %2141
  store i32 1, ptr %1, align 4
  br label %2156

2156:                                             ; preds = %2155, %2141
  %2157 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2158 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2157)
  %2159 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2160 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.12, ptr noundef %2159)
  %2161 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2162 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2163 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_and(i32 noundef 4, ptr noundef %2161, ptr noundef %2162, ptr noundef %2163)
  %2164 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2165 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2166 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2164, ptr noundef %2165)
  %2167 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2168 = call i32 @ammunition_strcmp(ptr noundef %2167, ptr noundef @.str.7)
  %2169 = icmp ne i32 %2168, 0
  br i1 %2169, label %2170, label %2171

2170:                                             ; preds = %2156
  store i32 1, ptr %1, align 4
  br label %2171

2171:                                             ; preds = %2170, %2156
  %2172 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2173 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2172)
  %2174 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2175 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.31, ptr noundef %2174)
  %2176 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2177 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2178 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  call void @ammunition_integer_and(i32 noundef 4, ptr noundef %2176, ptr noundef %2177, ptr noundef %2178)
  %2179 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2180 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2181 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2179, ptr noundef %2180)
  %2182 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2183 = call i32 @ammunition_strcmp(ptr noundef %2182, ptr noundef @.str.33)
  %2184 = icmp ne i32 %2183, 0
  br i1 %2184, label %2185, label %2186

2185:                                             ; preds = %2171
  store i32 1, ptr %1, align 4
  br label %2186

2186:                                             ; preds = %2185, %2171
  %2187 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %2188 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2189 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2190 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2191 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %2187, ptr noundef %2188, ptr noundef %2189, ptr noundef %2190, ptr noundef %2191)
  %2192 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2193 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2192)
  %2194 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2195 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_not(i32 noundef 4, ptr noundef %2194, ptr noundef %2195)
  %2196 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2197 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2198 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2196, ptr noundef %2197)
  %2199 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2200 = call i32 @ammunition_strcmp(ptr noundef %2199, ptr noundef @.str.34)
  %2201 = icmp ne i32 %2200, 0
  br i1 %2201, label %2202, label %2203

2202:                                             ; preds = %2186
  store i32 1, ptr %1, align 4
  br label %2203

2203:                                             ; preds = %2202, %2186
  %2204 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2205 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %2204)
  %2206 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2207 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_not(i32 noundef 4, ptr noundef %2206, ptr noundef %2207)
  %2208 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2209 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2210 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2208, ptr noundef %2209)
  %2211 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2212 = call i32 @ammunition_strcmp(ptr noundef %2211, ptr noundef @.str.30)
  %2213 = icmp ne i32 %2212, 0
  br i1 %2213, label %2214, label %2215

2214:                                             ; preds = %2203
  store i32 1, ptr %1, align 4
  br label %2215

2215:                                             ; preds = %2214, %2203
  %2216 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2217 = call ptr @ammunition_unsigned_integer_from_string(i32 noundef 4, ptr noundef @.str.30, ptr noundef %2216)
  %2218 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2219 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_unsigned_integer_not(i32 noundef 4, ptr noundef %2218, ptr noundef %2219)
  %2220 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2221 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2222 = call ptr @ammunition_unsigned_integer_to_string(i32 noundef 4, ptr noundef %2220, ptr noundef %2221)
  %2223 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2224 = call i32 @ammunition_strcmp(ptr noundef %2223, ptr noundef @.str.4)
  %2225 = icmp ne i32 %2224, 0
  br i1 %2225, label %2226, label %2227

2226:                                             ; preds = %2215
  store i32 1, ptr %1, align 4
  br label %2227

2227:                                             ; preds = %2226, %2215
  %2228 = getelementptr inbounds [20 x i8], ptr %3, i64 0, i64 0
  %2229 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2230 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2231 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %2232 = getelementptr inbounds [6 x i8], ptr %7, i64 0, i64 0
  call void @ammunition_reset_str_arithm(ptr noundef %2228, ptr noundef %2229, ptr noundef %2230, ptr noundef %2231, ptr noundef %2232)
  %2233 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2234 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.7, ptr noundef %2233)
  %2235 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2236 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_not(i32 noundef 4, ptr noundef %2235, ptr noundef %2236)
  %2237 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2238 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2239 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2237, ptr noundef %2238)
  %2240 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2241 = call i32 @ammunition_strcmp(ptr noundef %2240, ptr noundef @.str.35)
  %2242 = icmp ne i32 %2241, 0
  br i1 %2242, label %2243, label %2244

2243:                                             ; preds = %2227
  store i32 1, ptr %1, align 4
  br label %2244

2244:                                             ; preds = %2243, %2227
  %2245 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2246 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.4, ptr noundef %2245)
  %2247 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2248 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_not(i32 noundef 4, ptr noundef %2247, ptr noundef %2248)
  %2249 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2250 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2251 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2249, ptr noundef %2250)
  %2252 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2253 = call i32 @ammunition_strcmp(ptr noundef %2252, ptr noundef @.str.12)
  %2254 = icmp ne i32 %2253, 0
  br i1 %2254, label %2255, label %2256

2255:                                             ; preds = %2244
  store i32 1, ptr %1, align 4
  br label %2256

2256:                                             ; preds = %2255, %2244
  %2257 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2258 = call ptr @ammunition_integer_from_string(i32 noundef 4, ptr noundef @.str.12, ptr noundef %2257)
  %2259 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2260 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  call void @ammunition_integer_not(i32 noundef 4, ptr noundef %2259, ptr noundef %2260)
  %2261 = getelementptr inbounds [4 x i8], ptr %5, i64 0, i64 0
  %2262 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2263 = call ptr @ammunition_integer_to_string(i32 noundef 4, ptr noundef %2261, ptr noundef %2262)
  %2264 = getelementptr inbounds [20 x i8], ptr %4, i64 0, i64 0
  %2265 = call i32 @ammunition_strcmp(ptr noundef %2264, ptr noundef @.str.4)
  %2266 = icmp ne i32 %2265, 0
  br i1 %2266, label %2267, label %2268

2267:                                             ; preds = %2256
  store i32 1, ptr %1, align 4
  br label %2268

2268:                                             ; preds = %2267, %2256
  %2269 = load i32, ptr %1, align 4
  ret i32 %2269
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_init() #0 {
  store i32 0, ptr @ammunition_result, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_return() #0 {
  %1 = load i32, ptr @ammunition_result, align 4
  ret i32 %1
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_main() #0 {
  %1 = call i32 @ammunition_bits_test()
  %2 = load i32, ptr @ammunition_result, align 4
  %3 = or i32 %2, %1
  store i32 %3, ptr @ammunition_result, align 4
  %4 = call i32 @ammunition_arithm_test()
  %5 = load i32, ptr @ammunition_result, align 4
  %6 = or i32 %5, %4
  store i32 %6, ptr @ammunition_result, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @ammunition_init()
  call void @ammunition_main()
  %2 = call i32 @ammunition_return()
  ret i32 %2
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local signext i8 @ammunition_isdigit(i8 noundef zeroext %0) #0 {
  %2 = alloca i8, align 1
  %3 = alloca i8, align 1
  store i8 %0, ptr %3, align 1
  %4 = load i8, ptr %3, align 1
  %5 = zext i8 %4 to i32
  %6 = icmp sge i32 %5, 48
  %7 = zext i1 %6 to i32
  %8 = load i8, ptr %3, align 1
  %9 = zext i8 %8 to i32
  %10 = icmp sle i32 %9, 57
  %11 = zext i1 %10 to i32
  %12 = and i32 %7, %11
  %13 = icmp ne i32 %12, 0
  br i1 %13, label %14, label %15

14:                                               ; preds = %1
  store i8 1, ptr %2, align 1
  br label %16

15:                                               ; preds = %1
  store i8 0, ptr %2, align 1
  br label %16

16:                                               ; preds = %15, %14
  %17 = load i8, ptr %2, align 1
  ret i8 %17
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_isspace(i32 noundef %0) #0 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  %3 = load i32, ptr %2, align 4
  %4 = icmp eq i32 %3, 32
  %5 = zext i1 %4 to i32
  %6 = load i32, ptr %2, align 4
  %7 = icmp eq i32 %6, 9
  %8 = zext i1 %7 to i32
  %9 = or i32 %5, %8
  %10 = load i32, ptr %2, align 4
  %11 = icmp eq i32 %10, 10
  %12 = zext i1 %11 to i32
  %13 = or i32 %9, %12
  %14 = load i32, ptr %2, align 4
  %15 = icmp eq i32 %14, 13
  %16 = zext i1 %15 to i32
  %17 = or i32 %13, %16
  ret i32 %17
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_memcpy(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store i32 %2, ptr %6, align 4
  store i32 0, ptr %7, align 4
  br label %8

8:                                                ; preds = %22, %3
  %9 = load i32, ptr %7, align 4
  %10 = load i32, ptr %6, align 4
  %11 = icmp ult i32 %9, %10
  br i1 %11, label %12, label %25

12:                                               ; preds = %8
  %13 = load ptr, ptr %5, align 8
  %14 = load i32, ptr %7, align 4
  %15 = zext i32 %14 to i64
  %16 = getelementptr inbounds i8, ptr %13, i64 %15
  %17 = load i8, ptr %16, align 1
  %18 = load ptr, ptr %4, align 8
  %19 = load i32, ptr %7, align 4
  %20 = zext i32 %19 to i64
  %21 = getelementptr inbounds i8, ptr %18, i64 %20
  store i8 %17, ptr %21, align 1
  br label %22

22:                                               ; preds = %12
  %23 = load i32, ptr %7, align 4
  %24 = add i32 %23, 1
  store i32 %24, ptr %7, align 4
  br label %8, !llvm.loop !36

25:                                               ; preds = %8
  %26 = load ptr, ptr %4, align 8
  ret ptr %26
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_memset(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store i32 %1, ptr %5, align 4
  store i32 %2, ptr %6, align 4
  store i32 0, ptr %7, align 4
  br label %8

8:                                                ; preds = %19, %3
  %9 = load i32, ptr %7, align 4
  %10 = load i32, ptr %6, align 4
  %11 = icmp ult i32 %9, %10
  br i1 %11, label %12, label %22

12:                                               ; preds = %8
  %13 = load i32, ptr %5, align 4
  %14 = trunc i32 %13 to i8
  %15 = load ptr, ptr %4, align 8
  %16 = load i32, ptr %7, align 4
  %17 = zext i32 %16 to i64
  %18 = getelementptr inbounds i8, ptr %15, i64 %17
  store i8 %14, ptr %18, align 1
  br label %19

19:                                               ; preds = %12
  %20 = load i32, ptr %7, align 4
  %21 = add i32 %20, 1
  store i32 %21, ptr %7, align 4
  br label %8, !llvm.loop !37

22:                                               ; preds = %8
  %23 = load ptr, ptr %4, align 8
  ret ptr %23
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_memcmp(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  %10 = load ptr, ptr %5, align 8
  store ptr %10, ptr %8, align 8
  %11 = load ptr, ptr %6, align 8
  store ptr %11, ptr %9, align 8
  br label %12

12:                                               ; preds = %37, %3
  %13 = load i32, ptr %7, align 4
  %14 = add i32 %13, -1
  store i32 %14, ptr %7, align 4
  %15 = icmp ne i32 %13, 0
  br i1 %15, label %16, label %38

16:                                               ; preds = %12
  %17 = load ptr, ptr %8, align 8
  %18 = load i8, ptr %17, align 1
  %19 = zext i8 %18 to i32
  %20 = load ptr, ptr %9, align 8
  %21 = load i8, ptr %20, align 1
  %22 = zext i8 %21 to i32
  %23 = icmp ne i32 %19, %22
  br i1 %23, label %24, label %32

24:                                               ; preds = %16
  %25 = load ptr, ptr %8, align 8
  %26 = load i8, ptr %25, align 1
  %27 = zext i8 %26 to i32
  %28 = load ptr, ptr %9, align 8
  %29 = load i8, ptr %28, align 1
  %30 = zext i8 %29 to i32
  %31 = sub nsw i32 %27, %30
  store i32 %31, ptr %4, align 4
  br label %39

32:                                               ; preds = %16
  %33 = load ptr, ptr %8, align 8
  %34 = getelementptr inbounds i8, ptr %33, i32 1
  store ptr %34, ptr %8, align 8
  %35 = load ptr, ptr %9, align 8
  %36 = getelementptr inbounds i8, ptr %35, i32 1
  store ptr %36, ptr %9, align 8
  br label %37

37:                                               ; preds = %32
  br label %12, !llvm.loop !38

38:                                               ; preds = %12
  store i32 0, ptr %4, align 4
  br label %39

39:                                               ; preds = %38, %24
  %40 = load i32, ptr %4, align 4
  ret i32 %40
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_memmove(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  %9 = load ptr, ptr %5, align 8
  %10 = load ptr, ptr %6, align 8
  %11 = icmp ult ptr %9, %10
  br i1 %11, label %12, label %19

12:                                               ; preds = %3
  %13 = load ptr, ptr %5, align 8
  %14 = load i32, ptr %7, align 4
  %15 = zext i32 %14 to i64
  %16 = getelementptr inbounds i8, ptr %13, i64 %15
  %17 = load ptr, ptr %6, align 8
  %18 = icmp ule ptr %16, %17
  br i1 %18, label %30, label %19

19:                                               ; preds = %12, %3
  %20 = load ptr, ptr %6, align 8
  %21 = load ptr, ptr %5, align 8
  %22 = icmp ult ptr %20, %21
  br i1 %22, label %23, label %35

23:                                               ; preds = %19
  %24 = load ptr, ptr %6, align 8
  %25 = load i32, ptr %7, align 4
  %26 = zext i32 %25 to i64
  %27 = getelementptr inbounds i8, ptr %24, i64 %26
  %28 = load ptr, ptr %5, align 8
  %29 = icmp ule ptr %27, %28
  br i1 %29, label %30, label %35

30:                                               ; preds = %23, %12
  %31 = load ptr, ptr %5, align 8
  %32 = load ptr, ptr %6, align 8
  %33 = load i32, ptr %7, align 4
  %34 = call ptr @ammunition_memcpy(ptr noundef %31, ptr noundef %32, i32 noundef %33)
  store ptr %34, ptr %4, align 8
  br label %87

35:                                               ; preds = %23, %19
  %36 = load ptr, ptr %5, align 8
  %37 = load ptr, ptr %6, align 8
  %38 = icmp ult ptr %36, %37
  br i1 %38, label %39, label %65

39:                                               ; preds = %35
  %40 = load ptr, ptr %5, align 8
  %41 = load i32, ptr %7, align 4
  %42 = zext i32 %41 to i64
  %43 = getelementptr inbounds i8, ptr %40, i64 %42
  %44 = load ptr, ptr %6, align 8
  %45 = icmp ugt ptr %43, %44
  br i1 %45, label %46, label %65

46:                                               ; preds = %39
  store i32 0, ptr %8, align 4
  br label %47

47:                                               ; preds = %61, %46
  %48 = load i32, ptr %8, align 4
  %49 = load i32, ptr %7, align 4
  %50 = icmp ult i32 %48, %49
  br i1 %50, label %51, label %64

51:                                               ; preds = %47
  %52 = load ptr, ptr %6, align 8
  %53 = load i32, ptr %8, align 4
  %54 = sext i32 %53 to i64
  %55 = getelementptr inbounds i8, ptr %52, i64 %54
  %56 = load i8, ptr %55, align 1
  %57 = load ptr, ptr %5, align 8
  %58 = load i32, ptr %8, align 4
  %59 = sext i32 %58 to i64
  %60 = getelementptr inbounds i8, ptr %57, i64 %59
  store i8 %56, ptr %60, align 1
  br label %61

61:                                               ; preds = %51
  %62 = load i32, ptr %8, align 4
  %63 = add nsw i32 %62, 1
  store i32 %63, ptr %8, align 4
  br label %47, !llvm.loop !39

64:                                               ; preds = %47
  br label %85

65:                                               ; preds = %39, %35
  %66 = load i32, ptr %7, align 4
  %67 = sub i32 %66, 1
  store i32 %67, ptr %8, align 4
  br label %68

68:                                               ; preds = %81, %65
  %69 = load i32, ptr %8, align 4
  %70 = icmp sge i32 %69, 0
  br i1 %70, label %71, label %84

71:                                               ; preds = %68
  %72 = load ptr, ptr %6, align 8
  %73 = load i32, ptr %8, align 4
  %74 = sext i32 %73 to i64
  %75 = getelementptr inbounds i8, ptr %72, i64 %74
  %76 = load i8, ptr %75, align 1
  %77 = load ptr, ptr %5, align 8
  %78 = load i32, ptr %8, align 4
  %79 = sext i32 %78 to i64
  %80 = getelementptr inbounds i8, ptr %77, i64 %79
  store i8 %76, ptr %80, align 1
  br label %81

81:                                               ; preds = %71
  %82 = load i32, ptr %8, align 4
  %83 = add nsw i32 %82, -1
  store i32 %83, ptr %8, align 4
  br label %68, !llvm.loop !40

84:                                               ; preds = %68
  br label %85

85:                                               ; preds = %84, %64
  %86 = load ptr, ptr %5, align 8
  store ptr %86, ptr %4, align 8
  br label %87

87:                                               ; preds = %85, %30
  %88 = load ptr, ptr %4, align 8
  ret ptr %88
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_strcmp(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  br label %5

5:                                                ; preds = %20, %2
  %6 = load ptr, ptr %3, align 8
  %7 = load i8, ptr %6, align 1
  %8 = sext i8 %7 to i32
  %9 = icmp ne i32 %8, 0
  br i1 %9, label %10, label %18

10:                                               ; preds = %5
  %11 = load ptr, ptr %3, align 8
  %12 = load i8, ptr %11, align 1
  %13 = sext i8 %12 to i32
  %14 = load ptr, ptr %4, align 8
  %15 = load i8, ptr %14, align 1
  %16 = sext i8 %15 to i32
  %17 = icmp eq i32 %13, %16
  br label %18

18:                                               ; preds = %10, %5
  %19 = phi i1 [ false, %5 ], [ %17, %10 ]
  br i1 %19, label %20, label %25

20:                                               ; preds = %18
  %21 = load ptr, ptr %3, align 8
  %22 = getelementptr inbounds i8, ptr %21, i32 1
  store ptr %22, ptr %3, align 8
  %23 = load ptr, ptr %4, align 8
  %24 = getelementptr inbounds i8, ptr %23, i32 1
  store ptr %24, ptr %4, align 8
  br label %5, !llvm.loop !41

25:                                               ; preds = %18
  %26 = load ptr, ptr %3, align 8
  %27 = load i8, ptr %26, align 1
  %28 = zext i8 %27 to i32
  %29 = load ptr, ptr %4, align 8
  %30 = load i8, ptr %29, align 1
  %31 = zext i8 %30 to i32
  %32 = sub nsw i32 %28, %31
  ret i32 %32
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_atoi(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %3, align 4
  %6 = load ptr, ptr %2, align 8
  %7 = getelementptr inbounds i8, ptr %6, i64 0
  %8 = load i8, ptr %7, align 1
  %9 = sext i8 %8 to i32
  %10 = icmp eq i32 %9, 45
  %11 = zext i1 %10 to i64
  %12 = select i1 %10, i32 -1, i32 1
  store i32 %12, ptr %4, align 4
  store i32 0, ptr %5, align 4
  %13 = load ptr, ptr %2, align 8
  %14 = getelementptr inbounds i8, ptr %13, i64 0
  %15 = load i8, ptr %14, align 1
  %16 = sext i8 %15 to i32
  %17 = icmp eq i32 %16, 45
  br i1 %17, label %24, label %18

18:                                               ; preds = %1
  %19 = load ptr, ptr %2, align 8
  %20 = getelementptr inbounds i8, ptr %19, i64 0
  %21 = load i8, ptr %20, align 1
  %22 = sext i8 %21 to i32
  %23 = icmp eq i32 %22, 43
  br i1 %23, label %24, label %27

24:                                               ; preds = %18, %1
  %25 = load i32, ptr %5, align 4
  %26 = add nsw i32 %25, 1
  store i32 %26, ptr %5, align 4
  br label %27

27:                                               ; preds = %24, %18
  br label %28

28:                                               ; preds = %41, %27
  %29 = load i32, ptr %3, align 4
  %30 = mul nsw i32 %29, 10
  store i32 %30, ptr %3, align 4
  %31 = load ptr, ptr %2, align 8
  %32 = load i32, ptr %5, align 4
  %33 = add nsw i32 %32, 1
  store i32 %33, ptr %5, align 4
  %34 = sext i32 %32 to i64
  %35 = getelementptr inbounds i8, ptr %31, i64 %34
  %36 = load i8, ptr %35, align 1
  %37 = sext i8 %36 to i32
  %38 = sub nsw i32 %37, 48
  %39 = load i32, ptr %3, align 4
  %40 = add nsw i32 %39, %38
  store i32 %40, ptr %3, align 4
  br label %41

41:                                               ; preds = %28
  %42 = load ptr, ptr %2, align 8
  %43 = load i32, ptr %5, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds i8, ptr %42, i64 %44
  %46 = load i8, ptr %45, align 1
  %47 = sext i8 %46 to i32
  %48 = icmp ne i32 %47, 0
  br i1 %48, label %28, label %49, !llvm.loop !42

49:                                               ; preds = %41
  %50 = load i32, ptr %4, align 4
  %51 = load i32, ptr %3, align 4
  %52 = mul nsw i32 %50, %51
  ret i32 %52
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_sprintf_d(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i8, align 1
  %6 = alloca i8, align 1
  %7 = alloca i64, align 8
  store ptr %0, ptr %3, align 8
  store i32 %1, ptr %4, align 4
  store i8 0, ptr %5, align 1
  store i8 0, ptr %6, align 1
  %8 = load i32, ptr %4, align 4
  %9 = sext i32 %8 to i64
  store i64 %9, ptr %7, align 8
  br label %10

10:                                               ; preds = %15, %2
  %11 = load i8, ptr %5, align 1
  %12 = add i8 %11, 1
  store i8 %12, ptr %5, align 1
  %13 = load i64, ptr %7, align 8
  %14 = sdiv i64 %13, 10
  store i64 %14, ptr %7, align 8
  br label %15

15:                                               ; preds = %10
  %16 = load i64, ptr %7, align 8
  %17 = icmp ne i64 %16, 0
  br i1 %17, label %10, label %18, !llvm.loop !43

18:                                               ; preds = %15
  %19 = load i8, ptr %5, align 1
  store i8 %19, ptr %6, align 1
  %20 = load i32, ptr %4, align 4
  %21 = icmp slt i32 %20, 0
  br i1 %21, label %22, label %27

22:                                               ; preds = %18
  %23 = load i8, ptr %6, align 1
  %24 = add i8 %23, 1
  store i8 %24, ptr %6, align 1
  %25 = load ptr, ptr %3, align 8
  %26 = getelementptr inbounds i8, ptr %25, i64 0
  store i8 45, ptr %26, align 1
  br label %27

27:                                               ; preds = %22, %18
  %28 = load ptr, ptr %3, align 8
  %29 = load i8, ptr %6, align 1
  %30 = zext i8 %29 to i64
  %31 = getelementptr inbounds i8, ptr %28, i64 %30
  store i8 0, ptr %31, align 1
  %32 = load i32, ptr %4, align 4
  %33 = sext i32 %32 to i64
  store i64 %33, ptr %7, align 8
  br label %34

34:                                               ; preds = %54, %27
  %35 = load i64, ptr %7, align 8
  %36 = icmp sge i64 %35, 0
  br i1 %36, label %37, label %39

37:                                               ; preds = %34
  %38 = load i64, ptr %7, align 8
  br label %42

39:                                               ; preds = %34
  %40 = load i64, ptr %7, align 8
  %41 = sub nsw i64 0, %40
  br label %42

42:                                               ; preds = %39, %37
  %43 = phi i64 [ %38, %37 ], [ %41, %39 ]
  %44 = srem i64 %43, 10
  %45 = add nsw i64 48, %44
  %46 = trunc i64 %45 to i8
  %47 = load ptr, ptr %3, align 8
  %48 = load i8, ptr %6, align 1
  %49 = add i8 %48, -1
  store i8 %49, ptr %6, align 1
  %50 = zext i8 %49 to i64
  %51 = getelementptr inbounds i8, ptr %47, i64 %50
  store i8 %46, ptr %51, align 1
  %52 = load i64, ptr %7, align 8
  %53 = sdiv i64 %52, 10
  store i64 %53, ptr %7, align 8
  br label %54

54:                                               ; preds = %42
  %55 = load i64, ptr %7, align 8
  %56 = icmp ne i64 %55, 0
  br i1 %56, label %34, label %57, !llvm.loop !44

57:                                               ; preds = %54
  %58 = load i8, ptr %5, align 1
  %59 = sext i8 %58 to i32
  %60 = load i32, ptr %4, align 4
  %61 = icmp slt i32 %60, 0
  %62 = zext i1 %61 to i64
  %63 = select i1 %61, i32 1, i32 0
  %64 = add nsw i32 %59, %63
  ret i32 %64
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_sprintf_u(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i8, align 1
  %6 = alloca i8, align 1
  %7 = alloca i64, align 8
  store ptr %0, ptr %3, align 8
  store i32 %1, ptr %4, align 4
  store i8 0, ptr %5, align 1
  store i8 0, ptr %6, align 1
  %8 = load i32, ptr %4, align 4
  %9 = zext i32 %8 to i64
  store i64 %9, ptr %7, align 8
  br label %10

10:                                               ; preds = %15, %2
  %11 = load i8, ptr %5, align 1
  %12 = add i8 %11, 1
  store i8 %12, ptr %5, align 1
  %13 = load i64, ptr %7, align 8
  %14 = udiv i64 %13, 10
  store i64 %14, ptr %7, align 8
  br label %15

15:                                               ; preds = %10
  %16 = load i64, ptr %7, align 8
  %17 = icmp ne i64 %16, 0
  br i1 %17, label %10, label %18, !llvm.loop !45

18:                                               ; preds = %15
  %19 = load i8, ptr %5, align 1
  store i8 %19, ptr %6, align 1
  %20 = load ptr, ptr %3, align 8
  %21 = load i8, ptr %6, align 1
  %22 = zext i8 %21 to i64
  %23 = getelementptr inbounds i8, ptr %20, i64 %22
  store i8 0, ptr %23, align 1
  %24 = load i32, ptr %4, align 4
  %25 = zext i32 %24 to i64
  store i64 %25, ptr %7, align 8
  br label %26

26:                                               ; preds = %38, %18
  %27 = load i64, ptr %7, align 8
  %28 = urem i64 %27, 10
  %29 = add i64 48, %28
  %30 = trunc i64 %29 to i8
  %31 = load ptr, ptr %3, align 8
  %32 = load i8, ptr %6, align 1
  %33 = add i8 %32, -1
  store i8 %33, ptr %6, align 1
  %34 = zext i8 %33 to i64
  %35 = getelementptr inbounds i8, ptr %31, i64 %34
  store i8 %30, ptr %35, align 1
  %36 = load i64, ptr %7, align 8
  %37 = udiv i64 %36, 10
  store i64 %37, ptr %7, align 8
  br label %38

38:                                               ; preds = %26
  %39 = load i64, ptr %7, align 8
  %40 = icmp ne i64 %39, 0
  br i1 %40, label %26, label %41, !llvm.loop !46

41:                                               ; preds = %38
  %42 = load i8, ptr %5, align 1
  %43 = sext i8 %42 to i32
  ret i32 %43
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_add_unsigned_integer_without_overflow_reaction(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %12 = load i32, ptr %5, align 4
  %13 = sub nsw i32 %12, 1
  store i32 %13, ptr %9, align 4
  store i32 0, ptr %10, align 4
  br label %14

14:                                               ; preds = %46, %4
  %15 = load i32, ptr %9, align 4
  %16 = icmp sge i32 %15, 0
  br i1 %16, label %17, label %49

17:                                               ; preds = %14
  %18 = load ptr, ptr %6, align 8
  %19 = load i32, ptr %9, align 4
  %20 = sext i32 %19 to i64
  %21 = getelementptr inbounds i8, ptr %18, i64 %20
  %22 = load i8, ptr %21, align 1
  %23 = zext i8 %22 to i32
  %24 = load ptr, ptr %7, align 8
  %25 = load i32, ptr %9, align 4
  %26 = sext i32 %25 to i64
  %27 = getelementptr inbounds i8, ptr %24, i64 %26
  %28 = load i8, ptr %27, align 1
  %29 = zext i8 %28 to i32
  %30 = add nsw i32 %23, %29
  %31 = load i32, ptr %10, align 4
  %32 = add nsw i32 %30, %31
  store i32 %32, ptr %11, align 4
  %33 = load i32, ptr %11, align 4
  %34 = icmp ugt i32 %33, 255
  br i1 %34, label %35, label %38

35:                                               ; preds = %17
  %36 = load i32, ptr %11, align 4
  %37 = sub i32 %36, 256
  store i32 %37, ptr %11, align 4
  store i32 1, ptr %10, align 4
  br label %39

38:                                               ; preds = %17
  store i32 0, ptr %10, align 4
  br label %39

39:                                               ; preds = %38, %35
  %40 = load i32, ptr %11, align 4
  %41 = trunc i32 %40 to i8
  %42 = load ptr, ptr %8, align 8
  %43 = load i32, ptr %9, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds i8, ptr %42, i64 %44
  store i8 %41, ptr %45, align 1
  br label %46

46:                                               ; preds = %39
  %47 = load i32, ptr %9, align 4
  %48 = add nsw i32 %47, -1
  store i32 %48, ptr %9, align 4
  br label %14, !llvm.loop !47

49:                                               ; preds = %14
  %50 = load i32, ptr %10, align 4
  %51 = icmp ne i32 %50, 0
  %52 = zext i1 %51 to i32
  ret i32 %52
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_subtract_unsigned_integer_without_overflow_reaction(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %12 = load i32, ptr %5, align 4
  %13 = sub nsw i32 %12, 1
  store i32 %13, ptr %9, align 4
  store i32 0, ptr %10, align 4
  br label %14

14:                                               ; preds = %46, %4
  %15 = load i32, ptr %9, align 4
  %16 = icmp sge i32 %15, 0
  br i1 %16, label %17, label %49

17:                                               ; preds = %14
  %18 = load ptr, ptr %6, align 8
  %19 = load i32, ptr %9, align 4
  %20 = sext i32 %19 to i64
  %21 = getelementptr inbounds i8, ptr %18, i64 %20
  %22 = load i8, ptr %21, align 1
  %23 = zext i8 %22 to i32
  %24 = load ptr, ptr %7, align 8
  %25 = load i32, ptr %9, align 4
  %26 = sext i32 %25 to i64
  %27 = getelementptr inbounds i8, ptr %24, i64 %26
  %28 = load i8, ptr %27, align 1
  %29 = zext i8 %28 to i32
  %30 = sub nsw i32 %23, %29
  %31 = load i32, ptr %10, align 4
  %32 = sub nsw i32 %30, %31
  store i32 %32, ptr %11, align 4
  %33 = load i32, ptr %11, align 4
  %34 = icmp slt i32 %33, 0
  br i1 %34, label %35, label %38

35:                                               ; preds = %17
  %36 = load i32, ptr %11, align 4
  %37 = add nsw i32 %36, 256
  store i32 %37, ptr %11, align 4
  store i32 1, ptr %10, align 4
  br label %39

38:                                               ; preds = %17
  store i32 0, ptr %10, align 4
  br label %39

39:                                               ; preds = %38, %35
  %40 = load i32, ptr %11, align 4
  %41 = trunc i32 %40 to i8
  %42 = load ptr, ptr %8, align 8
  %43 = load i32, ptr %9, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds i8, ptr %42, i64 %44
  store i8 %41, ptr %45, align 1
  br label %46

46:                                               ; preds = %39
  %47 = load i32, ptr %9, align 4
  %48 = add nsw i32 %47, -1
  store i32 %48, ptr %9, align 4
  br label %14, !llvm.loop !48

49:                                               ; preds = %14
  %50 = load i32, ptr %10, align 4
  %51 = icmp ne i32 %50, 0
  %52 = zext i1 %51 to i32
  ret i32 %52
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_make_complementary_code(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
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
  %11 = sub nsw i32 %10, 1
  store i32 %11, ptr %7, align 4
  store i32 0, ptr %8, align 4
  br label %12

12:                                               ; preds = %38, %3
  %13 = load i32, ptr %7, align 4
  %14 = icmp sge i32 %13, 0
  br i1 %14, label %15, label %41

15:                                               ; preds = %12
  %16 = load ptr, ptr %5, align 8
  %17 = load i32, ptr %7, align 4
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds i8, ptr %16, i64 %18
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = sub nsw i32 0, %21
  %23 = load i32, ptr %8, align 4
  %24 = sub nsw i32 %22, %23
  store i32 %24, ptr %9, align 4
  %25 = load i32, ptr %9, align 4
  %26 = icmp ne i32 %25, 0
  br i1 %26, label %27, label %30

27:                                               ; preds = %15
  %28 = load i32, ptr %9, align 4
  %29 = add nsw i32 %28, 256
  store i32 %29, ptr %9, align 4
  store i32 1, ptr %8, align 4
  br label %31

30:                                               ; preds = %15
  store i32 0, ptr %8, align 4
  br label %31

31:                                               ; preds = %30, %27
  %32 = load i32, ptr %9, align 4
  %33 = trunc i32 %32 to i8
  %34 = load ptr, ptr %6, align 8
  %35 = load i32, ptr %7, align 4
  %36 = sext i32 %35 to i64
  %37 = getelementptr inbounds i8, ptr %34, i64 %36
  store i8 %33, ptr %37, align 1
  br label %38

38:                                               ; preds = %31
  %39 = load i32, ptr %7, align 4
  %40 = add nsw i32 %39, -1
  store i32 %40, ptr %7, align 4
  br label %12, !llvm.loop !49

41:                                               ; preds = %12
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_multiply_unsigned_integer_by_digit_without_overflow_reaction(i32 noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store i32 %2, ptr %6, align 4
  %10 = load i32, ptr %4, align 4
  %11 = sub nsw i32 %10, 1
  store i32 %11, ptr %7, align 4
  store i32 0, ptr %8, align 4
  br label %12

12:                                               ; preds = %41, %3
  %13 = load i32, ptr %7, align 4
  %14 = icmp sge i32 %13, 0
  br i1 %14, label %15, label %44

15:                                               ; preds = %12
  %16 = load ptr, ptr %5, align 8
  %17 = load i32, ptr %7, align 4
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds i8, ptr %16, i64 %18
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = load i32, ptr %6, align 4
  %23 = mul i32 %21, %22
  %24 = load i32, ptr %8, align 4
  %25 = add i32 %23, %24
  store i32 %25, ptr %9, align 4
  %26 = load i32, ptr %9, align 4
  %27 = icmp ugt i32 %26, 255
  br i1 %27, label %28, label %33

28:                                               ; preds = %15
  %29 = load i32, ptr %9, align 4
  %30 = udiv i32 %29, 256
  store i32 %30, ptr %8, align 4
  %31 = load i32, ptr %9, align 4
  %32 = urem i32 %31, 256
  store i32 %32, ptr %9, align 4
  br label %34

33:                                               ; preds = %15
  store i32 0, ptr %8, align 4
  br label %34

34:                                               ; preds = %33, %28
  %35 = load i32, ptr %9, align 4
  %36 = trunc i32 %35 to i8
  %37 = load ptr, ptr %5, align 8
  %38 = load i32, ptr %7, align 4
  %39 = sext i32 %38 to i64
  %40 = getelementptr inbounds i8, ptr %37, i64 %39
  store i8 %36, ptr %40, align 1
  br label %41

41:                                               ; preds = %34
  %42 = load i32, ptr %7, align 4
  %43 = add nsw i32 %42, -1
  store i32 %43, ptr %7, align 4
  br label %12, !llvm.loop !50

44:                                               ; preds = %12
  %45 = load i32, ptr %8, align 4
  %46 = icmp ne i32 %45, 0
  %47 = zext i1 %46 to i32
  ret i32 %47
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_arithmetic_overflow_reaction() #0 {
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_arithmetic_unsigned_overflow_reaction() #0 {
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_add_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %9 = load i32, ptr %5, align 4
  %10 = load ptr, ptr %6, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load ptr, ptr %8, align 8
  %13 = call i32 @ammunition_add_unsigned_integer_without_overflow_reaction(i32 noundef %9, ptr noundef %10, ptr noundef %11, ptr noundef %12)
  store i32 %13, ptr @ammunition_overflow_bit, align 4
  %14 = load i32, ptr @ammunition_overflow_bit, align 4
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %17

16:                                               ; preds = %4
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %17

17:                                               ; preds = %16, %4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_add_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %11 = load ptr, ptr %6, align 8
  %12 = load i8, ptr %11, align 1
  %13 = zext i8 %12 to i32
  %14 = ashr i32 %13, 7
  store i32 %14, ptr %9, align 4
  %15 = load ptr, ptr %6, align 8
  %16 = load i8, ptr %15, align 1
  %17 = zext i8 %16 to i32
  %18 = ashr i32 %17, 7
  %19 = load ptr, ptr %7, align 8
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = ashr i32 %21, 7
  %23 = icmp eq i32 %18, %22
  %24 = zext i1 %23 to i32
  store i32 %24, ptr %10, align 4
  %25 = load i32, ptr %5, align 4
  %26 = load ptr, ptr %6, align 8
  %27 = load ptr, ptr %7, align 8
  %28 = load ptr, ptr %8, align 8
  %29 = call i32 @ammunition_add_unsigned_integer_without_overflow_reaction(i32 noundef %25, ptr noundef %26, ptr noundef %27, ptr noundef %28)
  %30 = load i32, ptr %10, align 4
  %31 = icmp ne i32 %30, 0
  br i1 %31, label %32, label %39

32:                                               ; preds = %4
  %33 = load i32, ptr %9, align 4
  %34 = load ptr, ptr %8, align 8
  %35 = load i8, ptr %34, align 1
  %36 = zext i8 %35 to i32
  %37 = ashr i32 %36, 7
  %38 = icmp ne i32 %33, %37
  br label %39

39:                                               ; preds = %32, %4
  %40 = phi i1 [ false, %4 ], [ %38, %32 ]
  %41 = zext i1 %40 to i32
  store i32 %41, ptr @ammunition_overflow_bit, align 4
  %42 = load i32, ptr @ammunition_overflow_bit, align 4
  %43 = icmp ne i32 %42, 0
  br i1 %43, label %44, label %45

44:                                               ; preds = %39
  call void @ammunition_arithmetic_overflow_reaction()
  br label %45

45:                                               ; preds = %44, %39
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_subtract_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %9 = load i32, ptr %5, align 4
  %10 = load ptr, ptr %6, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load ptr, ptr %8, align 8
  %13 = call i32 @ammunition_subtract_unsigned_integer_without_overflow_reaction(i32 noundef %9, ptr noundef %10, ptr noundef %11, ptr noundef %12)
  store i32 %13, ptr @ammunition_overflow_bit, align 4
  %14 = load i32, ptr @ammunition_overflow_bit, align 4
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %17

16:                                               ; preds = %4
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %17

17:                                               ; preds = %16, %4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_subtract_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %11 = load ptr, ptr %6, align 8
  %12 = load i8, ptr %11, align 1
  %13 = zext i8 %12 to i32
  %14 = ashr i32 %13, 7
  store i32 %14, ptr %9, align 4
  %15 = load ptr, ptr %6, align 8
  %16 = load i8, ptr %15, align 1
  %17 = zext i8 %16 to i32
  %18 = ashr i32 %17, 7
  %19 = load ptr, ptr %7, align 8
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = ashr i32 %21, 7
  %23 = icmp ne i32 %18, %22
  %24 = zext i1 %23 to i32
  store i32 %24, ptr %10, align 4
  %25 = load i32, ptr %5, align 4
  %26 = load ptr, ptr %6, align 8
  %27 = load ptr, ptr %7, align 8
  %28 = load ptr, ptr %8, align 8
  %29 = call i32 @ammunition_subtract_unsigned_integer_without_overflow_reaction(i32 noundef %25, ptr noundef %26, ptr noundef %27, ptr noundef %28)
  %30 = load i32, ptr %10, align 4
  %31 = icmp ne i32 %30, 0
  br i1 %31, label %32, label %39

32:                                               ; preds = %4
  %33 = load i32, ptr %9, align 4
  %34 = load ptr, ptr %8, align 8
  %35 = load i8, ptr %34, align 1
  %36 = zext i8 %35 to i32
  %37 = ashr i32 %36, 7
  %38 = icmp ne i32 %33, %37
  br label %39

39:                                               ; preds = %32, %4
  %40 = phi i1 [ false, %4 ], [ %38, %32 ]
  %41 = zext i1 %40 to i32
  store i32 %41, ptr @ammunition_overflow_bit, align 4
  %42 = load i32, ptr @ammunition_overflow_bit, align 4
  %43 = icmp ne i32 %42, 0
  br i1 %43, label %44, label %45

44:                                               ; preds = %39
  call void @ammunition_arithmetic_overflow_reaction()
  br label %45

45:                                               ; preds = %44, %39
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_multiply_unsigned_integer_without_overflow_reaction(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i64, align 8
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca [256 x i8], align 16
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %16 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 0
  %17 = load i32, ptr %5, align 4
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds i8, ptr %16, i64 %18
  %20 = load i32, ptr %5, align 4
  %21 = call ptr @ammunition_memset(ptr noundef %19, i32 noundef 0, i32 noundef %20)
  %22 = load i32, ptr %5, align 4
  %23 = sub nsw i32 %22, 1
  store i32 %23, ptr %10, align 4
  br label %24

24:                                               ; preds = %93, %4
  %25 = load i32, ptr %10, align 4
  %26 = icmp sge i32 %25, 0
  br i1 %26, label %27, label %96

27:                                               ; preds = %24
  %28 = load ptr, ptr %7, align 8
  %29 = load i32, ptr %10, align 4
  %30 = sext i32 %29 to i64
  %31 = getelementptr inbounds i8, ptr %28, i64 %30
  %32 = load i8, ptr %31, align 1
  %33 = zext i8 %32 to i32
  %34 = icmp ne i32 %33, 0
  br i1 %34, label %35, label %88

35:                                               ; preds = %27
  %36 = load i32, ptr %5, align 4
  %37 = sub nsw i32 %36, 1
  store i32 %37, ptr %9, align 4
  store i32 0, ptr %11, align 4
  br label %38

38:                                               ; preds = %79, %35
  %39 = load i32, ptr %9, align 4
  %40 = icmp sge i32 %39, 0
  br i1 %40, label %41, label %82

41:                                               ; preds = %38
  %42 = load ptr, ptr %6, align 8
  %43 = load i32, ptr %9, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds i8, ptr %42, i64 %44
  %46 = load i8, ptr %45, align 1
  %47 = zext i8 %46 to i32
  %48 = load ptr, ptr %7, align 8
  %49 = load i32, ptr %10, align 4
  %50 = sext i32 %49 to i64
  %51 = getelementptr inbounds i8, ptr %48, i64 %50
  %52 = load i8, ptr %51, align 1
  %53 = zext i8 %52 to i32
  %54 = mul nsw i32 %47, %53
  %55 = load i32, ptr %9, align 4
  %56 = load i32, ptr %10, align 4
  %57 = add nsw i32 %55, %56
  %58 = add nsw i32 %57, 1
  %59 = sext i32 %58 to i64
  %60 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 %59
  %61 = load i8, ptr %60, align 1
  %62 = zext i8 %61 to i32
  %63 = add nsw i32 %54, %62
  %64 = load i32, ptr %11, align 4
  %65 = add nsw i32 %63, %64
  %66 = sext i32 %65 to i64
  store i64 %66, ptr %12, align 8
  %67 = load i64, ptr %12, align 8
  %68 = urem i64 %67, 256
  %69 = trunc i64 %68 to i8
  %70 = load i32, ptr %9, align 4
  %71 = load i32, ptr %10, align 4
  %72 = add nsw i32 %70, %71
  %73 = add nsw i32 %72, 1
  %74 = sext i32 %73 to i64
  %75 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 %74
  store i8 %69, ptr %75, align 1
  %76 = load i64, ptr %12, align 8
  %77 = udiv i64 %76, 256
  %78 = trunc i64 %77 to i32
  store i32 %78, ptr %11, align 4
  br label %79

79:                                               ; preds = %41
  %80 = load i32, ptr %9, align 4
  %81 = add nsw i32 %80, -1
  store i32 %81, ptr %9, align 4
  br label %38, !llvm.loop !51

82:                                               ; preds = %38
  %83 = load i32, ptr %11, align 4
  %84 = trunc i32 %83 to i8
  %85 = load i32, ptr %10, align 4
  %86 = sext i32 %85 to i64
  %87 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 %86
  store i8 %84, ptr %87, align 1
  br label %92

88:                                               ; preds = %27
  %89 = load i32, ptr %10, align 4
  %90 = sext i32 %89 to i64
  %91 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 %90
  store i8 0, ptr %91, align 1
  br label %92

92:                                               ; preds = %88, %82
  br label %93

93:                                               ; preds = %92
  %94 = load i32, ptr %10, align 4
  %95 = add nsw i32 %94, -1
  store i32 %95, ptr %10, align 4
  br label %24, !llvm.loop !52

96:                                               ; preds = %24
  store i32 0, ptr %14, align 4
  %97 = load i32, ptr %5, align 4
  %98 = sub nsw i32 %97, 1
  store i32 %98, ptr %13, align 4
  br label %99

99:                                               ; preds = %111, %96
  %100 = load i32, ptr %13, align 4
  %101 = icmp sge i32 %100, 0
  br i1 %101, label %102, label %114

102:                                              ; preds = %99
  %103 = load i32, ptr %13, align 4
  %104 = sext i32 %103 to i64
  %105 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 %104
  %106 = load i8, ptr %105, align 1
  %107 = zext i8 %106 to i32
  %108 = icmp ne i32 %107, 0
  br i1 %108, label %109, label %110

109:                                              ; preds = %102
  store i32 1, ptr %14, align 4
  br label %114

110:                                              ; preds = %102
  br label %111

111:                                              ; preds = %110
  %112 = load i32, ptr %13, align 4
  %113 = add nsw i32 %112, -1
  store i32 %113, ptr %13, align 4
  br label %99, !llvm.loop !53

114:                                              ; preds = %109, %99
  %115 = load ptr, ptr %8, align 8
  %116 = getelementptr inbounds [256 x i8], ptr %15, i64 0, i64 0
  %117 = load i32, ptr %5, align 4
  %118 = sext i32 %117 to i64
  %119 = getelementptr inbounds i8, ptr %116, i64 %118
  %120 = load i32, ptr %5, align 4
  %121 = call ptr @ammunition_memcpy(ptr noundef %115, ptr noundef %119, i32 noundef %120)
  %122 = load i32, ptr %14, align 4
  ret i32 %122
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_multiply_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %9 = load i32, ptr %5, align 4
  %10 = load ptr, ptr %6, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load ptr, ptr %8, align 8
  %13 = call i32 @ammunition_multiply_unsigned_integer_without_overflow_reaction(i32 noundef %9, ptr noundef %10, ptr noundef %11, ptr noundef %12)
  store i32 %13, ptr @ammunition_overflow_bit, align 4
  %14 = load i32, ptr @ammunition_overflow_bit, align 4
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %17

16:                                               ; preds = %4
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %17

17:                                               ; preds = %16, %4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_multiply_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca [128 x i8], align 16
  %11 = alloca [128 x i8], align 16
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %15 = load ptr, ptr %6, align 8
  %16 = load i8, ptr %15, align 1
  %17 = zext i8 %16 to i32
  %18 = ashr i32 %17, 7
  %19 = load ptr, ptr %7, align 8
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = ashr i32 %21, 7
  %23 = icmp ne i32 %18, %22
  %24 = zext i1 %23 to i32
  store i32 %24, ptr %9, align 4
  %25 = load ptr, ptr %6, align 8
  %26 = load i8, ptr %25, align 1
  %27 = zext i8 %26 to i32
  %28 = ashr i32 %27, 7
  %29 = icmp ne i32 %28, 0
  br i1 %29, label %30, label %35

30:                                               ; preds = %4
  %31 = load i32, ptr %5, align 4
  %32 = load ptr, ptr %6, align 8
  %33 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  call void @ammunition_make_complementary_code(i32 noundef %31, ptr noundef %32, ptr noundef %33)
  %34 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  store ptr %34, ptr %12, align 8
  br label %37

35:                                               ; preds = %4
  %36 = load ptr, ptr %6, align 8
  store ptr %36, ptr %12, align 8
  br label %37

37:                                               ; preds = %35, %30
  %38 = load ptr, ptr %7, align 8
  %39 = load i8, ptr %38, align 1
  %40 = zext i8 %39 to i32
  %41 = ashr i32 %40, 7
  %42 = icmp ne i32 %41, 0
  br i1 %42, label %43, label %48

43:                                               ; preds = %37
  %44 = load i32, ptr %5, align 4
  %45 = load ptr, ptr %7, align 8
  %46 = getelementptr inbounds [128 x i8], ptr %11, i64 0, i64 0
  call void @ammunition_make_complementary_code(i32 noundef %44, ptr noundef %45, ptr noundef %46)
  %47 = getelementptr inbounds [128 x i8], ptr %11, i64 0, i64 0
  store ptr %47, ptr %13, align 8
  br label %50

48:                                               ; preds = %37
  %49 = load ptr, ptr %7, align 8
  store ptr %49, ptr %13, align 8
  br label %50

50:                                               ; preds = %48, %43
  %51 = load i32, ptr %5, align 4
  %52 = load ptr, ptr %12, align 8
  %53 = load ptr, ptr %13, align 8
  %54 = load ptr, ptr %8, align 8
  %55 = call i32 @ammunition_multiply_unsigned_integer_without_overflow_reaction(i32 noundef %51, ptr noundef %52, ptr noundef %53, ptr noundef %54)
  store i32 %55, ptr @ammunition_overflow_bit, align 4
  %56 = load ptr, ptr %8, align 8
  %57 = load i8, ptr %56, align 1
  %58 = zext i8 %57 to i32
  %59 = ashr i32 %58, 7
  store i32 %59, ptr %14, align 4
  %60 = load i32, ptr %9, align 4
  %61 = icmp ne i32 %60, 0
  br i1 %61, label %62, label %66

62:                                               ; preds = %50
  %63 = load i32, ptr %5, align 4
  %64 = load ptr, ptr %8, align 8
  %65 = load ptr, ptr %8, align 8
  call void @ammunition_make_complementary_code(i32 noundef %63, ptr noundef %64, ptr noundef %65)
  br label %66

66:                                               ; preds = %62, %50
  %67 = load i32, ptr %14, align 4
  %68 = icmp ne i32 %67, 0
  br i1 %68, label %69, label %80

69:                                               ; preds = %66
  %70 = load i32, ptr %9, align 4
  %71 = icmp ne i32 %70, 0
  br i1 %71, label %72, label %79

72:                                               ; preds = %69
  %73 = load ptr, ptr %8, align 8
  %74 = load i8, ptr %73, align 1
  %75 = zext i8 %74 to i32
  %76 = ashr i32 %75, 7
  %77 = load i32, ptr %14, align 4
  %78 = icmp ne i32 %76, %77
  br i1 %78, label %79, label %80

79:                                               ; preds = %72, %69
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %80

80:                                               ; preds = %79, %72, %66
  %81 = load i32, ptr @ammunition_overflow_bit, align 4
  %82 = icmp ne i32 %81, 0
  br i1 %82, label %83, label %84

83:                                               ; preds = %80
  call void @ammunition_arithmetic_overflow_reaction()
  br label %84

84:                                               ; preds = %83, %80
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_divide_unsigned_integer_without_overflow_reaction(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca [129 x i8], align 16
  %16 = alloca [128 x i8], align 16
  %17 = alloca [129 x i8], align 16
  %18 = alloca i32, align 4
  %19 = alloca i32, align 4
  %20 = alloca i64, align 8
  %21 = alloca i64, align 8
  store i32 %0, ptr %6, align 4
  store ptr %1, ptr %7, align 8
  store ptr %2, ptr %8, align 8
  store ptr %3, ptr %9, align 8
  store i32 0, ptr %13, align 4
  br label %22

22:                                               ; preds = %36, %4
  %23 = load i32, ptr %13, align 4
  %24 = load i32, ptr %6, align 4
  %25 = icmp slt i32 %23, %24
  br i1 %25, label %26, label %39

26:                                               ; preds = %22
  %27 = load ptr, ptr %8, align 8
  %28 = load i32, ptr %13, align 4
  %29 = sext i32 %28 to i64
  %30 = getelementptr inbounds i8, ptr %27, i64 %29
  %31 = load i8, ptr %30, align 1
  %32 = zext i8 %31 to i32
  %33 = icmp ne i32 %32, 0
  br i1 %33, label %34, label %35

34:                                               ; preds = %26
  br label %39

35:                                               ; preds = %26
  br label %36

36:                                               ; preds = %35
  %37 = load i32, ptr %13, align 4
  %38 = add nsw i32 %37, 1
  store i32 %38, ptr %13, align 4
  br label %22, !llvm.loop !54

39:                                               ; preds = %34, %22
  %40 = load i32, ptr %13, align 4
  store i32 %40, ptr %12, align 4
  %41 = load i32, ptr %12, align 4
  %42 = load i32, ptr %6, align 4
  %43 = icmp eq i32 %41, %42
  br i1 %43, label %44, label %48

44:                                               ; preds = %39
  %45 = load ptr, ptr %9, align 8
  %46 = load i32, ptr %6, align 4
  %47 = call ptr @ammunition_memset(ptr noundef %45, i32 noundef 0, i32 noundef %46)
  store i32 1, ptr %5, align 4
  br label %290

48:                                               ; preds = %39
  %49 = load i32, ptr %12, align 4
  %50 = load i32, ptr %6, align 4
  %51 = sub nsw i32 %50, 1
  %52 = icmp eq i32 %49, %51
  br i1 %52, label %53, label %95

53:                                               ; preds = %48
  %54 = load ptr, ptr %8, align 8
  %55 = load i32, ptr %12, align 4
  %56 = sext i32 %55 to i64
  %57 = getelementptr inbounds i8, ptr %54, i64 %56
  %58 = load i8, ptr %57, align 1
  %59 = zext i8 %58 to i32
  store i32 %59, ptr %19, align 4
  %60 = load ptr, ptr %9, align 8
  %61 = load ptr, ptr %7, align 8
  %62 = load i32, ptr %6, align 4
  %63 = call ptr @ammunition_memcpy(ptr noundef %60, ptr noundef %61, i32 noundef %62)
  store i64 0, ptr %21, align 8
  store i32 0, ptr %18, align 4
  br label %64

64:                                               ; preds = %91, %53
  %65 = load i32, ptr %18, align 4
  %66 = load i32, ptr %6, align 4
  %67 = icmp slt i32 %65, %66
  br i1 %67, label %68, label %94

68:                                               ; preds = %64
  %69 = load i64, ptr %21, align 8
  %70 = mul i64 %69, 256
  %71 = load ptr, ptr %9, align 8
  %72 = load i32, ptr %18, align 4
  %73 = sext i32 %72 to i64
  %74 = getelementptr inbounds i8, ptr %71, i64 %73
  %75 = load i8, ptr %74, align 1
  %76 = zext i8 %75 to i64
  %77 = add i64 %70, %76
  store i64 %77, ptr %20, align 8
  %78 = load i64, ptr %20, align 8
  %79 = load i32, ptr %19, align 4
  %80 = sext i32 %79 to i64
  %81 = urem i64 %78, %80
  store i64 %81, ptr %21, align 8
  %82 = load i64, ptr %20, align 8
  %83 = load i32, ptr %19, align 4
  %84 = sext i32 %83 to i64
  %85 = udiv i64 %82, %84
  %86 = trunc i64 %85 to i8
  %87 = load ptr, ptr %9, align 8
  %88 = load i32, ptr %18, align 4
  %89 = sext i32 %88 to i64
  %90 = getelementptr inbounds i8, ptr %87, i64 %89
  store i8 %86, ptr %90, align 1
  br label %91

91:                                               ; preds = %68
  %92 = load i32, ptr %18, align 4
  %93 = add nsw i32 %92, 1
  store i32 %93, ptr %18, align 4
  br label %64, !llvm.loop !55

94:                                               ; preds = %64
  store i32 0, ptr %5, align 4
  br label %290

95:                                               ; preds = %48
  br label %96

96:                                               ; preds = %95
  %97 = load ptr, ptr %8, align 8
  %98 = load i32, ptr %13, align 4
  %99 = sext i32 %98 to i64
  %100 = getelementptr inbounds i8, ptr %97, i64 %99
  %101 = load i8, ptr %100, align 1
  %102 = zext i8 %101 to i32
  %103 = add nsw i32 %102, 1
  %104 = sdiv i32 256, %103
  store i32 %104, ptr %14, align 4
  %105 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  %106 = getelementptr inbounds i8, ptr %105, i64 1
  %107 = load ptr, ptr %7, align 8
  %108 = load i32, ptr %6, align 4
  %109 = call ptr @ammunition_memcpy(ptr noundef %106, ptr noundef %107, i32 noundef %108)
  %110 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  store i8 0, ptr %110, align 16
  %111 = load i32, ptr %6, align 4
  %112 = add nsw i32 %111, 1
  %113 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  %114 = load i32, ptr %14, align 4
  %115 = call i32 @ammunition_multiply_unsigned_integer_by_digit_without_overflow_reaction(i32 noundef %112, ptr noundef %113, i32 noundef %114)
  %116 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 0
  %117 = load ptr, ptr %8, align 8
  %118 = load i32, ptr %6, align 4
  %119 = call ptr @ammunition_memcpy(ptr noundef %116, ptr noundef %117, i32 noundef %118)
  %120 = load i32, ptr %6, align 4
  %121 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 0
  %122 = load i32, ptr %14, align 4
  %123 = call i32 @ammunition_multiply_unsigned_integer_by_digit_without_overflow_reaction(i32 noundef %120, ptr noundef %121, i32 noundef %122)
  store i32 0, ptr %10, align 4
  br label %124

124:                                              ; preds = %280, %96
  %125 = load i32, ptr %10, align 4
  %126 = load i32, ptr %12, align 4
  %127 = icmp sle i32 %125, %126
  br i1 %127, label %128, label %283

128:                                              ; preds = %124
  %129 = load i32, ptr %10, align 4
  %130 = sext i32 %129 to i64
  %131 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 %130
  %132 = load i8, ptr %131, align 1
  %133 = zext i8 %132 to i32
  %134 = load i32, ptr %12, align 4
  %135 = sext i32 %134 to i64
  %136 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %135
  %137 = load i8, ptr %136, align 1
  %138 = zext i8 %137 to i32
  %139 = icmp eq i32 %133, %138
  br i1 %139, label %140, label %141

140:                                              ; preds = %128
  store i32 255, ptr %11, align 4
  br label %161

141:                                              ; preds = %128
  %142 = load i32, ptr %10, align 4
  %143 = sext i32 %142 to i64
  %144 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 %143
  %145 = load i8, ptr %144, align 1
  %146 = zext i8 %145 to i32
  %147 = mul nsw i32 %146, 256
  %148 = load i32, ptr %10, align 4
  %149 = add nsw i32 %148, 1
  %150 = sext i32 %149 to i64
  %151 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 %150
  %152 = load i8, ptr %151, align 1
  %153 = zext i8 %152 to i32
  %154 = add nsw i32 %147, %153
  %155 = load i32, ptr %12, align 4
  %156 = sext i32 %155 to i64
  %157 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %156
  %158 = load i8, ptr %157, align 1
  %159 = zext i8 %158 to i32
  %160 = sdiv i32 %154, %159
  store i32 %160, ptr %11, align 4
  br label %161

161:                                              ; preds = %141, %140
  br label %162

162:                                              ; preds = %203, %161
  %163 = load i32, ptr %12, align 4
  %164 = add nsw i32 %163, 1
  %165 = sext i32 %164 to i64
  %166 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %165
  %167 = load i8, ptr %166, align 1
  %168 = zext i8 %167 to i32
  %169 = load i32, ptr %11, align 4
  %170 = mul i32 %168, %169
  %171 = zext i32 %170 to i64
  %172 = load i32, ptr %10, align 4
  %173 = sext i32 %172 to i64
  %174 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 %173
  %175 = load i8, ptr %174, align 1
  %176 = zext i8 %175 to i64
  %177 = mul i64 %176, 256
  %178 = load i32, ptr %10, align 4
  %179 = add nsw i32 %178, 1
  %180 = sext i32 %179 to i64
  %181 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 %180
  %182 = load i8, ptr %181, align 1
  %183 = zext i8 %182 to i64
  %184 = add i64 %177, %183
  %185 = load i32, ptr %11, align 4
  %186 = load i32, ptr %12, align 4
  %187 = sext i32 %186 to i64
  %188 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %187
  %189 = load i8, ptr %188, align 1
  %190 = zext i8 %189 to i32
  %191 = mul i32 %185, %190
  %192 = zext i32 %191 to i64
  %193 = sub i64 %184, %192
  %194 = mul i64 %193, 256
  %195 = load i32, ptr %10, align 4
  %196 = add nsw i32 %195, 2
  %197 = sext i32 %196 to i64
  %198 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 %197
  %199 = load i8, ptr %198, align 1
  %200 = zext i8 %199 to i64
  %201 = add i64 %194, %200
  %202 = icmp ugt i64 %171, %201
  br i1 %202, label %203, label %206

203:                                              ; preds = %162
  %204 = load i32, ptr %11, align 4
  %205 = add i32 %204, -1
  store i32 %205, ptr %11, align 4
  br label %162, !llvm.loop !56

206:                                              ; preds = %162
  %207 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  %208 = getelementptr inbounds i8, ptr %207, i64 1
  %209 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 0
  %210 = load i32, ptr %12, align 4
  %211 = sext i32 %210 to i64
  %212 = getelementptr inbounds i8, ptr %209, i64 %211
  %213 = load i32, ptr %6, align 4
  %214 = load i32, ptr %12, align 4
  %215 = sub nsw i32 %213, %214
  %216 = call ptr @ammunition_memcpy(ptr noundef %208, ptr noundef %212, i32 noundef %215)
  %217 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  store i8 0, ptr %217, align 16
  %218 = load i32, ptr %6, align 4
  %219 = load i32, ptr %12, align 4
  %220 = sub nsw i32 %218, %219
  %221 = add nsw i32 %220, 1
  %222 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  %223 = load i32, ptr %11, align 4
  %224 = call i32 @ammunition_multiply_unsigned_integer_by_digit_without_overflow_reaction(i32 noundef %221, ptr noundef %222, i32 noundef %223)
  %225 = load i32, ptr %6, align 4
  %226 = load i32, ptr %12, align 4
  %227 = sub nsw i32 %225, %226
  %228 = add nsw i32 %227, 1
  %229 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  %230 = load i32, ptr %10, align 4
  %231 = sext i32 %230 to i64
  %232 = getelementptr inbounds i8, ptr %229, i64 %231
  %233 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  %234 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  %235 = load i32, ptr %10, align 4
  %236 = sext i32 %235 to i64
  %237 = getelementptr inbounds i8, ptr %234, i64 %236
  %238 = call i32 @ammunition_subtract_unsigned_integer_without_overflow_reaction(i32 noundef %228, ptr noundef %232, ptr noundef %233, ptr noundef %237)
  %239 = icmp ne i32 %238, 0
  br i1 %239, label %240, label %268

240:                                              ; preds = %206
  %241 = load i32, ptr %11, align 4
  %242 = add i32 %241, -1
  store i32 %242, ptr %11, align 4
  %243 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  %244 = getelementptr inbounds i8, ptr %243, i64 1
  %245 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 0
  %246 = load i32, ptr %12, align 4
  %247 = sext i32 %246 to i64
  %248 = getelementptr inbounds i8, ptr %245, i64 %247
  %249 = load i32, ptr %6, align 4
  %250 = load i32, ptr %12, align 4
  %251 = sub nsw i32 %249, %250
  %252 = call ptr @ammunition_memcpy(ptr noundef %244, ptr noundef %248, i32 noundef %251)
  %253 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  store i8 0, ptr %253, align 16
  %254 = load i32, ptr %6, align 4
  %255 = load i32, ptr %12, align 4
  %256 = sub nsw i32 %254, %255
  %257 = add nsw i32 %256, 1
  %258 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  %259 = load i32, ptr %10, align 4
  %260 = sext i32 %259 to i64
  %261 = getelementptr inbounds i8, ptr %258, i64 %260
  %262 = getelementptr inbounds [129 x i8], ptr %17, i64 0, i64 0
  %263 = getelementptr inbounds [129 x i8], ptr %15, i64 0, i64 0
  %264 = load i32, ptr %10, align 4
  %265 = sext i32 %264 to i64
  %266 = getelementptr inbounds i8, ptr %263, i64 %265
  %267 = call i32 @ammunition_add_unsigned_integer_without_overflow_reaction(i32 noundef %257, ptr noundef %261, ptr noundef %262, ptr noundef %266)
  br label %268

268:                                              ; preds = %240, %206
  %269 = load i32, ptr %11, align 4
  %270 = trunc i32 %269 to i8
  %271 = load ptr, ptr %9, align 8
  %272 = load i32, ptr %6, align 4
  %273 = sub nsw i32 %272, 1
  %274 = load i32, ptr %12, align 4
  %275 = sub nsw i32 %273, %274
  %276 = load i32, ptr %10, align 4
  %277 = add nsw i32 %275, %276
  %278 = sext i32 %277 to i64
  %279 = getelementptr inbounds i8, ptr %271, i64 %278
  store i8 %270, ptr %279, align 1
  br label %280

280:                                              ; preds = %268
  %281 = load i32, ptr %10, align 4
  %282 = add nsw i32 %281, 1
  store i32 %282, ptr %10, align 4
  br label %124, !llvm.loop !57

283:                                              ; preds = %124
  %284 = load ptr, ptr %9, align 8
  %285 = load i32, ptr %6, align 4
  %286 = sub nsw i32 %285, 1
  %287 = load i32, ptr %12, align 4
  %288 = sub nsw i32 %286, %287
  %289 = call ptr @ammunition_memset(ptr noundef %284, i32 noundef 0, i32 noundef %288)
  store i32 0, ptr %5, align 4
  br label %290

290:                                              ; preds = %283, %94, %44
  %291 = load i32, ptr %5, align 4
  ret i32 %291
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_divide_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %9 = load i32, ptr %5, align 4
  %10 = load ptr, ptr %6, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load ptr, ptr %8, align 8
  %13 = call i32 @ammunition_divide_unsigned_integer_without_overflow_reaction(i32 noundef %9, ptr noundef %10, ptr noundef %11, ptr noundef %12)
  store i32 %13, ptr @ammunition_overflow_bit, align 4
  %14 = load i32, ptr @ammunition_overflow_bit, align 4
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %17

16:                                               ; preds = %4
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %17

17:                                               ; preds = %16, %4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_divide_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca [128 x i8], align 16
  %11 = alloca [128 x i8], align 16
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %15 = load ptr, ptr %6, align 8
  %16 = load i8, ptr %15, align 1
  %17 = zext i8 %16 to i32
  %18 = ashr i32 %17, 7
  %19 = load ptr, ptr %7, align 8
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = ashr i32 %21, 7
  %23 = icmp ne i32 %18, %22
  %24 = zext i1 %23 to i32
  store i32 %24, ptr %9, align 4
  %25 = load ptr, ptr %6, align 8
  %26 = load i8, ptr %25, align 1
  %27 = zext i8 %26 to i32
  %28 = ashr i32 %27, 7
  %29 = icmp ne i32 %28, 0
  br i1 %29, label %30, label %35

30:                                               ; preds = %4
  %31 = load i32, ptr %5, align 4
  %32 = load ptr, ptr %6, align 8
  %33 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  call void @ammunition_make_complementary_code(i32 noundef %31, ptr noundef %32, ptr noundef %33)
  %34 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  store ptr %34, ptr %12, align 8
  br label %37

35:                                               ; preds = %4
  %36 = load ptr, ptr %6, align 8
  store ptr %36, ptr %12, align 8
  br label %37

37:                                               ; preds = %35, %30
  %38 = load ptr, ptr %7, align 8
  %39 = load i8, ptr %38, align 1
  %40 = zext i8 %39 to i32
  %41 = ashr i32 %40, 7
  %42 = icmp ne i32 %41, 0
  br i1 %42, label %43, label %48

43:                                               ; preds = %37
  %44 = load i32, ptr %5, align 4
  %45 = load ptr, ptr %7, align 8
  %46 = getelementptr inbounds [128 x i8], ptr %11, i64 0, i64 0
  call void @ammunition_make_complementary_code(i32 noundef %44, ptr noundef %45, ptr noundef %46)
  %47 = getelementptr inbounds [128 x i8], ptr %11, i64 0, i64 0
  store ptr %47, ptr %13, align 8
  br label %50

48:                                               ; preds = %37
  %49 = load ptr, ptr %7, align 8
  store ptr %49, ptr %13, align 8
  br label %50

50:                                               ; preds = %48, %43
  %51 = load i32, ptr %5, align 4
  %52 = load ptr, ptr %12, align 8
  %53 = load ptr, ptr %13, align 8
  %54 = load ptr, ptr %8, align 8
  %55 = call i32 @ammunition_divide_unsigned_integer_without_overflow_reaction(i32 noundef %51, ptr noundef %52, ptr noundef %53, ptr noundef %54)
  store i32 %55, ptr @ammunition_overflow_bit, align 4
  %56 = load ptr, ptr %8, align 8
  %57 = load i8, ptr %56, align 1
  %58 = zext i8 %57 to i32
  %59 = ashr i32 %58, 7
  store i32 %59, ptr %14, align 4
  %60 = load i32, ptr %9, align 4
  %61 = icmp ne i32 %60, 0
  br i1 %61, label %62, label %66

62:                                               ; preds = %50
  %63 = load i32, ptr %5, align 4
  %64 = load ptr, ptr %8, align 8
  %65 = load ptr, ptr %8, align 8
  call void @ammunition_make_complementary_code(i32 noundef %63, ptr noundef %64, ptr noundef %65)
  br label %66

66:                                               ; preds = %62, %50
  %67 = load i32, ptr %14, align 4
  %68 = icmp ne i32 %67, 0
  br i1 %68, label %69, label %80

69:                                               ; preds = %66
  %70 = load i32, ptr %9, align 4
  %71 = icmp ne i32 %70, 0
  br i1 %71, label %72, label %79

72:                                               ; preds = %69
  %73 = load ptr, ptr %8, align 8
  %74 = load i8, ptr %73, align 1
  %75 = zext i8 %74 to i32
  %76 = ashr i32 %75, 7
  %77 = load i32, ptr %14, align 4
  %78 = icmp ne i32 %76, %77
  br i1 %78, label %79, label %80

79:                                               ; preds = %72, %69
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %80

80:                                               ; preds = %79, %72, %66
  %81 = load i32, ptr @ammunition_overflow_bit, align 4
  %82 = icmp ne i32 %81, 0
  br i1 %82, label %83, label %84

83:                                               ; preds = %80
  call void @ammunition_arithmetic_overflow_reaction()
  br label %84

84:                                               ; preds = %83, %80
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_unsigned_integer_remainder(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca [128 x i8], align 16
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %10 = load i32, ptr %5, align 4
  %11 = load ptr, ptr %6, align 8
  %12 = load ptr, ptr %7, align 8
  %13 = getelementptr inbounds [128 x i8], ptr %9, i64 0, i64 0
  call void @ammunition_divide_unsigned_integer(i32 noundef %10, ptr noundef %11, ptr noundef %12, ptr noundef %13)
  %14 = load i32, ptr @ammunition_overflow_bit, align 4
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %20

16:                                               ; preds = %4
  %17 = load ptr, ptr %8, align 8
  %18 = load i32, ptr %5, align 4
  %19 = call ptr @ammunition_memset(ptr noundef %17, i32 noundef 0, i32 noundef %18)
  br label %29

20:                                               ; preds = %4
  %21 = load i32, ptr %5, align 4
  %22 = getelementptr inbounds [128 x i8], ptr %9, i64 0, i64 0
  %23 = load ptr, ptr %7, align 8
  %24 = getelementptr inbounds [128 x i8], ptr %9, i64 0, i64 0
  call void @ammunition_multiply_unsigned_integer(i32 noundef %21, ptr noundef %22, ptr noundef %23, ptr noundef %24)
  %25 = load i32, ptr %5, align 4
  %26 = load ptr, ptr %6, align 8
  %27 = getelementptr inbounds [128 x i8], ptr %9, i64 0, i64 0
  %28 = load ptr, ptr %8, align 8
  call void @ammunition_subtract_unsigned_integer(i32 noundef %25, ptr noundef %26, ptr noundef %27, ptr noundef %28)
  br label %29

29:                                               ; preds = %20, %16
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_unsigned_integer_shift_right(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  %14 = load i32, ptr %7, align 4
  %15 = icmp slt i32 %14, 0
  br i1 %15, label %16, label %22

16:                                               ; preds = %4
  %17 = load i32, ptr %5, align 4
  %18 = load ptr, ptr %6, align 8
  %19 = load i32, ptr %7, align 4
  %20 = sub nsw i32 0, %19
  %21 = load ptr, ptr %8, align 8
  call void @ammunition_unsigned_integer_shift_left(i32 noundef %17, ptr noundef %18, i32 noundef %20, ptr noundef %21)
  br label %119

22:                                               ; preds = %4
  store i32 0, ptr @ammunition_overflow_bit, align 4
  %23 = load i32, ptr %7, align 4
  %24 = sdiv i32 %23, 8
  store i32 %24, ptr %13, align 4
  %25 = load i32, ptr %7, align 4
  %26 = srem i32 %25, 8
  store i32 %26, ptr %12, align 4
  %27 = load i32, ptr %13, align 4
  %28 = load i32, ptr %5, align 4
  %29 = icmp sge i32 %27, %28
  br i1 %29, label %30, label %31

30:                                               ; preds = %22
  br label %35

31:                                               ; preds = %22
  %32 = load i32, ptr %5, align 4
  %33 = load i32, ptr %13, align 4
  %34 = sub nsw i32 %32, %33
  br label %35

35:                                               ; preds = %31, %30
  %36 = phi i32 [ 0, %30 ], [ %34, %31 ]
  store i32 %36, ptr %9, align 4
  br label %37

37:                                               ; preds = %51, %35
  %38 = load i32, ptr %9, align 4
  %39 = load i32, ptr %5, align 4
  %40 = icmp slt i32 %38, %39
  br i1 %40, label %41, label %54

41:                                               ; preds = %37
  %42 = load ptr, ptr %6, align 8
  %43 = load i32, ptr %9, align 4
  %44 = sext i32 %43 to i64
  %45 = getelementptr inbounds i8, ptr %42, i64 %44
  %46 = load i8, ptr %45, align 1
  %47 = zext i8 %46 to i32
  %48 = icmp ne i32 %47, 0
  br i1 %48, label %49, label %50

49:                                               ; preds = %41
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %54

50:                                               ; preds = %41
  br label %51

51:                                               ; preds = %50
  %52 = load i32, ptr %9, align 4
  %53 = add nsw i32 %52, 1
  store i32 %53, ptr %9, align 4
  br label %37, !llvm.loop !58

54:                                               ; preds = %49, %37
  %55 = load i32, ptr %13, align 4
  %56 = load i32, ptr %5, align 4
  %57 = icmp sge i32 %55, %56
  br i1 %57, label %58, label %62

58:                                               ; preds = %54
  %59 = load ptr, ptr %8, align 8
  %60 = load i32, ptr %5, align 4
  %61 = call ptr @ammunition_memset(ptr noundef %59, i32 noundef 0, i32 noundef %60)
  br label %114

62:                                               ; preds = %54
  %63 = load ptr, ptr %8, align 8
  %64 = load i32, ptr %13, align 4
  %65 = sext i32 %64 to i64
  %66 = getelementptr inbounds i8, ptr %63, i64 %65
  %67 = load ptr, ptr %6, align 8
  %68 = load i32, ptr %5, align 4
  %69 = load i32, ptr %13, align 4
  %70 = sub nsw i32 %68, %69
  %71 = call ptr @ammunition_memmove(ptr noundef %66, ptr noundef %67, i32 noundef %70)
  %72 = load ptr, ptr %8, align 8
  %73 = load i32, ptr %13, align 4
  %74 = call ptr @ammunition_memset(ptr noundef %72, i32 noundef 0, i32 noundef %73)
  %75 = load i32, ptr %12, align 4
  %76 = icmp eq i32 %75, 0
  br i1 %76, label %77, label %78

77:                                               ; preds = %62
  br label %119

78:                                               ; preds = %62
  %79 = load i32, ptr %13, align 4
  store i32 %79, ptr %9, align 4
  store i32 0, ptr %11, align 4
  br label %80

80:                                               ; preds = %106, %78
  %81 = load i32, ptr %9, align 4
  %82 = load i32, ptr %5, align 4
  %83 = icmp slt i32 %81, %82
  br i1 %83, label %84, label %109

84:                                               ; preds = %80
  %85 = load ptr, ptr %8, align 8
  %86 = load i32, ptr %9, align 4
  %87 = sext i32 %86 to i64
  %88 = getelementptr inbounds i8, ptr %85, i64 %87
  %89 = load i8, ptr %88, align 1
  %90 = zext i8 %89 to i32
  store i32 %90, ptr %10, align 4
  %91 = load i32, ptr %11, align 4
  %92 = load i32, ptr %10, align 4
  %93 = load i32, ptr %12, align 4
  %94 = lshr i32 %92, %93
  %95 = or i32 %91, %94
  %96 = trunc i32 %95 to i8
  %97 = load ptr, ptr %8, align 8
  %98 = load i32, ptr %9, align 4
  %99 = sext i32 %98 to i64
  %100 = getelementptr inbounds i8, ptr %97, i64 %99
  store i8 %96, ptr %100, align 1
  %101 = load i32, ptr %10, align 4
  %102 = load i32, ptr %12, align 4
  %103 = sub nsw i32 8, %102
  %104 = shl i32 %101, %103
  %105 = and i32 %104, 255
  store i32 %105, ptr %11, align 4
  br label %106

106:                                              ; preds = %84
  %107 = load i32, ptr %9, align 4
  %108 = add nsw i32 %107, 1
  store i32 %108, ptr %9, align 4
  br label %80, !llvm.loop !59

109:                                              ; preds = %80
  %110 = load i32, ptr %11, align 4
  %111 = icmp ne i32 %110, 0
  br i1 %111, label %112, label %113

112:                                              ; preds = %109
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %113

113:                                              ; preds = %112, %109
  br label %114

114:                                              ; preds = %113, %58
  %115 = load i32, ptr @ammunition_overflow_bit, align 4
  %116 = icmp ne i32 %115, 0
  br i1 %116, label %117, label %118

117:                                              ; preds = %114
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %118

118:                                              ; preds = %117, %114
  br label %119

119:                                              ; preds = %77, %118, %16
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_unsigned_integer_shift_left(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  %14 = load i32, ptr %7, align 4
  %15 = icmp slt i32 %14, 0
  br i1 %15, label %16, label %22

16:                                               ; preds = %4
  %17 = load i32, ptr %5, align 4
  %18 = load ptr, ptr %6, align 8
  %19 = load i32, ptr %7, align 4
  %20 = sub nsw i32 0, %19
  %21 = load ptr, ptr %8, align 8
  call void @ammunition_unsigned_integer_shift_right(i32 noundef %17, ptr noundef %18, i32 noundef %20, ptr noundef %21)
  br label %121

22:                                               ; preds = %4
  store i32 0, ptr @ammunition_overflow_bit, align 4
  %23 = load i32, ptr %7, align 4
  %24 = sdiv i32 %23, 8
  store i32 %24, ptr %13, align 4
  %25 = load i32, ptr %7, align 4
  %26 = srem i32 %25, 8
  store i32 %26, ptr %12, align 4
  store i32 0, ptr %9, align 4
  br label %27

27:                                               ; preds = %47, %22
  %28 = load i32, ptr %9, align 4
  %29 = load i32, ptr %13, align 4
  %30 = icmp slt i32 %28, %29
  br i1 %30, label %31, label %35

31:                                               ; preds = %27
  %32 = load i32, ptr %9, align 4
  %33 = load i32, ptr %5, align 4
  %34 = icmp slt i32 %32, %33
  br label %35

35:                                               ; preds = %31, %27
  %36 = phi i1 [ false, %27 ], [ %34, %31 ]
  br i1 %36, label %37, label %50

37:                                               ; preds = %35
  %38 = load ptr, ptr %6, align 8
  %39 = load i32, ptr %9, align 4
  %40 = sext i32 %39 to i64
  %41 = getelementptr inbounds i8, ptr %38, i64 %40
  %42 = load i8, ptr %41, align 1
  %43 = zext i8 %42 to i32
  %44 = icmp ne i32 %43, 0
  br i1 %44, label %45, label %46

45:                                               ; preds = %37
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %50

46:                                               ; preds = %37
  br label %47

47:                                               ; preds = %46
  %48 = load i32, ptr %9, align 4
  %49 = add nsw i32 %48, 1
  store i32 %49, ptr %9, align 4
  br label %27, !llvm.loop !60

50:                                               ; preds = %45, %35
  %51 = load i32, ptr %13, align 4
  %52 = load i32, ptr %5, align 4
  %53 = icmp sge i32 %51, %52
  br i1 %53, label %54, label %58

54:                                               ; preds = %50
  %55 = load ptr, ptr %8, align 8
  %56 = load i32, ptr %5, align 4
  %57 = call ptr @ammunition_memset(ptr noundef %55, i32 noundef 0, i32 noundef %56)
  br label %116

58:                                               ; preds = %50
  %59 = load ptr, ptr %8, align 8
  %60 = load ptr, ptr %6, align 8
  %61 = load i32, ptr %13, align 4
  %62 = sext i32 %61 to i64
  %63 = getelementptr inbounds i8, ptr %60, i64 %62
  %64 = load i32, ptr %5, align 4
  %65 = load i32, ptr %13, align 4
  %66 = sub nsw i32 %64, %65
  %67 = call ptr @ammunition_memmove(ptr noundef %59, ptr noundef %63, i32 noundef %66)
  %68 = load ptr, ptr %8, align 8
  %69 = load i32, ptr %5, align 4
  %70 = load i32, ptr %13, align 4
  %71 = sub nsw i32 %69, %70
  %72 = sext i32 %71 to i64
  %73 = getelementptr inbounds i8, ptr %68, i64 %72
  %74 = load i32, ptr %13, align 4
  %75 = call ptr @ammunition_memset(ptr noundef %73, i32 noundef 0, i32 noundef %74)
  %76 = load i32, ptr %12, align 4
  %77 = icmp eq i32 %76, 0
  br i1 %77, label %78, label %79

78:                                               ; preds = %58
  br label %121

79:                                               ; preds = %58
  %80 = load i32, ptr %5, align 4
  %81 = load i32, ptr %13, align 4
  %82 = sub nsw i32 %80, %81
  %83 = sub nsw i32 %82, 1
  store i32 %83, ptr %9, align 4
  store i32 0, ptr %11, align 4
  br label %84

84:                                               ; preds = %108, %79
  %85 = load i32, ptr %9, align 4
  %86 = icmp sge i32 %85, 0
  br i1 %86, label %87, label %111

87:                                               ; preds = %84
  %88 = load ptr, ptr %8, align 8
  %89 = load i32, ptr %9, align 4
  %90 = sext i32 %89 to i64
  %91 = getelementptr inbounds i8, ptr %88, i64 %90
  %92 = load i8, ptr %91, align 1
  %93 = zext i8 %92 to i32
  store i32 %93, ptr %10, align 4
  %94 = load i32, ptr %11, align 4
  %95 = load i32, ptr %10, align 4
  %96 = load i32, ptr %12, align 4
  %97 = shl i32 %95, %96
  %98 = or i32 %94, %97
  %99 = trunc i32 %98 to i8
  %100 = load ptr, ptr %8, align 8
  %101 = load i32, ptr %9, align 4
  %102 = sext i32 %101 to i64
  %103 = getelementptr inbounds i8, ptr %100, i64 %102
  store i8 %99, ptr %103, align 1
  %104 = load i32, ptr %10, align 4
  %105 = load i32, ptr %12, align 4
  %106 = sub nsw i32 8, %105
  %107 = lshr i32 %104, %106
  store i32 %107, ptr %11, align 4
  br label %108

108:                                              ; preds = %87
  %109 = load i32, ptr %9, align 4
  %110 = add nsw i32 %109, -1
  store i32 %110, ptr %9, align 4
  br label %84, !llvm.loop !61

111:                                              ; preds = %84
  %112 = load i32, ptr %11, align 4
  %113 = icmp ne i32 %112, 0
  br i1 %113, label %114, label %115

114:                                              ; preds = %111
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %115

115:                                              ; preds = %114, %111
  br label %116

116:                                              ; preds = %115, %54
  %117 = load i32, ptr @ammunition_overflow_bit, align 4
  %118 = icmp ne i32 %117, 0
  br i1 %118, label %119, label %120

119:                                              ; preds = %116
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %120

120:                                              ; preds = %119, %116
  br label %121

121:                                              ; preds = %78, %120, %16
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_integer_shift_right(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  %15 = load i32, ptr %7, align 4
  %16 = icmp slt i32 %15, 0
  br i1 %16, label %17, label %23

17:                                               ; preds = %4
  %18 = load i32, ptr %5, align 4
  %19 = load ptr, ptr %6, align 8
  %20 = load i32, ptr %7, align 4
  %21 = sub nsw i32 0, %20
  %22 = load ptr, ptr %8, align 8
  call void @ammunition_integer_shift_left(i32 noundef %18, ptr noundef %19, i32 noundef %21, ptr noundef %22)
  br label %140

23:                                               ; preds = %4
  %24 = load ptr, ptr %6, align 8
  %25 = load i8, ptr %24, align 1
  %26 = zext i8 %25 to i32
  %27 = ashr i32 %26, 7
  store i32 %27, ptr %14, align 4
  store i32 0, ptr @ammunition_overflow_bit, align 4
  %28 = load i32, ptr %7, align 4
  %29 = sdiv i32 %28, 8
  store i32 %29, ptr %13, align 4
  %30 = load i32, ptr %7, align 4
  %31 = srem i32 %30, 8
  store i32 %31, ptr %12, align 4
  %32 = load i32, ptr %13, align 4
  %33 = load i32, ptr %5, align 4
  %34 = icmp sge i32 %32, %33
  br i1 %34, label %35, label %36

35:                                               ; preds = %23
  br label %40

36:                                               ; preds = %23
  %37 = load i32, ptr %5, align 4
  %38 = load i32, ptr %13, align 4
  %39 = sub nsw i32 %37, %38
  br label %40

40:                                               ; preds = %36, %35
  %41 = phi i32 [ 0, %35 ], [ %39, %36 ]
  store i32 %41, ptr %9, align 4
  br label %42

42:                                               ; preds = %56, %40
  %43 = load i32, ptr %9, align 4
  %44 = load i32, ptr %5, align 4
  %45 = icmp slt i32 %43, %44
  br i1 %45, label %46, label %59

46:                                               ; preds = %42
  %47 = load ptr, ptr %6, align 8
  %48 = load i32, ptr %9, align 4
  %49 = sext i32 %48 to i64
  %50 = getelementptr inbounds i8, ptr %47, i64 %49
  %51 = load i8, ptr %50, align 1
  %52 = zext i8 %51 to i32
  %53 = icmp ne i32 %52, 0
  br i1 %53, label %54, label %55

54:                                               ; preds = %46
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %59

55:                                               ; preds = %46
  br label %56

56:                                               ; preds = %55
  %57 = load i32, ptr %9, align 4
  %58 = add nsw i32 %57, 1
  store i32 %58, ptr %9, align 4
  br label %42, !llvm.loop !62

59:                                               ; preds = %54, %42
  %60 = load i32, ptr %13, align 4
  %61 = load i32, ptr %5, align 4
  %62 = icmp sge i32 %60, %61
  br i1 %62, label %63, label %71

63:                                               ; preds = %59
  %64 = load ptr, ptr %8, align 8
  %65 = load i32, ptr %14, align 4
  %66 = icmp ne i32 %65, 0
  %67 = zext i1 %66 to i64
  %68 = select i1 %66, i32 255, i32 0
  %69 = load i32, ptr %5, align 4
  %70 = call ptr @ammunition_memset(ptr noundef %64, i32 noundef %68, i32 noundef %69)
  br label %135

71:                                               ; preds = %59
  %72 = load ptr, ptr %8, align 8
  %73 = load i32, ptr %13, align 4
  %74 = sext i32 %73 to i64
  %75 = getelementptr inbounds i8, ptr %72, i64 %74
  %76 = load ptr, ptr %6, align 8
  %77 = load i32, ptr %5, align 4
  %78 = load i32, ptr %13, align 4
  %79 = sub nsw i32 %77, %78
  %80 = call ptr @ammunition_memmove(ptr noundef %75, ptr noundef %76, i32 noundef %79)
  %81 = load ptr, ptr %8, align 8
  %82 = load i32, ptr %14, align 4
  %83 = icmp ne i32 %82, 0
  %84 = zext i1 %83 to i64
  %85 = select i1 %83, i32 255, i32 0
  %86 = load i32, ptr %13, align 4
  %87 = call ptr @ammunition_memset(ptr noundef %81, i32 noundef %85, i32 noundef %86)
  %88 = load i32, ptr %12, align 4
  %89 = icmp eq i32 %88, 0
  br i1 %89, label %90, label %91

90:                                               ; preds = %71
  br label %140

91:                                               ; preds = %71
  %92 = load i32, ptr %14, align 4
  %93 = icmp ne i32 %92, 0
  %94 = zext i1 %93 to i64
  %95 = select i1 %93, i32 255, i32 0
  %96 = load i32, ptr %12, align 4
  %97 = sub nsw i32 8, %96
  %98 = shl i32 %95, %97
  %99 = and i32 %98, 255
  store i32 %99, ptr %11, align 4
  %100 = load i32, ptr %13, align 4
  store i32 %100, ptr %9, align 4
  br label %101

101:                                              ; preds = %127, %91
  %102 = load i32, ptr %9, align 4
  %103 = load i32, ptr %5, align 4
  %104 = icmp slt i32 %102, %103
  br i1 %104, label %105, label %130

105:                                              ; preds = %101
  %106 = load ptr, ptr %8, align 8
  %107 = load i32, ptr %9, align 4
  %108 = sext i32 %107 to i64
  %109 = getelementptr inbounds i8, ptr %106, i64 %108
  %110 = load i8, ptr %109, align 1
  %111 = zext i8 %110 to i32
  store i32 %111, ptr %10, align 4
  %112 = load i32, ptr %11, align 4
  %113 = load i32, ptr %10, align 4
  %114 = load i32, ptr %12, align 4
  %115 = lshr i32 %113, %114
  %116 = or i32 %112, %115
  %117 = trunc i32 %116 to i8
  %118 = load ptr, ptr %8, align 8
  %119 = load i32, ptr %9, align 4
  %120 = sext i32 %119 to i64
  %121 = getelementptr inbounds i8, ptr %118, i64 %120
  store i8 %117, ptr %121, align 1
  %122 = load i32, ptr %10, align 4
  %123 = load i32, ptr %12, align 4
  %124 = sub nsw i32 8, %123
  %125 = shl i32 %122, %124
  %126 = and i32 %125, 255
  store i32 %126, ptr %11, align 4
  br label %127

127:                                              ; preds = %105
  %128 = load i32, ptr %9, align 4
  %129 = add nsw i32 %128, 1
  store i32 %129, ptr %9, align 4
  br label %101, !llvm.loop !63

130:                                              ; preds = %101
  %131 = load i32, ptr %11, align 4
  %132 = icmp ne i32 %131, 0
  br i1 %132, label %133, label %134

133:                                              ; preds = %130
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %134

134:                                              ; preds = %133, %130
  br label %135

135:                                              ; preds = %134, %63
  %136 = load i32, ptr @ammunition_overflow_bit, align 4
  %137 = icmp ne i32 %136, 0
  br i1 %137, label %138, label %139

138:                                              ; preds = %135
  call void @ammunition_arithmetic_overflow_reaction()
  br label %139

139:                                              ; preds = %138, %135
  br label %140

140:                                              ; preds = %90, %139, %17
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_integer_shift_left(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  %15 = load i32, ptr %7, align 4
  %16 = icmp slt i32 %15, 0
  br i1 %16, label %17, label %23

17:                                               ; preds = %4
  %18 = load i32, ptr %5, align 4
  %19 = load ptr, ptr %6, align 8
  %20 = load i32, ptr %7, align 4
  %21 = sub nsw i32 0, %20
  %22 = load ptr, ptr %8, align 8
  call void @ammunition_integer_shift_right(i32 noundef %18, ptr noundef %19, i32 noundef %21, ptr noundef %22)
  br label %145

23:                                               ; preds = %4
  %24 = load ptr, ptr %6, align 8
  %25 = load i8, ptr %24, align 1
  %26 = zext i8 %25 to i32
  %27 = ashr i32 %26, 7
  store i32 %27, ptr %14, align 4
  store i32 0, ptr @ammunition_overflow_bit, align 4
  %28 = load i32, ptr %7, align 4
  %29 = sdiv i32 %28, 8
  store i32 %29, ptr %13, align 4
  %30 = load i32, ptr %7, align 4
  %31 = srem i32 %30, 8
  store i32 %31, ptr %12, align 4
  store i32 0, ptr %9, align 4
  br label %32

32:                                               ; preds = %56, %23
  %33 = load i32, ptr %9, align 4
  %34 = load i32, ptr %13, align 4
  %35 = icmp slt i32 %33, %34
  br i1 %35, label %36, label %40

36:                                               ; preds = %32
  %37 = load i32, ptr %9, align 4
  %38 = load i32, ptr %5, align 4
  %39 = icmp slt i32 %37, %38
  br label %40

40:                                               ; preds = %36, %32
  %41 = phi i1 [ false, %32 ], [ %39, %36 ]
  br i1 %41, label %42, label %59

42:                                               ; preds = %40
  %43 = load ptr, ptr %6, align 8
  %44 = load i32, ptr %9, align 4
  %45 = sext i32 %44 to i64
  %46 = getelementptr inbounds i8, ptr %43, i64 %45
  %47 = load i8, ptr %46, align 1
  %48 = zext i8 %47 to i32
  %49 = load i32, ptr %14, align 4
  %50 = icmp ne i32 %49, 0
  %51 = zext i1 %50 to i64
  %52 = select i1 %50, i32 255, i32 0
  %53 = icmp ne i32 %48, %52
  br i1 %53, label %54, label %55

54:                                               ; preds = %42
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %59

55:                                               ; preds = %42
  br label %56

56:                                               ; preds = %55
  %57 = load i32, ptr %9, align 4
  %58 = add nsw i32 %57, 1
  store i32 %58, ptr %9, align 4
  br label %32, !llvm.loop !64

59:                                               ; preds = %54, %40
  %60 = load i32, ptr %13, align 4
  %61 = load i32, ptr %5, align 4
  %62 = icmp sge i32 %60, %61
  br i1 %62, label %63, label %67

63:                                               ; preds = %59
  %64 = load ptr, ptr %8, align 8
  %65 = load i32, ptr %5, align 4
  %66 = call ptr @ammunition_memset(ptr noundef %64, i32 noundef 0, i32 noundef %65)
  br label %132

67:                                               ; preds = %59
  %68 = load ptr, ptr %8, align 8
  %69 = load ptr, ptr %6, align 8
  %70 = load i32, ptr %13, align 4
  %71 = sext i32 %70 to i64
  %72 = getelementptr inbounds i8, ptr %69, i64 %71
  %73 = load i32, ptr %5, align 4
  %74 = load i32, ptr %13, align 4
  %75 = sub nsw i32 %73, %74
  %76 = call ptr @ammunition_memmove(ptr noundef %68, ptr noundef %72, i32 noundef %75)
  %77 = load ptr, ptr %8, align 8
  %78 = load i32, ptr %5, align 4
  %79 = load i32, ptr %13, align 4
  %80 = sub nsw i32 %78, %79
  %81 = sext i32 %80 to i64
  %82 = getelementptr inbounds i8, ptr %77, i64 %81
  %83 = load i32, ptr %13, align 4
  %84 = call ptr @ammunition_memset(ptr noundef %82, i32 noundef 0, i32 noundef %83)
  %85 = load i32, ptr %12, align 4
  %86 = icmp eq i32 %85, 0
  br i1 %86, label %87, label %88

87:                                               ; preds = %67
  br label %145

88:                                               ; preds = %67
  %89 = load i32, ptr %5, align 4
  %90 = load i32, ptr %13, align 4
  %91 = sub nsw i32 %89, %90
  %92 = sub nsw i32 %91, 1
  store i32 %92, ptr %9, align 4
  store i32 0, ptr %11, align 4
  br label %93

93:                                               ; preds = %117, %88
  %94 = load i32, ptr %9, align 4
  %95 = icmp sge i32 %94, 0
  br i1 %95, label %96, label %120

96:                                               ; preds = %93
  %97 = load ptr, ptr %8, align 8
  %98 = load i32, ptr %9, align 4
  %99 = sext i32 %98 to i64
  %100 = getelementptr inbounds i8, ptr %97, i64 %99
  %101 = load i8, ptr %100, align 1
  %102 = zext i8 %101 to i32
  store i32 %102, ptr %10, align 4
  %103 = load i32, ptr %11, align 4
  %104 = load i32, ptr %10, align 4
  %105 = load i32, ptr %12, align 4
  %106 = shl i32 %104, %105
  %107 = or i32 %103, %106
  %108 = trunc i32 %107 to i8
  %109 = load ptr, ptr %8, align 8
  %110 = load i32, ptr %9, align 4
  %111 = sext i32 %110 to i64
  %112 = getelementptr inbounds i8, ptr %109, i64 %111
  store i8 %108, ptr %112, align 1
  %113 = load i32, ptr %10, align 4
  %114 = load i32, ptr %12, align 4
  %115 = sub nsw i32 8, %114
  %116 = lshr i32 %113, %115
  store i32 %116, ptr %11, align 4
  br label %117

117:                                              ; preds = %96
  %118 = load i32, ptr %9, align 4
  %119 = add nsw i32 %118, -1
  store i32 %119, ptr %9, align 4
  br label %93, !llvm.loop !65

120:                                              ; preds = %93
  %121 = load i32, ptr %11, align 4
  %122 = load i32, ptr %14, align 4
  %123 = icmp ne i32 %122, 0
  %124 = zext i1 %123 to i64
  %125 = select i1 %123, i32 255, i32 0
  %126 = load i32, ptr %12, align 4
  %127 = sub nsw i32 8, %126
  %128 = lshr i32 %125, %127
  %129 = icmp ne i32 %121, %128
  br i1 %129, label %130, label %131

130:                                              ; preds = %120
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %131

131:                                              ; preds = %130, %120
  br label %132

132:                                              ; preds = %131, %63
  %133 = load i32, ptr %14, align 4
  %134 = load ptr, ptr %8, align 8
  %135 = load i8, ptr %134, align 1
  %136 = zext i8 %135 to i32
  %137 = ashr i32 %136, 7
  %138 = icmp ne i32 %133, %137
  br i1 %138, label %139, label %140

139:                                              ; preds = %132
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %140

140:                                              ; preds = %139, %132
  %141 = load i32, ptr @ammunition_overflow_bit, align 4
  %142 = icmp ne i32 %141, 0
  br i1 %142, label %143, label %144

143:                                              ; preds = %140
  call void @ammunition_arithmetic_overflow_reaction()
  br label %144

144:                                              ; preds = %143, %140
  br label %145

145:                                              ; preds = %87, %144, %17
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_integer_or(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  store i32 0, ptr %9, align 4
  br label %10

10:                                               ; preds = %33, %4
  %11 = load i32, ptr %9, align 4
  %12 = load i32, ptr %5, align 4
  %13 = icmp slt i32 %11, %12
  br i1 %13, label %14, label %36

14:                                               ; preds = %10
  %15 = load ptr, ptr %6, align 8
  %16 = load i32, ptr %9, align 4
  %17 = sext i32 %16 to i64
  %18 = getelementptr inbounds i8, ptr %15, i64 %17
  %19 = load i8, ptr %18, align 1
  %20 = zext i8 %19 to i32
  %21 = load ptr, ptr %7, align 8
  %22 = load i32, ptr %9, align 4
  %23 = sext i32 %22 to i64
  %24 = getelementptr inbounds i8, ptr %21, i64 %23
  %25 = load i8, ptr %24, align 1
  %26 = zext i8 %25 to i32
  %27 = or i32 %20, %26
  %28 = trunc i32 %27 to i8
  %29 = load ptr, ptr %8, align 8
  %30 = load i32, ptr %9, align 4
  %31 = sext i32 %30 to i64
  %32 = getelementptr inbounds i8, ptr %29, i64 %31
  store i8 %28, ptr %32, align 1
  br label %33

33:                                               ; preds = %14
  %34 = load i32, ptr %9, align 4
  %35 = add nsw i32 %34, 1
  store i32 %35, ptr %9, align 4
  br label %10, !llvm.loop !66

36:                                               ; preds = %10
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_unsigned_integer_or(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %9 = load i32, ptr %5, align 4
  %10 = load ptr, ptr %6, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load ptr, ptr %8, align 8
  call void @ammunition_integer_or(i32 noundef %9, ptr noundef %10, ptr noundef %11, ptr noundef %12)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_integer_and(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  store i32 0, ptr %9, align 4
  br label %10

10:                                               ; preds = %33, %4
  %11 = load i32, ptr %9, align 4
  %12 = load i32, ptr %5, align 4
  %13 = icmp slt i32 %11, %12
  br i1 %13, label %14, label %36

14:                                               ; preds = %10
  %15 = load ptr, ptr %6, align 8
  %16 = load i32, ptr %9, align 4
  %17 = sext i32 %16 to i64
  %18 = getelementptr inbounds i8, ptr %15, i64 %17
  %19 = load i8, ptr %18, align 1
  %20 = zext i8 %19 to i32
  %21 = load ptr, ptr %7, align 8
  %22 = load i32, ptr %9, align 4
  %23 = sext i32 %22 to i64
  %24 = getelementptr inbounds i8, ptr %21, i64 %23
  %25 = load i8, ptr %24, align 1
  %26 = zext i8 %25 to i32
  %27 = and i32 %20, %26
  %28 = trunc i32 %27 to i8
  %29 = load ptr, ptr %8, align 8
  %30 = load i32, ptr %9, align 4
  %31 = sext i32 %30 to i64
  %32 = getelementptr inbounds i8, ptr %29, i64 %31
  store i8 %28, ptr %32, align 1
  br label %33

33:                                               ; preds = %14
  %34 = load i32, ptr %9, align 4
  %35 = add nsw i32 %34, 1
  store i32 %35, ptr %9, align 4
  br label %10, !llvm.loop !67

36:                                               ; preds = %10
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_unsigned_integer_and(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %9 = load i32, ptr %5, align 4
  %10 = load ptr, ptr %6, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load ptr, ptr %8, align 8
  call void @ammunition_integer_and(i32 noundef %9, ptr noundef %10, ptr noundef %11, ptr noundef %12)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_integer_not(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  store i32 0, ptr %7, align 4
  br label %8

8:                                                ; preds = %25, %3
  %9 = load i32, ptr %7, align 4
  %10 = load i32, ptr %4, align 4
  %11 = icmp slt i32 %9, %10
  br i1 %11, label %12, label %28

12:                                               ; preds = %8
  %13 = load ptr, ptr %5, align 8
  %14 = load i32, ptr %7, align 4
  %15 = sext i32 %14 to i64
  %16 = getelementptr inbounds i8, ptr %13, i64 %15
  %17 = load i8, ptr %16, align 1
  %18 = zext i8 %17 to i32
  %19 = xor i32 %18, 255
  %20 = trunc i32 %19 to i8
  %21 = load ptr, ptr %6, align 8
  %22 = load i32, ptr %7, align 4
  %23 = sext i32 %22 to i64
  %24 = getelementptr inbounds i8, ptr %21, i64 %23
  store i8 %20, ptr %24, align 1
  br label %25

25:                                               ; preds = %12
  %26 = load i32, ptr %7, align 4
  %27 = add nsw i32 %26, 1
  store i32 %27, ptr %7, align 4
  br label %8, !llvm.loop !68

28:                                               ; preds = %8
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_unsigned_integer_not(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load i32, ptr %4, align 4
  %8 = load ptr, ptr %5, align 8
  %9 = load ptr, ptr %6, align 8
  call void @ammunition_integer_not(i32 noundef %7, ptr noundef %8, ptr noundef %9)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_eq_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_memcmp(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp eq i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_eq_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_memcmp(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp eq i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_ne_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_memcmp(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp ne i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_ne_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_memcmp(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp ne i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_bytes_comparison(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  %10 = load ptr, ptr %5, align 8
  store ptr %10, ptr %8, align 8
  %11 = load ptr, ptr %6, align 8
  store ptr %11, ptr %9, align 8
  br label %12

12:                                               ; preds = %25, %3
  %13 = load i32, ptr %7, align 4
  %14 = icmp sgt i32 %13, 0
  br i1 %14, label %15, label %23

15:                                               ; preds = %12
  %16 = load ptr, ptr %8, align 8
  %17 = load i8, ptr %16, align 1
  %18 = zext i8 %17 to i32
  %19 = load ptr, ptr %9, align 8
  %20 = load i8, ptr %19, align 1
  %21 = zext i8 %20 to i32
  %22 = icmp eq i32 %18, %21
  br label %23

23:                                               ; preds = %15, %12
  %24 = phi i1 [ false, %12 ], [ %22, %15 ]
  br i1 %24, label %25, label %32

25:                                               ; preds = %23
  %26 = load ptr, ptr %8, align 8
  %27 = getelementptr inbounds i8, ptr %26, i32 1
  store ptr %27, ptr %8, align 8
  %28 = load ptr, ptr %9, align 8
  %29 = getelementptr inbounds i8, ptr %28, i32 1
  store ptr %29, ptr %9, align 8
  %30 = load i32, ptr %7, align 4
  %31 = add nsw i32 %30, -1
  store i32 %31, ptr %7, align 4
  br label %12, !llvm.loop !69

32:                                               ; preds = %23
  %33 = load i32, ptr %7, align 4
  %34 = icmp sle i32 %33, 0
  br i1 %34, label %35, label %36

35:                                               ; preds = %32
  store i32 0, ptr %4, align 4
  br label %46

36:                                               ; preds = %32
  %37 = load ptr, ptr %8, align 8
  %38 = load i8, ptr %37, align 1
  %39 = zext i8 %38 to i32
  %40 = load ptr, ptr %9, align 8
  %41 = load i8, ptr %40, align 1
  %42 = zext i8 %41 to i32
  %43 = icmp sgt i32 %39, %42
  br i1 %43, label %44, label %45

44:                                               ; preds = %36
  store i32 1, ptr %4, align 4
  br label %46

45:                                               ; preds = %36
  store i32 -1, ptr %4, align 4
  br label %46

46:                                               ; preds = %45, %44, %35
  %47 = load i32, ptr %4, align 4
  ret i32 %47
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_gt_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_bytes_comparison(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp sgt i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_gt_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i8, ptr %8, align 1
  %10 = zext i8 %9 to i32
  %11 = ashr i32 %10, 7
  %12 = icmp eq i32 %11, 0
  br i1 %12, label %13, label %27

13:                                               ; preds = %3
  %14 = load ptr, ptr %7, align 8
  %15 = load i8, ptr %14, align 1
  %16 = zext i8 %15 to i32
  %17 = ashr i32 %16, 7
  %18 = icmp eq i32 %17, 0
  br i1 %18, label %19, label %26

19:                                               ; preds = %13
  %20 = load ptr, ptr %6, align 8
  %21 = load ptr, ptr %7, align 8
  %22 = load i32, ptr %5, align 4
  %23 = call i32 @ammunition_bytes_comparison(ptr noundef %20, ptr noundef %21, i32 noundef %22)
  %24 = icmp sgt i32 %23, 0
  %25 = zext i1 %24 to i32
  store i32 %25, ptr %4, align 4
  br label %41

26:                                               ; preds = %13
  store i32 1, ptr %4, align 4
  br label %41

27:                                               ; preds = %3
  %28 = load ptr, ptr %7, align 8
  %29 = load i8, ptr %28, align 1
  %30 = zext i8 %29 to i32
  %31 = ashr i32 %30, 7
  %32 = icmp eq i32 %31, 0
  br i1 %32, label %33, label %34

33:                                               ; preds = %27
  store i32 0, ptr %4, align 4
  br label %41

34:                                               ; preds = %27
  %35 = load ptr, ptr %6, align 8
  %36 = load ptr, ptr %7, align 8
  %37 = load i32, ptr %5, align 4
  %38 = call i32 @ammunition_bytes_comparison(ptr noundef %35, ptr noundef %36, i32 noundef %37)
  %39 = icmp sgt i32 %38, 0
  %40 = zext i1 %39 to i32
  store i32 %40, ptr %4, align 4
  br label %41

41:                                               ; preds = %34, %33, %26, %19
  %42 = load i32, ptr %4, align 4
  ret i32 %42
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_lt_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_bytes_comparison(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp slt i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_lt_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i8, ptr %8, align 1
  %10 = zext i8 %9 to i32
  %11 = ashr i32 %10, 7
  %12 = icmp eq i32 %11, 0
  br i1 %12, label %13, label %27

13:                                               ; preds = %3
  %14 = load ptr, ptr %7, align 8
  %15 = load i8, ptr %14, align 1
  %16 = zext i8 %15 to i32
  %17 = ashr i32 %16, 7
  %18 = icmp eq i32 %17, 0
  br i1 %18, label %19, label %26

19:                                               ; preds = %13
  %20 = load ptr, ptr %6, align 8
  %21 = load ptr, ptr %7, align 8
  %22 = load i32, ptr %5, align 4
  %23 = call i32 @ammunition_bytes_comparison(ptr noundef %20, ptr noundef %21, i32 noundef %22)
  %24 = icmp slt i32 %23, 0
  %25 = zext i1 %24 to i32
  store i32 %25, ptr %4, align 4
  br label %41

26:                                               ; preds = %13
  store i32 0, ptr %4, align 4
  br label %41

27:                                               ; preds = %3
  %28 = load ptr, ptr %7, align 8
  %29 = load i8, ptr %28, align 1
  %30 = zext i8 %29 to i32
  %31 = ashr i32 %30, 7
  %32 = icmp eq i32 %31, 0
  br i1 %32, label %33, label %34

33:                                               ; preds = %27
  store i32 1, ptr %4, align 4
  br label %41

34:                                               ; preds = %27
  %35 = load ptr, ptr %6, align 8
  %36 = load ptr, ptr %7, align 8
  %37 = load i32, ptr %5, align 4
  %38 = call i32 @ammunition_bytes_comparison(ptr noundef %35, ptr noundef %36, i32 noundef %37)
  %39 = icmp slt i32 %38, 0
  %40 = zext i1 %39 to i32
  store i32 %40, ptr %4, align 4
  br label %41

41:                                               ; preds = %34, %33, %26, %19
  %42 = load i32, ptr %4, align 4
  ret i32 %42
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_ge_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_bytes_comparison(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp sge i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_ge_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i8, ptr %8, align 1
  %10 = zext i8 %9 to i32
  %11 = ashr i32 %10, 7
  %12 = icmp eq i32 %11, 0
  br i1 %12, label %13, label %27

13:                                               ; preds = %3
  %14 = load ptr, ptr %7, align 8
  %15 = load i8, ptr %14, align 1
  %16 = zext i8 %15 to i32
  %17 = ashr i32 %16, 7
  %18 = icmp eq i32 %17, 0
  br i1 %18, label %19, label %26

19:                                               ; preds = %13
  %20 = load ptr, ptr %6, align 8
  %21 = load ptr, ptr %7, align 8
  %22 = load i32, ptr %5, align 4
  %23 = call i32 @ammunition_bytes_comparison(ptr noundef %20, ptr noundef %21, i32 noundef %22)
  %24 = icmp sge i32 %23, 0
  %25 = zext i1 %24 to i32
  store i32 %25, ptr %4, align 4
  br label %41

26:                                               ; preds = %13
  store i32 1, ptr %4, align 4
  br label %41

27:                                               ; preds = %3
  %28 = load ptr, ptr %7, align 8
  %29 = load i8, ptr %28, align 1
  %30 = zext i8 %29 to i32
  %31 = ashr i32 %30, 7
  %32 = icmp eq i32 %31, 0
  br i1 %32, label %33, label %34

33:                                               ; preds = %27
  store i32 0, ptr %4, align 4
  br label %41

34:                                               ; preds = %27
  %35 = load ptr, ptr %6, align 8
  %36 = load ptr, ptr %7, align 8
  %37 = load i32, ptr %5, align 4
  %38 = call i32 @ammunition_bytes_comparison(ptr noundef %35, ptr noundef %36, i32 noundef %37)
  %39 = icmp sge i32 %38, 0
  %40 = zext i1 %39 to i32
  store i32 %40, ptr %4, align 4
  br label %41

41:                                               ; preds = %34, %33, %26, %19
  %42 = load i32, ptr %4, align 4
  ret i32 %42
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_le_unsigned_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load ptr, ptr %5, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i32, ptr %4, align 4
  %10 = call i32 @ammunition_bytes_comparison(ptr noundef %7, ptr noundef %8, i32 noundef %9)
  %11 = icmp sle i32 %10, 0
  %12 = zext i1 %11 to i32
  ret i32 %12
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_le_integer(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  %8 = load ptr, ptr %6, align 8
  %9 = load i8, ptr %8, align 1
  %10 = zext i8 %9 to i32
  %11 = ashr i32 %10, 7
  %12 = icmp eq i32 %11, 0
  br i1 %12, label %13, label %27

13:                                               ; preds = %3
  %14 = load ptr, ptr %7, align 8
  %15 = load i8, ptr %14, align 1
  %16 = zext i8 %15 to i32
  %17 = ashr i32 %16, 7
  %18 = icmp eq i32 %17, 0
  br i1 %18, label %19, label %26

19:                                               ; preds = %13
  %20 = load ptr, ptr %6, align 8
  %21 = load ptr, ptr %7, align 8
  %22 = load i32, ptr %5, align 4
  %23 = call i32 @ammunition_bytes_comparison(ptr noundef %20, ptr noundef %21, i32 noundef %22)
  %24 = icmp sle i32 %23, 0
  %25 = zext i1 %24 to i32
  store i32 %25, ptr %4, align 4
  br label %41

26:                                               ; preds = %13
  store i32 0, ptr %4, align 4
  br label %41

27:                                               ; preds = %3
  %28 = load ptr, ptr %7, align 8
  %29 = load i8, ptr %28, align 1
  %30 = zext i8 %29 to i32
  %31 = ashr i32 %30, 7
  %32 = icmp eq i32 %31, 0
  br i1 %32, label %33, label %34

33:                                               ; preds = %27
  store i32 1, ptr %4, align 4
  br label %41

34:                                               ; preds = %27
  %35 = load ptr, ptr %6, align 8
  %36 = load ptr, ptr %7, align 8
  %37 = load i32, ptr %5, align 4
  %38 = call i32 @ammunition_bytes_comparison(ptr noundef %35, ptr noundef %36, i32 noundef %37)
  %39 = icmp sle i32 %38, 0
  %40 = zext i1 %39 to i32
  store i32 %40, ptr %4, align 4
  br label %41

41:                                               ; preds = %34, %33, %26, %19
  %42 = load i32, ptr %4, align 4
  ret i32 %42
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_change_unsigned_integer_size(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  store i32 0, ptr @ammunition_overflow_bit, align 4
  %10 = load i32, ptr %5, align 4
  %11 = load i32, ptr %7, align 4
  %12 = icmp sle i32 %10, %11
  br i1 %12, label %13, label %30

13:                                               ; preds = %4
  %14 = load ptr, ptr %8, align 8
  %15 = load i32, ptr %7, align 4
  %16 = sext i32 %15 to i64
  %17 = getelementptr inbounds i8, ptr %14, i64 %16
  %18 = load i32, ptr %5, align 4
  %19 = sext i32 %18 to i64
  %20 = sub i64 0, %19
  %21 = getelementptr inbounds i8, ptr %17, i64 %20
  %22 = load ptr, ptr %6, align 8
  %23 = load i32, ptr %5, align 4
  %24 = call ptr @ammunition_memmove(ptr noundef %21, ptr noundef %22, i32 noundef %23)
  %25 = load ptr, ptr %8, align 8
  %26 = load i32, ptr %7, align 4
  %27 = load i32, ptr %5, align 4
  %28 = sub nsw i32 %26, %27
  %29 = call ptr @ammunition_memset(ptr noundef %25, i32 noundef 0, i32 noundef %28)
  br label %62

30:                                               ; preds = %4
  store i32 0, ptr %9, align 4
  br label %31

31:                                               ; preds = %47, %30
  %32 = load i32, ptr %9, align 4
  %33 = load i32, ptr %5, align 4
  %34 = load i32, ptr %7, align 4
  %35 = sub nsw i32 %33, %34
  %36 = icmp slt i32 %32, %35
  br i1 %36, label %37, label %50

37:                                               ; preds = %31
  %38 = load ptr, ptr %6, align 8
  %39 = load i32, ptr %9, align 4
  %40 = sext i32 %39 to i64
  %41 = getelementptr inbounds i8, ptr %38, i64 %40
  %42 = load i8, ptr %41, align 1
  %43 = zext i8 %42 to i32
  %44 = icmp ne i32 %43, 0
  br i1 %44, label %45, label %46

45:                                               ; preds = %37
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %50

46:                                               ; preds = %37
  br label %47

47:                                               ; preds = %46
  %48 = load i32, ptr %9, align 4
  %49 = add nsw i32 %48, 1
  store i32 %49, ptr %9, align 4
  br label %31, !llvm.loop !70

50:                                               ; preds = %45, %31
  %51 = load ptr, ptr %8, align 8
  %52 = load ptr, ptr %6, align 8
  %53 = load i32, ptr %5, align 4
  %54 = sext i32 %53 to i64
  %55 = getelementptr inbounds i8, ptr %52, i64 %54
  %56 = load i32, ptr %7, align 4
  %57 = sext i32 %56 to i64
  %58 = sub i64 0, %57
  %59 = getelementptr inbounds i8, ptr %55, i64 %58
  %60 = load i32, ptr %7, align 4
  %61 = call ptr @ammunition_memmove(ptr noundef %51, ptr noundef %59, i32 noundef %60)
  br label %62

62:                                               ; preds = %50, %13
  %63 = load i32, ptr @ammunition_overflow_bit, align 4
  %64 = icmp ne i32 %63, 0
  br i1 %64, label %65, label %66

65:                                               ; preds = %62
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %66

66:                                               ; preds = %65, %62
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_change_integer_size(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  store i32 0, ptr @ammunition_overflow_bit, align 4
  %11 = load ptr, ptr %6, align 8
  %12 = load i8, ptr %11, align 1
  %13 = zext i8 %12 to i32
  %14 = ashr i32 %13, 7
  store i32 %14, ptr %10, align 4
  %15 = load i32, ptr %5, align 4
  %16 = load i32, ptr %7, align 4
  %17 = icmp sle i32 %15, %16
  br i1 %17, label %18, label %39

18:                                               ; preds = %4
  %19 = load ptr, ptr %8, align 8
  %20 = load i32, ptr %7, align 4
  %21 = sext i32 %20 to i64
  %22 = getelementptr inbounds i8, ptr %19, i64 %21
  %23 = load i32, ptr %5, align 4
  %24 = sext i32 %23 to i64
  %25 = sub i64 0, %24
  %26 = getelementptr inbounds i8, ptr %22, i64 %25
  %27 = load ptr, ptr %6, align 8
  %28 = load i32, ptr %5, align 4
  %29 = call ptr @ammunition_memmove(ptr noundef %26, ptr noundef %27, i32 noundef %28)
  %30 = load ptr, ptr %8, align 8
  %31 = load i32, ptr %10, align 4
  %32 = icmp ne i32 %31, 0
  %33 = zext i1 %32 to i64
  %34 = select i1 %32, i32 255, i32 0
  %35 = load i32, ptr %7, align 4
  %36 = load i32, ptr %5, align 4
  %37 = sub nsw i32 %35, %36
  %38 = call ptr @ammunition_memset(ptr noundef %30, i32 noundef %34, i32 noundef %37)
  br label %83

39:                                               ; preds = %4
  store i32 0, ptr %9, align 4
  br label %40

40:                                               ; preds = %60, %39
  %41 = load i32, ptr %9, align 4
  %42 = load i32, ptr %5, align 4
  %43 = load i32, ptr %7, align 4
  %44 = sub nsw i32 %42, %43
  %45 = icmp slt i32 %41, %44
  br i1 %45, label %46, label %63

46:                                               ; preds = %40
  %47 = load ptr, ptr %6, align 8
  %48 = load i32, ptr %9, align 4
  %49 = sext i32 %48 to i64
  %50 = getelementptr inbounds i8, ptr %47, i64 %49
  %51 = load i8, ptr %50, align 1
  %52 = zext i8 %51 to i32
  %53 = load i32, ptr %10, align 4
  %54 = icmp ne i32 %53, 0
  %55 = zext i1 %54 to i64
  %56 = select i1 %54, i32 255, i32 0
  %57 = icmp ne i32 %52, %56
  br i1 %57, label %58, label %59

58:                                               ; preds = %46
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %63

59:                                               ; preds = %46
  br label %60

60:                                               ; preds = %59
  %61 = load i32, ptr %9, align 4
  %62 = add nsw i32 %61, 1
  store i32 %62, ptr %9, align 4
  br label %40, !llvm.loop !71

63:                                               ; preds = %58, %40
  %64 = load ptr, ptr %8, align 8
  %65 = load ptr, ptr %6, align 8
  %66 = load i32, ptr %5, align 4
  %67 = sext i32 %66 to i64
  %68 = getelementptr inbounds i8, ptr %65, i64 %67
  %69 = load i32, ptr %7, align 4
  %70 = sext i32 %69 to i64
  %71 = sub i64 0, %70
  %72 = getelementptr inbounds i8, ptr %68, i64 %71
  %73 = load i32, ptr %7, align 4
  %74 = call ptr @ammunition_memmove(ptr noundef %64, ptr noundef %72, i32 noundef %73)
  %75 = load i32, ptr %10, align 4
  %76 = load ptr, ptr %8, align 8
  %77 = load i8, ptr %76, align 1
  %78 = zext i8 %77 to i32
  %79 = ashr i32 %78, 7
  %80 = icmp ne i32 %75, %79
  br i1 %80, label %81, label %82

81:                                               ; preds = %63
  store i32 1, ptr @ammunition_overflow_bit, align 4
  br label %82

82:                                               ; preds = %81, %63
  br label %83

83:                                               ; preds = %82, %18
  %84 = load i32, ptr @ammunition_overflow_bit, align 4
  %85 = icmp ne i32 %84, 0
  br i1 %85, label %86, label %87

86:                                               ; preds = %83
  call void @ammunition_arithmetic_overflow_reaction()
  br label %87

87:                                               ; preds = %86, %83
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_unsigned_integer_to_based_string(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca i64, align 8
  %12 = alloca i64, align 8
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca [128 x i8], align 16
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store ptr %3, ptr %8, align 8
  %17 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 0
  %18 = load ptr, ptr %6, align 8
  %19 = load i32, ptr %5, align 4
  %20 = call ptr @ammunition_memcpy(ptr noundef %17, ptr noundef %18, i32 noundef %19)
  store i32 0, ptr %14, align 4
  br label %21

21:                                               ; preds = %76, %4
  store i32 0, ptr %13, align 4
  store i32 0, ptr %9, align 4
  store i64 0, ptr %12, align 8
  br label %22

22:                                               ; preds = %55, %21
  %23 = load i32, ptr %9, align 4
  %24 = load i32, ptr %5, align 4
  %25 = icmp slt i32 %23, %24
  br i1 %25, label %26, label %58

26:                                               ; preds = %22
  %27 = load i64, ptr %12, align 8
  %28 = mul i64 %27, 256
  %29 = load i32, ptr %9, align 4
  %30 = sext i32 %29 to i64
  %31 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %30
  %32 = load i8, ptr %31, align 1
  %33 = zext i8 %32 to i64
  %34 = add i64 %28, %33
  store i64 %34, ptr %11, align 8
  %35 = load i64, ptr %11, align 8
  %36 = load i32, ptr %7, align 4
  %37 = sext i32 %36 to i64
  %38 = urem i64 %35, %37
  store i64 %38, ptr %12, align 8
  %39 = load i64, ptr %11, align 8
  %40 = load i32, ptr %7, align 4
  %41 = sext i32 %40 to i64
  %42 = udiv i64 %39, %41
  %43 = trunc i64 %42 to i8
  %44 = load i32, ptr %9, align 4
  %45 = sext i32 %44 to i64
  %46 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %45
  store i8 %43, ptr %46, align 1
  %47 = load i32, ptr %9, align 4
  %48 = sext i32 %47 to i64
  %49 = getelementptr inbounds [128 x i8], ptr %16, i64 0, i64 %48
  %50 = load i8, ptr %49, align 1
  %51 = zext i8 %50 to i32
  %52 = icmp ne i32 %51, 0
  br i1 %52, label %53, label %54

53:                                               ; preds = %26
  store i32 1, ptr %13, align 4
  br label %54

54:                                               ; preds = %53, %26
  br label %55

55:                                               ; preds = %54
  %56 = load i32, ptr %9, align 4
  %57 = add nsw i32 %56, 1
  store i32 %57, ptr %9, align 4
  br label %22, !llvm.loop !72

58:                                               ; preds = %22
  %59 = load i64, ptr %12, align 8
  %60 = icmp ult i64 %59, 10
  br i1 %60, label %61, label %64

61:                                               ; preds = %58
  %62 = load i64, ptr %12, align 8
  %63 = add i64 48, %62
  br label %68

64:                                               ; preds = %58
  %65 = load i64, ptr %12, align 8
  %66 = add i64 97, %65
  %67 = sub i64 %66, 10
  br label %68

68:                                               ; preds = %64, %61
  %69 = phi i64 [ %63, %61 ], [ %67, %64 ]
  %70 = trunc i64 %69 to i8
  %71 = load ptr, ptr %8, align 8
  %72 = load i32, ptr %14, align 4
  %73 = add nsw i32 %72, 1
  store i32 %73, ptr %14, align 4
  %74 = sext i32 %72 to i64
  %75 = getelementptr inbounds i8, ptr %71, i64 %74
  store i8 %70, ptr %75, align 1
  br label %76

76:                                               ; preds = %68
  %77 = load i32, ptr %13, align 4
  %78 = icmp ne i32 %77, 0
  br i1 %78, label %21, label %79, !llvm.loop !73

79:                                               ; preds = %76
  %80 = load ptr, ptr %8, align 8
  %81 = load i32, ptr %14, align 4
  %82 = sext i32 %81 to i64
  %83 = getelementptr inbounds i8, ptr %80, i64 %82
  store i8 0, ptr %83, align 1
  store i32 0, ptr %10, align 4
  br label %84

84:                                               ; preds = %117, %79
  %85 = load i32, ptr %10, align 4
  %86 = load i32, ptr %14, align 4
  %87 = sdiv i32 %86, 2
  %88 = icmp slt i32 %85, %87
  br i1 %88, label %89, label %120

89:                                               ; preds = %84
  %90 = load ptr, ptr %8, align 8
  %91 = load i32, ptr %10, align 4
  %92 = sext i32 %91 to i64
  %93 = getelementptr inbounds i8, ptr %90, i64 %92
  %94 = load i8, ptr %93, align 1
  %95 = sext i8 %94 to i32
  store i32 %95, ptr %15, align 4
  %96 = load ptr, ptr %8, align 8
  %97 = load i32, ptr %14, align 4
  %98 = load i32, ptr %10, align 4
  %99 = sub nsw i32 %97, %98
  %100 = sub nsw i32 %99, 1
  %101 = sext i32 %100 to i64
  %102 = getelementptr inbounds i8, ptr %96, i64 %101
  %103 = load i8, ptr %102, align 1
  %104 = load ptr, ptr %8, align 8
  %105 = load i32, ptr %10, align 4
  %106 = sext i32 %105 to i64
  %107 = getelementptr inbounds i8, ptr %104, i64 %106
  store i8 %103, ptr %107, align 1
  %108 = load i32, ptr %15, align 4
  %109 = trunc i32 %108 to i8
  %110 = load ptr, ptr %8, align 8
  %111 = load i32, ptr %14, align 4
  %112 = load i32, ptr %10, align 4
  %113 = sub nsw i32 %111, %112
  %114 = sub nsw i32 %113, 1
  %115 = sext i32 %114 to i64
  %116 = getelementptr inbounds i8, ptr %110, i64 %115
  store i8 %109, ptr %116, align 1
  br label %117

117:                                              ; preds = %89
  %118 = load i32, ptr %10, align 4
  %119 = add nsw i32 %118, 1
  store i32 %119, ptr %10, align 4
  br label %84, !llvm.loop !74

120:                                              ; preds = %84
  %121 = load ptr, ptr %8, align 8
  ret ptr %121
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_unsigned_integer_to_string(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load i32, ptr %4, align 4
  %8 = load ptr, ptr %5, align 8
  %9 = load ptr, ptr %6, align 8
  %10 = call ptr @ammunition_unsigned_integer_to_based_string(i32 noundef %7, ptr noundef %8, i32 noundef 10, ptr noundef %9)
  ret ptr %10
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_integer_to_based_string(i32 noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca [128 x i8], align 16
  store i32 %0, ptr %6, align 4
  store ptr %1, ptr %7, align 8
  store i32 %2, ptr %8, align 4
  store ptr %3, ptr %9, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = load i8, ptr %11, align 1
  %13 = zext i8 %12 to i32
  %14 = ashr i32 %13, 7
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %22, label %16

16:                                               ; preds = %4
  %17 = load i32, ptr %6, align 4
  %18 = load ptr, ptr %7, align 8
  %19 = load i32, ptr %8, align 4
  %20 = load ptr, ptr %9, align 8
  %21 = call ptr @ammunition_unsigned_integer_to_based_string(i32 noundef %17, ptr noundef %18, i32 noundef %19, ptr noundef %20)
  store ptr %21, ptr %5, align 8
  br label %38

22:                                               ; preds = %4
  %23 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  %24 = load ptr, ptr %7, align 8
  %25 = load i32, ptr %6, align 4
  %26 = call ptr @ammunition_memcpy(ptr noundef %23, ptr noundef %24, i32 noundef %25)
  %27 = load i32, ptr %6, align 4
  %28 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  %29 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  call void @ammunition_make_complementary_code(i32 noundef %27, ptr noundef %28, ptr noundef %29)
  %30 = load ptr, ptr %9, align 8
  store i8 45, ptr %30, align 1
  %31 = load i32, ptr %6, align 4
  %32 = getelementptr inbounds [128 x i8], ptr %10, i64 0, i64 0
  %33 = load i32, ptr %8, align 4
  %34 = load ptr, ptr %9, align 8
  %35 = getelementptr inbounds i8, ptr %34, i64 1
  %36 = call ptr @ammunition_unsigned_integer_to_based_string(i32 noundef %31, ptr noundef %32, i32 noundef %33, ptr noundef %35)
  %37 = load ptr, ptr %9, align 8
  store ptr %37, ptr %5, align 8
  br label %38

38:                                               ; preds = %22, %16
  %39 = load ptr, ptr %5, align 8
  ret ptr %39
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_integer_to_string(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %7 = load i32, ptr %4, align 4
  %8 = load ptr, ptr %5, align 8
  %9 = load ptr, ptr %6, align 8
  %10 = call ptr @ammunition_integer_to_based_string(i32 noundef %7, ptr noundef %8, i32 noundef 10, ptr noundef %9)
  ret ptr %10
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_add_digit_to_unsigned_integer_without_overflow_reaction(i32 noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store i32 %2, ptr %6, align 4
  %10 = load i32, ptr %4, align 4
  %11 = sub nsw i32 %10, 1
  store i32 %11, ptr %7, align 4
  %12 = load i32, ptr %6, align 4
  store i32 %12, ptr %8, align 4
  br label %13

13:                                               ; preds = %40, %3
  %14 = load i32, ptr %7, align 4
  %15 = icmp sge i32 %14, 0
  br i1 %15, label %16, label %43

16:                                               ; preds = %13
  %17 = load ptr, ptr %5, align 8
  %18 = load i32, ptr %7, align 4
  %19 = sext i32 %18 to i64
  %20 = getelementptr inbounds i8, ptr %17, i64 %19
  %21 = load i8, ptr %20, align 1
  %22 = zext i8 %21 to i32
  %23 = load i32, ptr %8, align 4
  %24 = add i32 %22, %23
  store i32 %24, ptr %9, align 4
  %25 = load i32, ptr %9, align 4
  %26 = icmp ugt i32 %25, 255
  br i1 %26, label %27, label %32

27:                                               ; preds = %16
  %28 = load i32, ptr %9, align 4
  %29 = udiv i32 %28, 256
  store i32 %29, ptr %8, align 4
  %30 = load i32, ptr %9, align 4
  %31 = urem i32 %30, 256
  store i32 %31, ptr %9, align 4
  br label %33

32:                                               ; preds = %16
  store i32 0, ptr %8, align 4
  br label %33

33:                                               ; preds = %32, %27
  %34 = load i32, ptr %9, align 4
  %35 = trunc i32 %34 to i8
  %36 = load ptr, ptr %5, align 8
  %37 = load i32, ptr %7, align 4
  %38 = sext i32 %37 to i64
  %39 = getelementptr inbounds i8, ptr %36, i64 %38
  store i8 %35, ptr %39, align 1
  br label %40

40:                                               ; preds = %33
  %41 = load i32, ptr %7, align 4
  %42 = add nsw i32 %41, -1
  store i32 %42, ptr %7, align 4
  br label %13, !llvm.loop !75

43:                                               ; preds = %13
  %44 = load i32, ptr %8, align 4
  %45 = icmp ne i32 %44, 0
  %46 = zext i1 %45 to i32
  ret i32 %46
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_string_to_unsigned_integer_without_overflow_reaction(i32 noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  store i32 %0, ptr %5, align 4
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  %10 = load ptr, ptr %7, align 8
  %11 = load i32, ptr %5, align 4
  %12 = call ptr @ammunition_memset(ptr noundef %10, i32 noundef 0, i32 noundef %11)
  store i32 0, ptr %9, align 4
  br label %13

13:                                               ; preds = %43, %4
  %14 = load ptr, ptr %6, align 8
  %15 = load i8, ptr %14, align 1
  %16 = call signext i8 @ammunition_isdigit(i8 noundef zeroext %15)
  %17 = icmp ne i8 %16, 0
  br i1 %17, label %18, label %46

18:                                               ; preds = %13
  %19 = load i32, ptr %9, align 4
  %20 = icmp ne i32 %19, 0
  br i1 %20, label %26, label %21

21:                                               ; preds = %18
  %22 = load i32, ptr %5, align 4
  %23 = load ptr, ptr %7, align 8
  %24 = call i32 @ammunition_multiply_unsigned_integer_by_digit_without_overflow_reaction(i32 noundef %22, ptr noundef %23, i32 noundef 10)
  %25 = icmp ne i32 %24, 0
  br label %26

26:                                               ; preds = %21, %18
  %27 = phi i1 [ true, %18 ], [ %25, %21 ]
  %28 = zext i1 %27 to i32
  store i32 %28, ptr %9, align 4
  %29 = load i32, ptr %9, align 4
  %30 = icmp ne i32 %29, 0
  br i1 %30, label %40, label %31

31:                                               ; preds = %26
  %32 = load i32, ptr %5, align 4
  %33 = load ptr, ptr %7, align 8
  %34 = load ptr, ptr %6, align 8
  %35 = load i8, ptr %34, align 1
  %36 = sext i8 %35 to i32
  %37 = sub nsw i32 %36, 48
  %38 = call i32 @ammunition_add_digit_to_unsigned_integer_without_overflow_reaction(i32 noundef %32, ptr noundef %33, i32 noundef %37)
  %39 = icmp ne i32 %38, 0
  br label %40

40:                                               ; preds = %31, %26
  %41 = phi i1 [ true, %26 ], [ %39, %31 ]
  %42 = zext i1 %41 to i32
  store i32 %42, ptr %9, align 4
  br label %43

43:                                               ; preds = %40
  %44 = load ptr, ptr %6, align 8
  %45 = getelementptr inbounds i8, ptr %44, i32 1
  store ptr %45, ptr %6, align 8
  br label %13, !llvm.loop !76

46:                                               ; preds = %13
  %47 = load ptr, ptr %6, align 8
  %48 = load ptr, ptr %8, align 8
  store ptr %47, ptr %48, align 8
  %49 = load i32, ptr %9, align 4
  ret i32 %49
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_unsigned_integer_from_string(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  br label %8

8:                                                ; preds = %14, %3
  %9 = load ptr, ptr %5, align 8
  %10 = load i8, ptr %9, align 1
  %11 = sext i8 %10 to i32
  %12 = call i32 @ammunition_isspace(i32 noundef %11)
  %13 = icmp ne i32 %12, 0
  br i1 %13, label %14, label %17

14:                                               ; preds = %8
  %15 = load ptr, ptr %5, align 8
  %16 = getelementptr inbounds i8, ptr %15, i32 1
  store ptr %16, ptr %5, align 8
  br label %8, !llvm.loop !77

17:                                               ; preds = %8
  %18 = load i32, ptr %4, align 4
  %19 = load ptr, ptr %5, align 8
  %20 = load ptr, ptr %6, align 8
  %21 = call i32 @ammunition_string_to_unsigned_integer_without_overflow_reaction(i32 noundef %18, ptr noundef %19, ptr noundef %20, ptr noundef %7)
  store i32 %21, ptr @ammunition_overflow_bit, align 4
  %22 = load i32, ptr @ammunition_overflow_bit, align 4
  %23 = icmp ne i32 %22, 0
  br i1 %23, label %24, label %25

24:                                               ; preds = %17
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %25

25:                                               ; preds = %24, %17
  %26 = load ptr, ptr %7, align 8
  ret ptr %26
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local ptr @ammunition_integer_from_string(i32 noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  br label %10

10:                                               ; preds = %16, %3
  %11 = load ptr, ptr %5, align 8
  %12 = load i8, ptr %11, align 1
  %13 = sext i8 %12 to i32
  %14 = call i32 @ammunition_isspace(i32 noundef %13)
  %15 = icmp ne i32 %14, 0
  br i1 %15, label %16, label %19

16:                                               ; preds = %10
  %17 = load ptr, ptr %5, align 8
  %18 = getelementptr inbounds i8, ptr %17, i32 1
  store ptr %18, ptr %5, align 8
  br label %10, !llvm.loop !78

19:                                               ; preds = %10
  store i32 0, ptr %7, align 4
  %20 = load ptr, ptr %5, align 8
  %21 = load i8, ptr %20, align 1
  %22 = sext i8 %21 to i32
  %23 = icmp eq i32 %22, 43
  br i1 %23, label %24, label %27

24:                                               ; preds = %19
  %25 = load ptr, ptr %5, align 8
  %26 = getelementptr inbounds i8, ptr %25, i32 1
  store ptr %26, ptr %5, align 8
  br label %36

27:                                               ; preds = %19
  %28 = load ptr, ptr %5, align 8
  %29 = load i8, ptr %28, align 1
  %30 = sext i8 %29 to i32
  %31 = icmp eq i32 %30, 45
  br i1 %31, label %32, label %35

32:                                               ; preds = %27
  %33 = load ptr, ptr %5, align 8
  %34 = getelementptr inbounds i8, ptr %33, i32 1
  store ptr %34, ptr %5, align 8
  store i32 1, ptr %7, align 4
  br label %35

35:                                               ; preds = %32, %27
  br label %36

36:                                               ; preds = %35, %24
  %37 = load i32, ptr %4, align 4
  %38 = load ptr, ptr %5, align 8
  %39 = load ptr, ptr %6, align 8
  %40 = call i32 @ammunition_string_to_unsigned_integer_without_overflow_reaction(i32 noundef %37, ptr noundef %38, ptr noundef %39, ptr noundef %8)
  store i32 %40, ptr @ammunition_overflow_bit, align 4
  %41 = load ptr, ptr %6, align 8
  %42 = load i8, ptr %41, align 1
  %43 = zext i8 %42 to i32
  %44 = ashr i32 %43, 7
  store i32 %44, ptr %9, align 4
  %45 = load i32, ptr %7, align 4
  %46 = icmp ne i32 %45, 0
  br i1 %46, label %47, label %51

47:                                               ; preds = %36
  %48 = load i32, ptr %4, align 4
  %49 = load ptr, ptr %6, align 8
  %50 = load ptr, ptr %6, align 8
  call void @ammunition_make_complementary_code(i32 noundef %48, ptr noundef %49, ptr noundef %50)
  br label %51

51:                                               ; preds = %47, %36
  %52 = load i32, ptr @ammunition_overflow_bit, align 4
  %53 = icmp ne i32 %52, 0
  br i1 %53, label %71, label %54

54:                                               ; preds = %51
  %55 = load i32, ptr %9, align 4
  %56 = icmp ne i32 %55, 0
  br i1 %56, label %57, label %69

57:                                               ; preds = %54
  %58 = load i32, ptr %7, align 4
  %59 = icmp ne i32 %58, 0
  br i1 %59, label %60, label %67

60:                                               ; preds = %57
  %61 = load ptr, ptr %6, align 8
  %62 = load i8, ptr %61, align 1
  %63 = zext i8 %62 to i32
  %64 = ashr i32 %63, 7
  %65 = load i32, ptr %9, align 4
  %66 = icmp ne i32 %64, %65
  br label %67

67:                                               ; preds = %60, %57
  %68 = phi i1 [ true, %57 ], [ %66, %60 ]
  br label %69

69:                                               ; preds = %67, %54
  %70 = phi i1 [ false, %54 ], [ %68, %67 ]
  br label %71

71:                                               ; preds = %69, %51
  %72 = phi i1 [ true, %51 ], [ %70, %69 ]
  %73 = zext i1 %72 to i32
  store i32 %73, ptr @ammunition_overflow_bit, align 4
  %74 = load i32, ptr @ammunition_overflow_bit, align 4
  %75 = icmp ne i32 %74, 0
  br i1 %75, label %76, label %77

76:                                               ; preds = %71
  call void @ammunition_arithmetic_unsigned_overflow_reaction()
  br label %77

77:                                               ; preds = %76, %71
  %78 = load ptr, ptr %8, align 8
  ret ptr %78
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_is_zero_bit_string(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  %9 = load ptr, ptr %5, align 8
  store ptr %9, ptr %8, align 8
  %10 = load i32, ptr %7, align 4
  %11 = icmp sle i32 %10, 0
  br i1 %11, label %12, label %13

12:                                               ; preds = %3
  store i32 1, ptr %4, align 4
  br label %86

13:                                               ; preds = %3
  %14 = load i32, ptr %6, align 4
  %15 = sdiv i32 %14, 8
  %16 = load ptr, ptr %8, align 8
  %17 = sext i32 %15 to i64
  %18 = getelementptr inbounds i8, ptr %16, i64 %17
  store ptr %18, ptr %8, align 8
  %19 = load i32, ptr %6, align 4
  %20 = srem i32 %19, 8
  store i32 %20, ptr %6, align 4
  %21 = load i32, ptr %7, align 4
  %22 = load i32, ptr %6, align 4
  %23 = sub nsw i32 8, %22
  %24 = icmp slt i32 %21, %23
  br i1 %24, label %25, label %38

25:                                               ; preds = %13
  %26 = load ptr, ptr %8, align 8
  %27 = load i8, ptr %26, align 1
  %28 = zext i8 %27 to i32
  %29 = load i32, ptr %6, align 4
  %30 = shl i32 %28, %29
  %31 = load i32, ptr %7, align 4
  %32 = sub nsw i32 8, %31
  %33 = shl i32 255, %32
  %34 = and i32 %30, %33
  %35 = and i32 %34, 255
  %36 = icmp eq i32 %35, 0
  %37 = zext i1 %36 to i32
  store i32 %37, ptr %4, align 4
  br label %86

38:                                               ; preds = %13
  %39 = load i32, ptr %6, align 4
  %40 = icmp ne i32 %39, 0
  br i1 %40, label %41, label %57

41:                                               ; preds = %38
  %42 = load ptr, ptr %8, align 8
  %43 = load i8, ptr %42, align 1
  %44 = zext i8 %43 to i32
  %45 = load i32, ptr %6, align 4
  %46 = shl i32 %44, %45
  %47 = and i32 %46, 255
  %48 = icmp ne i32 %47, 0
  br i1 %48, label %49, label %50

49:                                               ; preds = %41
  store i32 0, ptr %4, align 4
  br label %86

50:                                               ; preds = %41
  %51 = load ptr, ptr %8, align 8
  %52 = getelementptr inbounds i8, ptr %51, i64 1
  store ptr %52, ptr %8, align 8
  %53 = load i32, ptr %6, align 4
  %54 = sub nsw i32 8, %53
  %55 = load i32, ptr %7, align 4
  %56 = sub nsw i32 %55, %54
  store i32 %56, ptr %7, align 4
  br label %57

57:                                               ; preds = %50, %38
  br label %58

58:                                               ; preds = %57
  br label %59

59:                                               ; preds = %68, %58
  %60 = load i32, ptr %7, align 4
  %61 = icmp sge i32 %60, 8
  br i1 %61, label %62, label %73

62:                                               ; preds = %59
  %63 = load ptr, ptr %8, align 8
  %64 = load i8, ptr %63, align 1
  %65 = zext i8 %64 to i32
  %66 = icmp ne i32 %65, 0
  br i1 %66, label %67, label %68

67:                                               ; preds = %62
  store i32 0, ptr %4, align 4
  br label %86

68:                                               ; preds = %62
  %69 = load ptr, ptr %8, align 8
  %70 = getelementptr inbounds i8, ptr %69, i32 1
  store ptr %70, ptr %8, align 8
  %71 = load i32, ptr %7, align 4
  %72 = sub nsw i32 %71, 8
  store i32 %72, ptr %7, align 4
  br label %59, !llvm.loop !79

73:                                               ; preds = %59
  %74 = load i32, ptr %7, align 4
  %75 = icmp sgt i32 %74, 0
  br i1 %75, label %76, label %85

76:                                               ; preds = %73
  %77 = load ptr, ptr %8, align 8
  %78 = load i8, ptr %77, align 1
  %79 = zext i8 %78 to i32
  %80 = load i32, ptr %7, align 4
  %81 = sub nsw i32 8, %80
  %82 = ashr i32 %79, %81
  %83 = icmp ne i32 %82, 0
  br i1 %83, label %84, label %85

84:                                               ; preds = %76
  store i32 0, ptr %4, align 4
  br label %86

85:                                               ; preds = %76, %73
  store i32 1, ptr %4, align 4
  br label %86

86:                                               ; preds = %85, %84, %67, %49, %25, %12
  %87 = load i32, ptr %4, align 4
  ret i32 %87
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_bit_string_set(ptr noundef %0, i32 noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca i8, align 1
  %11 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  store i32 %1, ptr %6, align 4
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %12 = load ptr, ptr %5, align 8
  store ptr %12, ptr %9, align 8
  %13 = load i32, ptr %8, align 4
  %14 = icmp sle i32 %13, 0
  br i1 %14, label %15, label %16

15:                                               ; preds = %4
  br label %101

16:                                               ; preds = %4
  %17 = load i32, ptr %7, align 4
  %18 = icmp ne i32 %17, 0
  %19 = zext i1 %18 to i32
  store i32 %19, ptr %7, align 4
  %20 = load i32, ptr %7, align 4
  %21 = icmp ne i32 %20, 0
  %22 = zext i1 %21 to i64
  %23 = select i1 %21, i32 255, i32 0
  %24 = trunc i32 %23 to i8
  store i8 %24, ptr %10, align 1
  %25 = load i32, ptr %6, align 4
  %26 = sdiv i32 %25, 8
  %27 = load ptr, ptr %9, align 8
  %28 = sext i32 %26 to i64
  %29 = getelementptr inbounds i8, ptr %27, i64 %28
  store ptr %29, ptr %9, align 8
  %30 = load i32, ptr %6, align 4
  %31 = srem i32 %30, 8
  store i32 %31, ptr %6, align 4
  %32 = load i32, ptr %6, align 4
  %33 = icmp ne i32 %32, 0
  br i1 %33, label %34, label %69

34:                                               ; preds = %16
  %35 = load i32, ptr %6, align 4
  %36 = sub nsw i32 8, %35
  %37 = shl i32 255, %36
  store i32 %37, ptr %11, align 4
  %38 = load i32, ptr %8, align 4
  %39 = load i32, ptr %6, align 4
  %40 = sub nsw i32 8, %39
  %41 = icmp slt i32 %38, %40
  br i1 %41, label %42, label %49

42:                                               ; preds = %34
  %43 = load i32, ptr %6, align 4
  %44 = load i32, ptr %8, align 4
  %45 = add nsw i32 %43, %44
  %46 = ashr i32 255, %45
  %47 = load i32, ptr %11, align 4
  %48 = or i32 %47, %46
  store i32 %48, ptr %11, align 4
  br label %49

49:                                               ; preds = %42, %34
  %50 = load ptr, ptr %9, align 8
  %51 = load i8, ptr %50, align 1
  %52 = zext i8 %51 to i32
  %53 = load i32, ptr %11, align 4
  %54 = and i32 %52, %53
  %55 = load i8, ptr %10, align 1
  %56 = zext i8 %55 to i32
  %57 = load i32, ptr %11, align 4
  %58 = xor i32 %57, -1
  %59 = and i32 %56, %58
  %60 = or i32 %54, %59
  %61 = trunc i32 %60 to i8
  %62 = load ptr, ptr %9, align 8
  store i8 %61, ptr %62, align 1
  %63 = load ptr, ptr %9, align 8
  %64 = getelementptr inbounds i8, ptr %63, i64 1
  store ptr %64, ptr %9, align 8
  %65 = load i32, ptr %6, align 4
  %66 = sub nsw i32 8, %65
  %67 = load i32, ptr %8, align 4
  %68 = sub nsw i32 %67, %66
  store i32 %68, ptr %8, align 4
  br label %69

69:                                               ; preds = %49, %16
  br label %70

70:                                               ; preds = %73, %69
  %71 = load i32, ptr %8, align 4
  %72 = icmp sge i32 %71, 8
  br i1 %72, label %73, label %80

73:                                               ; preds = %70
  %74 = load i8, ptr %10, align 1
  %75 = load ptr, ptr %9, align 8
  store i8 %74, ptr %75, align 1
  %76 = load ptr, ptr %9, align 8
  %77 = getelementptr inbounds i8, ptr %76, i32 1
  store ptr %77, ptr %9, align 8
  %78 = load i32, ptr %8, align 4
  %79 = sub nsw i32 %78, 8
  store i32 %79, ptr %8, align 4
  br label %70, !llvm.loop !80

80:                                               ; preds = %70
  %81 = load i32, ptr %8, align 4
  %82 = icmp sgt i32 %81, 0
  br i1 %82, label %83, label %101

83:                                               ; preds = %80
  %84 = load ptr, ptr %9, align 8
  %85 = load i8, ptr %84, align 1
  %86 = zext i8 %85 to i32
  %87 = load i32, ptr %8, align 4
  %88 = sub nsw i32 8, %87
  %89 = shl i32 255, %88
  %90 = xor i32 %89, -1
  %91 = and i32 %86, %90
  %92 = load i8, ptr %10, align 1
  %93 = zext i8 %92 to i32
  %94 = load i32, ptr %8, align 4
  %95 = sub nsw i32 8, %94
  %96 = shl i32 255, %95
  %97 = and i32 %93, %96
  %98 = or i32 %91, %97
  %99 = trunc i32 %98 to i8
  %100 = load ptr, ptr %9, align 8
  store i8 %99, ptr %100, align 1
  br label %101

101:                                              ; preds = %15, %83, %80
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_bit_string_copy(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3, i32 noundef %4) #0 {
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  store i32 %1, ptr %7, align 4
  store ptr %2, ptr %8, align 8
  store i32 %3, ptr %9, align 4
  store i32 %4, ptr %10, align 4
  %15 = load ptr, ptr %6, align 8
  store ptr %15, ptr %11, align 8
  %16 = load ptr, ptr %8, align 8
  store ptr %16, ptr %12, align 8
  %17 = load i32, ptr %10, align 4
  %18 = icmp sle i32 %17, 0
  br i1 %18, label %19, label %20

19:                                               ; preds = %5
  br label %152

20:                                               ; preds = %5
  %21 = load i32, ptr %7, align 4
  %22 = sdiv i32 %21, 8
  %23 = load ptr, ptr %11, align 8
  %24 = sext i32 %22 to i64
  %25 = getelementptr inbounds i8, ptr %23, i64 %24
  store ptr %25, ptr %11, align 8
  %26 = load i32, ptr %7, align 4
  %27 = srem i32 %26, 8
  store i32 %27, ptr %7, align 4
  %28 = load i32, ptr %9, align 4
  %29 = sdiv i32 %28, 8
  %30 = load ptr, ptr %12, align 8
  %31 = sext i32 %29 to i64
  %32 = getelementptr inbounds i8, ptr %30, i64 %31
  store ptr %32, ptr %12, align 8
  %33 = load i32, ptr %9, align 4
  %34 = srem i32 %33, 8
  store i32 %34, ptr %9, align 4
  br label %35

35:                                               ; preds = %20, %96
  %36 = load ptr, ptr %12, align 8
  %37 = load i8, ptr %36, align 1
  %38 = zext i8 %37 to i32
  %39 = load i32, ptr %9, align 4
  %40 = shl i32 %38, %39
  %41 = and i32 %40, 255
  %42 = load i32, ptr %9, align 4
  %43 = icmp ne i32 %42, 0
  br i1 %43, label %44, label %57

44:                                               ; preds = %35
  %45 = load i32, ptr %10, align 4
  %46 = load i32, ptr %9, align 4
  %47 = sub nsw i32 8, %46
  %48 = icmp sgt i32 %45, %47
  br i1 %48, label %49, label %57

49:                                               ; preds = %44
  %50 = load ptr, ptr %12, align 8
  %51 = getelementptr inbounds i8, ptr %50, i64 1
  %52 = load i8, ptr %51, align 1
  %53 = zext i8 %52 to i32
  %54 = load i32, ptr %9, align 4
  %55 = sub nsw i32 8, %54
  %56 = ashr i32 %53, %55
  br label %58

57:                                               ; preds = %44, %35
  br label %58

58:                                               ; preds = %57, %49
  %59 = phi i32 [ %56, %49 ], [ 0, %57 ]
  %60 = or i32 %41, %59
  store i32 %60, ptr %13, align 4
  %61 = load i32, ptr %10, align 4
  %62 = icmp sle i32 %61, 8
  br i1 %62, label %63, label %64

63:                                               ; preds = %58
  br label %103

64:                                               ; preds = %58
  %65 = load ptr, ptr %11, align 8
  %66 = load i8, ptr %65, align 1
  %67 = zext i8 %66 to i32
  %68 = load i32, ptr %7, align 4
  %69 = sub nsw i32 8, %68
  %70 = shl i32 255, %69
  %71 = and i32 %67, %70
  %72 = load i32, ptr %13, align 4
  %73 = load i32, ptr %7, align 4
  %74 = ashr i32 %72, %73
  %75 = or i32 %71, %74
  %76 = trunc i32 %75 to i8
  %77 = load ptr, ptr %11, align 8
  store i8 %76, ptr %77, align 1
  %78 = load i32, ptr %7, align 4
  %79 = icmp ne i32 %78, 0
  br i1 %79, label %80, label %96

80:                                               ; preds = %64
  %81 = load ptr, ptr %11, align 8
  %82 = getelementptr inbounds i8, ptr %81, i64 1
  %83 = load i8, ptr %82, align 1
  %84 = zext i8 %83 to i32
  %85 = load i32, ptr %7, align 4
  %86 = ashr i32 255, %85
  %87 = and i32 %84, %86
  %88 = load i32, ptr %13, align 4
  %89 = load i32, ptr %7, align 4
  %90 = sub nsw i32 8, %89
  %91 = shl i32 %88, %90
  %92 = or i32 %87, %91
  %93 = trunc i32 %92 to i8
  %94 = load ptr, ptr %11, align 8
  %95 = getelementptr inbounds i8, ptr %94, i64 1
  store i8 %93, ptr %95, align 1
  br label %96

96:                                               ; preds = %80, %64
  %97 = load i32, ptr %10, align 4
  %98 = sub nsw i32 %97, 8
  store i32 %98, ptr %10, align 4
  %99 = load ptr, ptr %12, align 8
  %100 = getelementptr inbounds i8, ptr %99, i32 1
  store ptr %100, ptr %12, align 8
  %101 = load ptr, ptr %11, align 8
  %102 = getelementptr inbounds i8, ptr %101, i32 1
  store ptr %102, ptr %11, align 8
  br label %35

103:                                              ; preds = %63
  %104 = load i32, ptr %7, align 4
  %105 = sub nsw i32 8, %104
  %106 = shl i32 255, %105
  %107 = load i32, ptr %7, align 4
  %108 = load i32, ptr %10, align 4
  %109 = add nsw i32 %107, %108
  %110 = ashr i32 255, %109
  %111 = or i32 %106, %110
  store i32 %111, ptr %14, align 4
  %112 = load ptr, ptr %11, align 8
  %113 = load i8, ptr %112, align 1
  %114 = zext i8 %113 to i32
  %115 = load i32, ptr %14, align 4
  %116 = and i32 %114, %115
  %117 = load i32, ptr %13, align 4
  %118 = load i32, ptr %7, align 4
  %119 = ashr i32 %117, %118
  %120 = load i32, ptr %14, align 4
  %121 = xor i32 %120, -1
  %122 = and i32 %119, %121
  %123 = or i32 %116, %122
  %124 = trunc i32 %123 to i8
  %125 = load ptr, ptr %11, align 8
  store i8 %124, ptr %125, align 1
  %126 = load i32, ptr %7, align 4
  %127 = sub nsw i32 8, %126
  %128 = load i32, ptr %10, align 4
  %129 = sub nsw i32 %128, %127
  store i32 %129, ptr %10, align 4
  %130 = load i32, ptr %10, align 4
  %131 = icmp sgt i32 %130, 0
  br i1 %131, label %132, label %152

132:                                              ; preds = %103
  %133 = load ptr, ptr %11, align 8
  %134 = getelementptr inbounds i8, ptr %133, i64 1
  %135 = load i8, ptr %134, align 1
  %136 = zext i8 %135 to i32
  %137 = load i32, ptr %10, align 4
  %138 = ashr i32 255, %137
  %139 = and i32 %136, %138
  %140 = load i32, ptr %13, align 4
  %141 = load i32, ptr %7, align 4
  %142 = sub nsw i32 8, %141
  %143 = shl i32 %140, %142
  %144 = load i32, ptr %10, align 4
  %145 = sub nsw i32 8, %144
  %146 = shl i32 255, %145
  %147 = and i32 %143, %146
  %148 = or i32 %139, %147
  %149 = trunc i32 %148 to i8
  %150 = load ptr, ptr %11, align 8
  %151 = getelementptr inbounds i8, ptr %150, i64 1
  store i8 %149, ptr %151, align 1
  br label %152

152:                                              ; preds = %19, %132, %103
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_reverse_bit_string_copy(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3, i32 noundef %4) #0 {
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  %13 = alloca i32, align 4
  %14 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  store i32 %1, ptr %7, align 4
  store ptr %2, ptr %8, align 8
  store i32 %3, ptr %9, align 4
  store i32 %4, ptr %10, align 4
  %15 = load ptr, ptr %6, align 8
  store ptr %15, ptr %11, align 8
  %16 = load ptr, ptr %8, align 8
  store ptr %16, ptr %12, align 8
  %17 = load i32, ptr %10, align 4
  %18 = icmp sle i32 %17, 0
  br i1 %18, label %19, label %20

19:                                               ; preds = %5
  br label %165

20:                                               ; preds = %5
  %21 = load i32, ptr %10, align 4
  %22 = sub nsw i32 %21, 1
  %23 = load i32, ptr %7, align 4
  %24 = add nsw i32 %23, %22
  store i32 %24, ptr %7, align 4
  %25 = load i32, ptr %7, align 4
  %26 = sdiv i32 %25, 8
  %27 = load ptr, ptr %11, align 8
  %28 = sext i32 %26 to i64
  %29 = getelementptr inbounds i8, ptr %27, i64 %28
  store ptr %29, ptr %11, align 8
  %30 = load i32, ptr %7, align 4
  %31 = srem i32 %30, 8
  store i32 %31, ptr %7, align 4
  %32 = load i32, ptr %10, align 4
  %33 = sub nsw i32 %32, 1
  %34 = load i32, ptr %9, align 4
  %35 = add nsw i32 %34, %33
  store i32 %35, ptr %9, align 4
  %36 = load i32, ptr %9, align 4
  %37 = sdiv i32 %36, 8
  %38 = load ptr, ptr %12, align 8
  %39 = sext i32 %37 to i64
  %40 = getelementptr inbounds i8, ptr %38, i64 %39
  store ptr %40, ptr %12, align 8
  %41 = load i32, ptr %9, align 4
  %42 = srem i32 %41, 8
  store i32 %42, ptr %9, align 4
  br label %43

43:                                               ; preds = %20, %107
  %44 = load ptr, ptr %12, align 8
  %45 = load i8, ptr %44, align 1
  %46 = zext i8 %45 to i32
  %47 = load i32, ptr %9, align 4
  %48 = sub nsw i32 7, %47
  %49 = ashr i32 %46, %48
  %50 = load i32, ptr %9, align 4
  %51 = icmp ne i32 %50, 7
  br i1 %51, label %52, label %65

52:                                               ; preds = %43
  %53 = load i32, ptr %10, align 4
  %54 = load i32, ptr %9, align 4
  %55 = add nsw i32 %54, 1
  %56 = icmp sgt i32 %53, %55
  br i1 %56, label %57, label %65

57:                                               ; preds = %52
  %58 = load ptr, ptr %12, align 8
  %59 = getelementptr inbounds i8, ptr %58, i64 -1
  %60 = load i8, ptr %59, align 1
  %61 = zext i8 %60 to i32
  %62 = load i32, ptr %9, align 4
  %63 = add nsw i32 %62, 1
  %64 = shl i32 %61, %63
  br label %66

65:                                               ; preds = %52, %43
  br label %66

66:                                               ; preds = %65, %57
  %67 = phi i32 [ %64, %57 ], [ 0, %65 ]
  %68 = and i32 %67, 255
  %69 = or i32 %49, %68
  store i32 %69, ptr %13, align 4
  %70 = load i32, ptr %10, align 4
  %71 = icmp sle i32 %70, 8
  br i1 %71, label %72, label %73

72:                                               ; preds = %66
  br label %114

73:                                               ; preds = %66
  %74 = load ptr, ptr %11, align 8
  %75 = load i8, ptr %74, align 1
  %76 = zext i8 %75 to i32
  %77 = load i32, ptr %7, align 4
  %78 = add nsw i32 %77, 1
  %79 = ashr i32 255, %78
  %80 = and i32 %76, %79
  %81 = load i32, ptr %13, align 4
  %82 = load i32, ptr %7, align 4
  %83 = sub nsw i32 7, %82
  %84 = shl i32 %81, %83
  %85 = or i32 %80, %84
  %86 = trunc i32 %85 to i8
  %87 = load ptr, ptr %11, align 8
  store i8 %86, ptr %87, align 1
  %88 = load i32, ptr %7, align 4
  %89 = icmp ne i32 %88, 7
  br i1 %89, label %90, label %107

90:                                               ; preds = %73
  %91 = load ptr, ptr %11, align 8
  %92 = getelementptr inbounds i8, ptr %91, i64 -1
  %93 = load i8, ptr %92, align 1
  %94 = zext i8 %93 to i32
  %95 = load i32, ptr %7, align 4
  %96 = sub nsw i32 7, %95
  %97 = shl i32 255, %96
  %98 = and i32 %94, %97
  %99 = load i32, ptr %13, align 4
  %100 = load i32, ptr %7, align 4
  %101 = add nsw i32 %100, 1
  %102 = ashr i32 %99, %101
  %103 = or i32 %98, %102
  %104 = trunc i32 %103 to i8
  %105 = load ptr, ptr %11, align 8
  %106 = getelementptr inbounds i8, ptr %105, i64 -1
  store i8 %104, ptr %106, align 1
  br label %107

107:                                              ; preds = %90, %73
  %108 = load i32, ptr %10, align 4
  %109 = sub nsw i32 %108, 8
  store i32 %109, ptr %10, align 4
  %110 = load ptr, ptr %12, align 8
  %111 = getelementptr inbounds i8, ptr %110, i32 -1
  store ptr %111, ptr %12, align 8
  %112 = load ptr, ptr %11, align 8
  %113 = getelementptr inbounds i8, ptr %112, i32 -1
  store ptr %113, ptr %11, align 8
  br label %43

114:                                              ; preds = %72
  %115 = load i32, ptr %7, align 4
  %116 = add nsw i32 %115, 1
  %117 = ashr i32 255, %116
  %118 = load i32, ptr %7, align 4
  %119 = sub nsw i32 7, %118
  %120 = load i32, ptr %10, align 4
  %121 = add nsw i32 %119, %120
  %122 = shl i32 255, %121
  %123 = or i32 %117, %122
  store i32 %123, ptr %14, align 4
  %124 = load ptr, ptr %11, align 8
  %125 = load i8, ptr %124, align 1
  %126 = zext i8 %125 to i32
  %127 = load i32, ptr %14, align 4
  %128 = and i32 %126, %127
  %129 = load i32, ptr %13, align 4
  %130 = load i32, ptr %7, align 4
  %131 = sub nsw i32 7, %130
  %132 = shl i32 %129, %131
  %133 = load i32, ptr %14, align 4
  %134 = xor i32 %133, -1
  %135 = and i32 %132, %134
  %136 = or i32 %128, %135
  %137 = trunc i32 %136 to i8
  %138 = load ptr, ptr %11, align 8
  store i8 %137, ptr %138, align 1
  %139 = load i32, ptr %7, align 4
  %140 = add nsw i32 %139, 1
  %141 = load i32, ptr %10, align 4
  %142 = sub nsw i32 %141, %140
  store i32 %142, ptr %10, align 4
  %143 = load i32, ptr %10, align 4
  %144 = icmp sgt i32 %143, 0
  br i1 %144, label %145, label %165

145:                                              ; preds = %114
  %146 = load ptr, ptr %11, align 8
  %147 = getelementptr inbounds i8, ptr %146, i64 -1
  %148 = load i8, ptr %147, align 1
  %149 = zext i8 %148 to i32
  %150 = load i32, ptr %10, align 4
  %151 = shl i32 255, %150
  %152 = and i32 %149, %151
  %153 = load i32, ptr %13, align 4
  %154 = load i32, ptr %7, align 4
  %155 = add nsw i32 %154, 1
  %156 = ashr i32 %153, %155
  %157 = load i32, ptr %10, align 4
  %158 = sub nsw i32 8, %157
  %159 = ashr i32 255, %158
  %160 = and i32 %156, %159
  %161 = or i32 %152, %160
  %162 = trunc i32 %161 to i8
  %163 = load ptr, ptr %11, align 8
  %164 = getelementptr inbounds i8, ptr %163, i64 -1
  store i8 %162, ptr %164, align 1
  br label %165

165:                                              ; preds = %19, %145, %114
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @ammunition_bit_string_move(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3, i32 noundef %4) #0 {
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  store ptr %0, ptr %6, align 8
  store i32 %1, ptr %7, align 4
  store ptr %2, ptr %8, align 8
  store i32 %3, ptr %9, align 4
  store i32 %4, ptr %10, align 4
  %13 = load ptr, ptr %6, align 8
  store ptr %13, ptr %11, align 8
  %14 = load ptr, ptr %8, align 8
  store ptr %14, ptr %12, align 8
  %15 = load i32, ptr %10, align 4
  %16 = icmp sle i32 %15, 0
  br i1 %16, label %17, label %18

17:                                               ; preds = %5
  br label %56

18:                                               ; preds = %5
  %19 = load i32, ptr %7, align 4
  %20 = sdiv i32 %19, 8
  %21 = load ptr, ptr %11, align 8
  %22 = sext i32 %20 to i64
  %23 = getelementptr inbounds i8, ptr %21, i64 %22
  store ptr %23, ptr %11, align 8
  %24 = load i32, ptr %7, align 4
  %25 = srem i32 %24, 8
  store i32 %25, ptr %7, align 4
  %26 = load i32, ptr %9, align 4
  %27 = sdiv i32 %26, 8
  %28 = load ptr, ptr %12, align 8
  %29 = sext i32 %27 to i64
  %30 = getelementptr inbounds i8, ptr %28, i64 %29
  store ptr %30, ptr %12, align 8
  %31 = load i32, ptr %9, align 4
  %32 = srem i32 %31, 8
  store i32 %32, ptr %9, align 4
  %33 = load ptr, ptr %12, align 8
  %34 = load ptr, ptr %11, align 8
  %35 = icmp ugt ptr %33, %34
  br i1 %35, label %44, label %36

36:                                               ; preds = %18
  %37 = load ptr, ptr %12, align 8
  %38 = load ptr, ptr %11, align 8
  %39 = icmp eq ptr %37, %38
  br i1 %39, label %40, label %50

40:                                               ; preds = %36
  %41 = load i32, ptr %9, align 4
  %42 = load i32, ptr %7, align 4
  %43 = icmp sgt i32 %41, %42
  br i1 %43, label %44, label %50

44:                                               ; preds = %40, %18
  %45 = load ptr, ptr %11, align 8
  %46 = load i32, ptr %7, align 4
  %47 = load ptr, ptr %12, align 8
  %48 = load i32, ptr %9, align 4
  %49 = load i32, ptr %10, align 4
  call void @ammunition_bit_string_copy(ptr noundef %45, i32 noundef %46, ptr noundef %47, i32 noundef %48, i32 noundef %49)
  br label %56

50:                                               ; preds = %40, %36
  %51 = load ptr, ptr %11, align 8
  %52 = load i32, ptr %7, align 4
  %53 = load ptr, ptr %12, align 8
  %54 = load i32, ptr %9, align 4
  %55 = load i32, ptr %10, align 4
  call void @ammunition_reverse_bit_string_copy(ptr noundef %51, i32 noundef %52, ptr noundef %53, i32 noundef %54, i32 noundef %55)
  br label %56

56:                                               ; preds = %17, %50, %44
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @ammunition_bit_string_comparison(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3, i32 noundef %4) #0 {
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i32, align 4
  store ptr %0, ptr %7, align 8
  store i32 %1, ptr %8, align 4
  store ptr %2, ptr %9, align 8
  store i32 %3, ptr %10, align 4
  store i32 %4, ptr %11, align 4
  %17 = load ptr, ptr %7, align 8
  store ptr %17, ptr %12, align 8
  %18 = load ptr, ptr %9, align 8
  store ptr %18, ptr %13, align 8
  %19 = load i32, ptr %11, align 4
  %20 = icmp sle i32 %19, 0
  br i1 %20, label %21, label %22

21:                                               ; preds = %5
  store i32 0, ptr %6, align 4
  br label %131

22:                                               ; preds = %5
  %23 = load i32, ptr %8, align 4
  %24 = sdiv i32 %23, 8
  %25 = load ptr, ptr %12, align 8
  %26 = sext i32 %24 to i64
  %27 = getelementptr inbounds i8, ptr %25, i64 %26
  store ptr %27, ptr %12, align 8
  %28 = load i32, ptr %8, align 4
  %29 = srem i32 %28, 8
  store i32 %29, ptr %8, align 4
  %30 = load i32, ptr %10, align 4
  %31 = sdiv i32 %30, 8
  %32 = load ptr, ptr %13, align 8
  %33 = sext i32 %31 to i64
  %34 = getelementptr inbounds i8, ptr %32, i64 %33
  store ptr %34, ptr %13, align 8
  %35 = load i32, ptr %10, align 4
  %36 = srem i32 %35, 8
  store i32 %36, ptr %10, align 4
  br label %37

37:                                               ; preds = %22, %102
  %38 = load ptr, ptr %12, align 8
  %39 = load i8, ptr %38, align 1
  %40 = zext i8 %39 to i32
  %41 = load i32, ptr %8, align 4
  %42 = shl i32 %40, %41
  %43 = and i32 %42, 255
  %44 = load i32, ptr %8, align 4
  %45 = icmp ne i32 %44, 0
  br i1 %45, label %46, label %59

46:                                               ; preds = %37
  %47 = load i32, ptr %11, align 4
  %48 = load i32, ptr %8, align 4
  %49 = sub nsw i32 8, %48
  %50 = icmp sgt i32 %47, %49
  br i1 %50, label %51, label %59

51:                                               ; preds = %46
  %52 = load ptr, ptr %12, align 8
  %53 = getelementptr inbounds i8, ptr %52, i64 1
  %54 = load i8, ptr %53, align 1
  %55 = zext i8 %54 to i32
  %56 = load i32, ptr %8, align 4
  %57 = sub nsw i32 8, %56
  %58 = ashr i32 %55, %57
  br label %60

59:                                               ; preds = %46, %37
  br label %60

60:                                               ; preds = %59, %51
  %61 = phi i32 [ %58, %51 ], [ 0, %59 ]
  %62 = or i32 %43, %61
  store i32 %62, ptr %14, align 4
  %63 = load ptr, ptr %13, align 8
  %64 = load i8, ptr %63, align 1
  %65 = zext i8 %64 to i32
  %66 = load i32, ptr %10, align 4
  %67 = shl i32 %65, %66
  %68 = and i32 %67, 255
  %69 = load i32, ptr %10, align 4
  %70 = icmp ne i32 %69, 0
  br i1 %70, label %71, label %84

71:                                               ; preds = %60
  %72 = load i32, ptr %11, align 4
  %73 = load i32, ptr %10, align 4
  %74 = sub nsw i32 8, %73
  %75 = icmp sgt i32 %72, %74
  br i1 %75, label %76, label %84

76:                                               ; preds = %71
  %77 = load ptr, ptr %13, align 8
  %78 = getelementptr inbounds i8, ptr %77, i64 1
  %79 = load i8, ptr %78, align 1
  %80 = zext i8 %79 to i32
  %81 = load i32, ptr %10, align 4
  %82 = sub nsw i32 8, %81
  %83 = ashr i32 %80, %82
  br label %85

84:                                               ; preds = %71, %60
  br label %85

85:                                               ; preds = %84, %76
  %86 = phi i32 [ %83, %76 ], [ 0, %84 ]
  %87 = or i32 %68, %86
  store i32 %87, ptr %15, align 4
  %88 = load i32, ptr %11, align 4
  %89 = icmp sle i32 %88, 8
  br i1 %89, label %90, label %91

90:                                               ; preds = %85
  br label %109

91:                                               ; preds = %85
  %92 = load i32, ptr %14, align 4
  %93 = load i32, ptr %15, align 4
  %94 = icmp sgt i32 %92, %93
  br i1 %94, label %95, label %96

95:                                               ; preds = %91
  store i32 1, ptr %6, align 4
  br label %131

96:                                               ; preds = %91
  %97 = load i32, ptr %14, align 4
  %98 = load i32, ptr %15, align 4
  %99 = icmp slt i32 %97, %98
  br i1 %99, label %100, label %101

100:                                              ; preds = %96
  store i32 -1, ptr %6, align 4
  br label %131

101:                                              ; preds = %96
  br label %102

102:                                              ; preds = %101
  %103 = load i32, ptr %11, align 4
  %104 = sub nsw i32 %103, 8
  store i32 %104, ptr %11, align 4
  %105 = load ptr, ptr %13, align 8
  %106 = getelementptr inbounds i8, ptr %105, i32 1
  store ptr %106, ptr %13, align 8
  %107 = load ptr, ptr %12, align 8
  %108 = getelementptr inbounds i8, ptr %107, i32 1
  store ptr %108, ptr %12, align 8
  br label %37

109:                                              ; preds = %90
  %110 = load i32, ptr %11, align 4
  %111 = sub nsw i32 8, %110
  %112 = shl i32 255, %111
  store i32 %112, ptr %16, align 4
  %113 = load i32, ptr %14, align 4
  %114 = load i32, ptr %16, align 4
  %115 = and i32 %113, %114
  %116 = load i32, ptr %15, align 4
  %117 = load i32, ptr %16, align 4
  %118 = and i32 %116, %117
  %119 = icmp sgt i32 %115, %118
  br i1 %119, label %120, label %121

120:                                              ; preds = %109
  store i32 1, ptr %6, align 4
  br label %131

121:                                              ; preds = %109
  %122 = load i32, ptr %14, align 4
  %123 = load i32, ptr %16, align 4
  %124 = and i32 %122, %123
  %125 = load i32, ptr %15, align 4
  %126 = load i32, ptr %16, align 4
  %127 = and i32 %125, %126
  %128 = icmp slt i32 %124, %127
  br i1 %128, label %129, label %130

129:                                              ; preds = %121
  store i32 -1, ptr %6, align 4
  br label %131

130:                                              ; preds = %121
  store i32 0, ptr %6, align 4
  br label %131

131:                                              ; preds = %130, %129, %120, %100, %95, %21
  %132 = load i32, ptr %6, align 4
  ret i32 %132
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

!llvm.ident = !{!0, !0, !0, !0}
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
!75 = distinct !{!75, !7}
!76 = distinct !{!76, !7}
!77 = distinct !{!77, !7}
!78 = distinct !{!78, !7}
!79 = distinct !{!79, !7}
!80 = distinct !{!80, !7}
