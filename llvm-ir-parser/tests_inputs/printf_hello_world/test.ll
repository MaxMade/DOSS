; ModuleID = 'printf_hello_world/test.c'
source_filename = "printf_hello_world/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

@.str = private unnamed_addr constant [3 x i8] c"%s\00", align 1
@.str.1 = private unnamed_addr constant [14 x i8] c"Hello World!\0A\00", align 1
@.str.2 = private unnamed_addr constant [2 x i8] c"0\00", align 1
@print_integer.DIGIT = internal constant [17 x i8] c"0123456789abcdef\00", align 16
@print_integer.DIGIT_UPPER = internal constant [17 x i8] c"0123456789ABCDEF\00", align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @printf(ptr noundef %0, ...) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  store ptr %0, ptr %2, align 8
  %4 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0
  call void @llvm.va_start(ptr %4)
  %5 = load ptr, ptr %2, align 8
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0
  %7 = call i32 @do_vprintf(ptr noundef @sout, ptr noundef null, ptr noundef %5, ptr noundef %6)
  %8 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0
  call void @llvm.va_end(ptr %8)
  ret i32 1
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #1

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @do_vprintf(ptr noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i8, align 1
  %10 = alloca i32, align 4
  %11 = alloca i32, align 4
  %12 = alloca i8, align 1
  %13 = alloca i64, align 8
  %14 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8
  store ptr %1, ptr %6, align 8
  store ptr %2, ptr %7, align 8
  store ptr %3, ptr %8, align 8
  br label %15

15:                                               ; preds = %593, %4
  %16 = load ptr, ptr %7, align 8
  %17 = load i8, ptr %16, align 1
  %18 = sext i8 %17 to i32
  %19 = icmp ne i32 %18, 0
  br i1 %19, label %20, label %596

20:                                               ; preds = %15
  %21 = load ptr, ptr %7, align 8
  %22 = load i8, ptr %21, align 1
  %23 = sext i8 %22 to i32
  %24 = icmp ne i32 %23, 37
  br i1 %24, label %25, label %30

25:                                               ; preds = %20
  %26 = load ptr, ptr %5, align 8
  %27 = load ptr, ptr %6, align 8
  %28 = load ptr, ptr %7, align 8
  %29 = load i8, ptr %28, align 1
  call void @put_char(ptr noundef %26, ptr noundef %27, i8 noundef signext %29)
  br label %592

30:                                               ; preds = %20
  %31 = load ptr, ptr %7, align 8
  %32 = getelementptr inbounds i8, ptr %31, i32 1
  store ptr %32, ptr %7, align 8
  %33 = load ptr, ptr %7, align 8
  %34 = load i8, ptr %33, align 1
  %35 = sext i8 %34 to i32
  switch i32 %35, label %41 [
    i32 45, label %36
    i32 43, label %36
    i32 32, label %36
    i32 48, label %36
  ]

36:                                               ; preds = %30, %30, %30, %30
  %37 = load ptr, ptr %7, align 8
  %38 = load i8, ptr %37, align 1
  store i8 %38, ptr %9, align 1
  %39 = load ptr, ptr %7, align 8
  %40 = getelementptr inbounds i8, ptr %39, i32 1
  store ptr %40, ptr %7, align 8
  br label %42

41:                                               ; preds = %30
  store i8 0, ptr %9, align 1
  br label %42

42:                                               ; preds = %41, %36
  %43 = load ptr, ptr %7, align 8
  %44 = load i8, ptr %43, align 1
  %45 = sext i8 %44 to i32
  %46 = icmp sle i32 48, %45
  br i1 %46, label %47, label %77

47:                                               ; preds = %42
  %48 = load ptr, ptr %7, align 8
  %49 = load i8, ptr %48, align 1
  %50 = sext i8 %49 to i32
  %51 = icmp sle i32 %50, 57
  br i1 %51, label %52, label %77

52:                                               ; preds = %47
  store i32 0, ptr %10, align 4
  br label %53

53:                                               ; preds = %65, %52
  %54 = load ptr, ptr %7, align 8
  %55 = load i8, ptr %54, align 1
  %56 = sext i8 %55 to i32
  %57 = icmp sle i32 48, %56
  br i1 %57, label %58, label %63

58:                                               ; preds = %53
  %59 = load ptr, ptr %7, align 8
  %60 = load i8, ptr %59, align 1
  %61 = sext i8 %60 to i32
  %62 = icmp sle i32 %61, 57
  br label %63

63:                                               ; preds = %58, %53
  %64 = phi i1 [ false, %53 ], [ %62, %58 ]
  br i1 %64, label %65, label %76

65:                                               ; preds = %63
  %66 = load i32, ptr %10, align 4
  %67 = mul nsw i32 %66, 10
  store i32 %67, ptr %10, align 4
  %68 = load ptr, ptr %7, align 8
  %69 = load i8, ptr %68, align 1
  %70 = sext i8 %69 to i32
  %71 = sub nsw i32 %70, 48
  %72 = load i32, ptr %10, align 4
  %73 = add nsw i32 %72, %71
  store i32 %73, ptr %10, align 4
  %74 = load ptr, ptr %7, align 8
  %75 = getelementptr inbounds i8, ptr %74, i32 1
  store ptr %75, ptr %7, align 8
  br label %53, !llvm.loop !6

76:                                               ; preds = %63
  br label %78

77:                                               ; preds = %47, %42
  store i32 0, ptr %10, align 4
  br label %78

78:                                               ; preds = %77, %76
  %79 = load ptr, ptr %7, align 8
  %80 = load i8, ptr %79, align 1
  %81 = sext i8 %80 to i32
  %82 = icmp eq i32 %81, 46
  br i1 %82, label %83, label %110

83:                                               ; preds = %78
  %84 = load ptr, ptr %7, align 8
  %85 = getelementptr inbounds i8, ptr %84, i32 1
  store ptr %85, ptr %7, align 8
  store i32 0, ptr %11, align 4
  br label %86

86:                                               ; preds = %98, %83
  %87 = load ptr, ptr %7, align 8
  %88 = load i8, ptr %87, align 1
  %89 = sext i8 %88 to i32
  %90 = icmp sle i32 48, %89
  br i1 %90, label %91, label %96

91:                                               ; preds = %86
  %92 = load ptr, ptr %7, align 8
  %93 = load i8, ptr %92, align 1
  %94 = sext i8 %93 to i32
  %95 = icmp sle i32 %94, 57
  br label %96

96:                                               ; preds = %91, %86
  %97 = phi i1 [ false, %86 ], [ %95, %91 ]
  br i1 %97, label %98, label %109

98:                                               ; preds = %96
  %99 = load i32, ptr %11, align 4
  %100 = mul nsw i32 %99, 10
  store i32 %100, ptr %11, align 4
  %101 = load ptr, ptr %7, align 8
  %102 = load i8, ptr %101, align 1
  %103 = sext i8 %102 to i32
  %104 = sub nsw i32 %103, 48
  %105 = load i32, ptr %11, align 4
  %106 = add nsw i32 %105, %104
  store i32 %106, ptr %11, align 4
  %107 = load ptr, ptr %7, align 8
  %108 = getelementptr inbounds i8, ptr %107, i32 1
  store ptr %108, ptr %7, align 8
  br label %86, !llvm.loop !8

109:                                              ; preds = %96
  br label %111

110:                                              ; preds = %78
  store i32 1, ptr %11, align 4
  br label %111

111:                                              ; preds = %110, %109
  %112 = load ptr, ptr %7, align 8
  %113 = load i8, ptr %112, align 1
  %114 = sext i8 %113 to i32
  switch i32 %114, label %129 [
    i32 104, label %115
    i32 108, label %118
    i32 122, label %118
  ]

115:                                              ; preds = %111
  store i8 104, ptr %12, align 1
  %116 = load ptr, ptr %7, align 8
  %117 = getelementptr inbounds i8, ptr %116, i32 1
  store ptr %117, ptr %7, align 8
  br label %130

118:                                              ; preds = %111, %111
  store i8 108, ptr %12, align 1
  %119 = load ptr, ptr %7, align 8
  %120 = getelementptr inbounds i8, ptr %119, i32 1
  store ptr %120, ptr %7, align 8
  %121 = load ptr, ptr %7, align 8
  %122 = load i8, ptr %121, align 1
  %123 = sext i8 %122 to i32
  %124 = icmp eq i32 %123, 108
  br i1 %124, label %125, label %128

125:                                              ; preds = %118
  store i8 76, ptr %12, align 1
  %126 = load ptr, ptr %7, align 8
  %127 = getelementptr inbounds i8, ptr %126, i32 1
  store ptr %127, ptr %7, align 8
  br label %128

128:                                              ; preds = %125, %118
  br label %130

129:                                              ; preds = %111
  store i8 0, ptr %12, align 1
  br label %130

130:                                              ; preds = %129, %128, %115
  %131 = load ptr, ptr %7, align 8
  %132 = load i8, ptr %131, align 1
  %133 = sext i8 %132 to i32
  switch i32 %133, label %583 [
    i32 37, label %134
    i32 99, label %137
    i32 117, label %157
    i32 111, label %251
    i32 120, label %345
    i32 88, label %345
    i32 100, label %444
    i32 105, label %444
    i32 112, label %538
    i32 115, label %561
  ]

134:                                              ; preds = %130
  %135 = load ptr, ptr %5, align 8
  %136 = load ptr, ptr %6, align 8
  call void @put_char(ptr noundef %135, ptr noundef %136, i8 noundef signext 37)
  br label %590

137:                                              ; preds = %130
  %138 = load ptr, ptr %5, align 8
  %139 = load ptr, ptr %6, align 8
  %140 = load ptr, ptr %8, align 8
  %141 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 0
  %142 = load i32, ptr %141, align 8
  %143 = icmp ule i32 %142, 40
  br i1 %143, label %144, label %149

144:                                              ; preds = %137
  %145 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 3
  %146 = load ptr, ptr %145, align 8
  %147 = getelementptr i8, ptr %146, i32 %142
  %148 = add i32 %142, 8
  store i32 %148, ptr %141, align 8
  br label %153

149:                                              ; preds = %137
  %150 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 2
  %151 = load ptr, ptr %150, align 8
  %152 = getelementptr i8, ptr %151, i32 8
  store ptr %152, ptr %150, align 8
  br label %153

153:                                              ; preds = %149, %144
  %154 = phi ptr [ %147, %144 ], [ %151, %149 ]
  %155 = load i32, ptr %154, align 4
  %156 = trunc i32 %155 to i8
  call void @put_char(ptr noundef %138, ptr noundef %139, i8 noundef signext %156)
  br label %590

157:                                              ; preds = %130
  %158 = load i8, ptr %12, align 1
  %159 = sext i8 %158 to i32
  %160 = icmp eq i32 %159, 76
  br i1 %160, label %161, label %178

161:                                              ; preds = %157
  %162 = load ptr, ptr %8, align 8
  %163 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 0
  %164 = load i32, ptr %163, align 8
  %165 = icmp ule i32 %164, 40
  br i1 %165, label %166, label %171

166:                                              ; preds = %161
  %167 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 3
  %168 = load ptr, ptr %167, align 8
  %169 = getelementptr i8, ptr %168, i32 %164
  %170 = add i32 %164, 8
  store i32 %170, ptr %163, align 8
  br label %175

171:                                              ; preds = %161
  %172 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 2
  %173 = load ptr, ptr %172, align 8
  %174 = getelementptr i8, ptr %173, i32 8
  store ptr %174, ptr %172, align 8
  br label %175

175:                                              ; preds = %171, %166
  %176 = phi ptr [ %169, %166 ], [ %173, %171 ]
  %177 = load i64, ptr %176, align 8
  store i64 %177, ptr %13, align 8
  br label %242

178:                                              ; preds = %157
  %179 = load i8, ptr %12, align 1
  %180 = sext i8 %179 to i32
  %181 = icmp eq i32 %180, 108
  br i1 %181, label %182, label %199

182:                                              ; preds = %178
  %183 = load ptr, ptr %8, align 8
  %184 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 0
  %185 = load i32, ptr %184, align 8
  %186 = icmp ule i32 %185, 40
  br i1 %186, label %187, label %192

187:                                              ; preds = %182
  %188 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 3
  %189 = load ptr, ptr %188, align 8
  %190 = getelementptr i8, ptr %189, i32 %185
  %191 = add i32 %185, 8
  store i32 %191, ptr %184, align 8
  br label %196

192:                                              ; preds = %182
  %193 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 2
  %194 = load ptr, ptr %193, align 8
  %195 = getelementptr i8, ptr %194, i32 8
  store ptr %195, ptr %193, align 8
  br label %196

196:                                              ; preds = %192, %187
  %197 = phi ptr [ %190, %187 ], [ %194, %192 ]
  %198 = load i64, ptr %197, align 8
  store i64 %198, ptr %13, align 8
  br label %241

199:                                              ; preds = %178
  %200 = load i8, ptr %12, align 1
  %201 = sext i8 %200 to i32
  %202 = icmp eq i32 %201, 104
  br i1 %202, label %203, label %222

203:                                              ; preds = %199
  %204 = load ptr, ptr %8, align 8
  %205 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 0
  %206 = load i32, ptr %205, align 8
  %207 = icmp ule i32 %206, 40
  br i1 %207, label %208, label %213

208:                                              ; preds = %203
  %209 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 3
  %210 = load ptr, ptr %209, align 8
  %211 = getelementptr i8, ptr %210, i32 %206
  %212 = add i32 %206, 8
  store i32 %212, ptr %205, align 8
  br label %217

213:                                              ; preds = %203
  %214 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 2
  %215 = load ptr, ptr %214, align 8
  %216 = getelementptr i8, ptr %215, i32 8
  store ptr %216, ptr %214, align 8
  br label %217

217:                                              ; preds = %213, %208
  %218 = phi ptr [ %211, %208 ], [ %215, %213 ]
  %219 = load i32, ptr %218, align 4
  %220 = trunc i32 %219 to i16
  %221 = zext i16 %220 to i64
  store i64 %221, ptr %13, align 8
  br label %240

222:                                              ; preds = %199
  %223 = load ptr, ptr %8, align 8
  %224 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 0
  %225 = load i32, ptr %224, align 8
  %226 = icmp ule i32 %225, 40
  br i1 %226, label %227, label %232

227:                                              ; preds = %222
  %228 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 3
  %229 = load ptr, ptr %228, align 8
  %230 = getelementptr i8, ptr %229, i32 %225
  %231 = add i32 %225, 8
  store i32 %231, ptr %224, align 8
  br label %236

232:                                              ; preds = %222
  %233 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 2
  %234 = load ptr, ptr %233, align 8
  %235 = getelementptr i8, ptr %234, i32 8
  store ptr %235, ptr %233, align 8
  br label %236

236:                                              ; preds = %232, %227
  %237 = phi ptr [ %230, %227 ], [ %234, %232 ]
  %238 = load i32, ptr %237, align 4
  %239 = zext i32 %238 to i64
  store i64 %239, ptr %13, align 8
  br label %240

240:                                              ; preds = %236, %217
  br label %241

241:                                              ; preds = %240, %196
  br label %242

242:                                              ; preds = %241, %175
  %243 = load ptr, ptr %5, align 8
  %244 = load ptr, ptr %6, align 8
  %245 = load i8, ptr %9, align 1
  %246 = load i32, ptr %10, align 4
  %247 = sext i32 %246 to i64
  %248 = load i32, ptr %11, align 4
  %249 = sext i32 %248 to i64
  %250 = load i64, ptr %13, align 8
  call void @print_formated_integer(ptr noundef %243, ptr noundef %244, i8 noundef signext %245, i64 noundef %247, i64 noundef %249, i32 noundef 0, i64 noundef %250, i32 noundef 10, i32 noundef 0)
  br label %590

251:                                              ; preds = %130
  %252 = load i8, ptr %12, align 1
  %253 = sext i8 %252 to i32
  %254 = icmp eq i32 %253, 76
  br i1 %254, label %255, label %272

255:                                              ; preds = %251
  %256 = load ptr, ptr %8, align 8
  %257 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 0
  %258 = load i32, ptr %257, align 8
  %259 = icmp ule i32 %258, 40
  br i1 %259, label %260, label %265

260:                                              ; preds = %255
  %261 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 3
  %262 = load ptr, ptr %261, align 8
  %263 = getelementptr i8, ptr %262, i32 %258
  %264 = add i32 %258, 8
  store i32 %264, ptr %257, align 8
  br label %269

265:                                              ; preds = %255
  %266 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 2
  %267 = load ptr, ptr %266, align 8
  %268 = getelementptr i8, ptr %267, i32 8
  store ptr %268, ptr %266, align 8
  br label %269

269:                                              ; preds = %265, %260
  %270 = phi ptr [ %263, %260 ], [ %267, %265 ]
  %271 = load i64, ptr %270, align 8
  store i64 %271, ptr %13, align 8
  br label %336

272:                                              ; preds = %251
  %273 = load i8, ptr %12, align 1
  %274 = sext i8 %273 to i32
  %275 = icmp eq i32 %274, 108
  br i1 %275, label %276, label %293

276:                                              ; preds = %272
  %277 = load ptr, ptr %8, align 8
  %278 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 0
  %279 = load i32, ptr %278, align 8
  %280 = icmp ule i32 %279, 40
  br i1 %280, label %281, label %286

281:                                              ; preds = %276
  %282 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 3
  %283 = load ptr, ptr %282, align 8
  %284 = getelementptr i8, ptr %283, i32 %279
  %285 = add i32 %279, 8
  store i32 %285, ptr %278, align 8
  br label %290

286:                                              ; preds = %276
  %287 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 2
  %288 = load ptr, ptr %287, align 8
  %289 = getelementptr i8, ptr %288, i32 8
  store ptr %289, ptr %287, align 8
  br label %290

290:                                              ; preds = %286, %281
  %291 = phi ptr [ %284, %281 ], [ %288, %286 ]
  %292 = load i64, ptr %291, align 8
  store i64 %292, ptr %13, align 8
  br label %335

293:                                              ; preds = %272
  %294 = load i8, ptr %12, align 1
  %295 = sext i8 %294 to i32
  %296 = icmp eq i32 %295, 104
  br i1 %296, label %297, label %316

297:                                              ; preds = %293
  %298 = load ptr, ptr %8, align 8
  %299 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 0
  %300 = load i32, ptr %299, align 8
  %301 = icmp ule i32 %300, 40
  br i1 %301, label %302, label %307

302:                                              ; preds = %297
  %303 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 3
  %304 = load ptr, ptr %303, align 8
  %305 = getelementptr i8, ptr %304, i32 %300
  %306 = add i32 %300, 8
  store i32 %306, ptr %299, align 8
  br label %311

307:                                              ; preds = %297
  %308 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 2
  %309 = load ptr, ptr %308, align 8
  %310 = getelementptr i8, ptr %309, i32 8
  store ptr %310, ptr %308, align 8
  br label %311

311:                                              ; preds = %307, %302
  %312 = phi ptr [ %305, %302 ], [ %309, %307 ]
  %313 = load i32, ptr %312, align 4
  %314 = trunc i32 %313 to i16
  %315 = zext i16 %314 to i64
  store i64 %315, ptr %13, align 8
  br label %334

316:                                              ; preds = %293
  %317 = load ptr, ptr %8, align 8
  %318 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 0
  %319 = load i32, ptr %318, align 8
  %320 = icmp ule i32 %319, 40
  br i1 %320, label %321, label %326

321:                                              ; preds = %316
  %322 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 3
  %323 = load ptr, ptr %322, align 8
  %324 = getelementptr i8, ptr %323, i32 %319
  %325 = add i32 %319, 8
  store i32 %325, ptr %318, align 8
  br label %330

326:                                              ; preds = %316
  %327 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 2
  %328 = load ptr, ptr %327, align 8
  %329 = getelementptr i8, ptr %328, i32 8
  store ptr %329, ptr %327, align 8
  br label %330

330:                                              ; preds = %326, %321
  %331 = phi ptr [ %324, %321 ], [ %328, %326 ]
  %332 = load i32, ptr %331, align 4
  %333 = zext i32 %332 to i64
  store i64 %333, ptr %13, align 8
  br label %334

334:                                              ; preds = %330, %311
  br label %335

335:                                              ; preds = %334, %290
  br label %336

336:                                              ; preds = %335, %269
  %337 = load ptr, ptr %5, align 8
  %338 = load ptr, ptr %6, align 8
  %339 = load i8, ptr %9, align 1
  %340 = load i32, ptr %10, align 4
  %341 = sext i32 %340 to i64
  %342 = load i32, ptr %11, align 4
  %343 = sext i32 %342 to i64
  %344 = load i64, ptr %13, align 8
  call void @print_formated_integer(ptr noundef %337, ptr noundef %338, i8 noundef signext %339, i64 noundef %341, i64 noundef %343, i32 noundef 0, i64 noundef %344, i32 noundef 8, i32 noundef 0)
  br label %590

345:                                              ; preds = %130, %130
  %346 = load i8, ptr %12, align 1
  %347 = sext i8 %346 to i32
  %348 = icmp eq i32 %347, 76
  br i1 %348, label %349, label %366

349:                                              ; preds = %345
  %350 = load ptr, ptr %8, align 8
  %351 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 0
  %352 = load i32, ptr %351, align 8
  %353 = icmp ule i32 %352, 40
  br i1 %353, label %354, label %359

354:                                              ; preds = %349
  %355 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 3
  %356 = load ptr, ptr %355, align 8
  %357 = getelementptr i8, ptr %356, i32 %352
  %358 = add i32 %352, 8
  store i32 %358, ptr %351, align 8
  br label %363

359:                                              ; preds = %349
  %360 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 2
  %361 = load ptr, ptr %360, align 8
  %362 = getelementptr i8, ptr %361, i32 8
  store ptr %362, ptr %360, align 8
  br label %363

363:                                              ; preds = %359, %354
  %364 = phi ptr [ %357, %354 ], [ %361, %359 ]
  %365 = load i64, ptr %364, align 8
  store i64 %365, ptr %13, align 8
  br label %430

366:                                              ; preds = %345
  %367 = load i8, ptr %12, align 1
  %368 = sext i8 %367 to i32
  %369 = icmp eq i32 %368, 108
  br i1 %369, label %370, label %387

370:                                              ; preds = %366
  %371 = load ptr, ptr %8, align 8
  %372 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 0
  %373 = load i32, ptr %372, align 8
  %374 = icmp ule i32 %373, 40
  br i1 %374, label %375, label %380

375:                                              ; preds = %370
  %376 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 3
  %377 = load ptr, ptr %376, align 8
  %378 = getelementptr i8, ptr %377, i32 %373
  %379 = add i32 %373, 8
  store i32 %379, ptr %372, align 8
  br label %384

380:                                              ; preds = %370
  %381 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 2
  %382 = load ptr, ptr %381, align 8
  %383 = getelementptr i8, ptr %382, i32 8
  store ptr %383, ptr %381, align 8
  br label %384

384:                                              ; preds = %380, %375
  %385 = phi ptr [ %378, %375 ], [ %382, %380 ]
  %386 = load i64, ptr %385, align 8
  store i64 %386, ptr %13, align 8
  br label %429

387:                                              ; preds = %366
  %388 = load i8, ptr %12, align 1
  %389 = sext i8 %388 to i32
  %390 = icmp eq i32 %389, 104
  br i1 %390, label %391, label %410

391:                                              ; preds = %387
  %392 = load ptr, ptr %8, align 8
  %393 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 0
  %394 = load i32, ptr %393, align 8
  %395 = icmp ule i32 %394, 40
  br i1 %395, label %396, label %401

396:                                              ; preds = %391
  %397 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 3
  %398 = load ptr, ptr %397, align 8
  %399 = getelementptr i8, ptr %398, i32 %394
  %400 = add i32 %394, 8
  store i32 %400, ptr %393, align 8
  br label %405

401:                                              ; preds = %391
  %402 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 2
  %403 = load ptr, ptr %402, align 8
  %404 = getelementptr i8, ptr %403, i32 8
  store ptr %404, ptr %402, align 8
  br label %405

405:                                              ; preds = %401, %396
  %406 = phi ptr [ %399, %396 ], [ %403, %401 ]
  %407 = load i32, ptr %406, align 4
  %408 = trunc i32 %407 to i16
  %409 = zext i16 %408 to i64
  store i64 %409, ptr %13, align 8
  br label %428

410:                                              ; preds = %387
  %411 = load ptr, ptr %8, align 8
  %412 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 0
  %413 = load i32, ptr %412, align 8
  %414 = icmp ule i32 %413, 40
  br i1 %414, label %415, label %420

415:                                              ; preds = %410
  %416 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 3
  %417 = load ptr, ptr %416, align 8
  %418 = getelementptr i8, ptr %417, i32 %413
  %419 = add i32 %413, 8
  store i32 %419, ptr %412, align 8
  br label %424

420:                                              ; preds = %410
  %421 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 2
  %422 = load ptr, ptr %421, align 8
  %423 = getelementptr i8, ptr %422, i32 8
  store ptr %423, ptr %421, align 8
  br label %424

424:                                              ; preds = %420, %415
  %425 = phi ptr [ %418, %415 ], [ %422, %420 ]
  %426 = load i32, ptr %425, align 4
  %427 = zext i32 %426 to i64
  store i64 %427, ptr %13, align 8
  br label %428

428:                                              ; preds = %424, %405
  br label %429

429:                                              ; preds = %428, %384
  br label %430

430:                                              ; preds = %429, %363
  %431 = load ptr, ptr %5, align 8
  %432 = load ptr, ptr %6, align 8
  %433 = load i8, ptr %9, align 1
  %434 = load i32, ptr %10, align 4
  %435 = sext i32 %434 to i64
  %436 = load i32, ptr %11, align 4
  %437 = sext i32 %436 to i64
  %438 = load i64, ptr %13, align 8
  %439 = load ptr, ptr %7, align 8
  %440 = load i8, ptr %439, align 1
  %441 = sext i8 %440 to i32
  %442 = icmp eq i32 %441, 88
  %443 = zext i1 %442 to i32
  call void @print_formated_integer(ptr noundef %431, ptr noundef %432, i8 noundef signext %433, i64 noundef %435, i64 noundef %437, i32 noundef 0, i64 noundef %438, i32 noundef 16, i32 noundef %443)
  br label %590

444:                                              ; preds = %130, %130
  %445 = load i8, ptr %12, align 1
  %446 = sext i8 %445 to i32
  %447 = icmp eq i32 %446, 76
  br i1 %447, label %448, label %465

448:                                              ; preds = %444
  %449 = load ptr, ptr %8, align 8
  %450 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 0
  %451 = load i32, ptr %450, align 8
  %452 = icmp ule i32 %451, 40
  br i1 %452, label %453, label %458

453:                                              ; preds = %448
  %454 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 3
  %455 = load ptr, ptr %454, align 8
  %456 = getelementptr i8, ptr %455, i32 %451
  %457 = add i32 %451, 8
  store i32 %457, ptr %450, align 8
  br label %462

458:                                              ; preds = %448
  %459 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 2
  %460 = load ptr, ptr %459, align 8
  %461 = getelementptr i8, ptr %460, i32 8
  store ptr %461, ptr %459, align 8
  br label %462

462:                                              ; preds = %458, %453
  %463 = phi ptr [ %456, %453 ], [ %460, %458 ]
  %464 = load i64, ptr %463, align 8
  store i64 %464, ptr %13, align 8
  br label %529

465:                                              ; preds = %444
  %466 = load i8, ptr %12, align 1
  %467 = sext i8 %466 to i32
  %468 = icmp eq i32 %467, 108
  br i1 %468, label %469, label %486

469:                                              ; preds = %465
  %470 = load ptr, ptr %8, align 8
  %471 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 0
  %472 = load i32, ptr %471, align 8
  %473 = icmp ule i32 %472, 40
  br i1 %473, label %474, label %479

474:                                              ; preds = %469
  %475 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 3
  %476 = load ptr, ptr %475, align 8
  %477 = getelementptr i8, ptr %476, i32 %472
  %478 = add i32 %472, 8
  store i32 %478, ptr %471, align 8
  br label %483

479:                                              ; preds = %469
  %480 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 2
  %481 = load ptr, ptr %480, align 8
  %482 = getelementptr i8, ptr %481, i32 8
  store ptr %482, ptr %480, align 8
  br label %483

483:                                              ; preds = %479, %474
  %484 = phi ptr [ %477, %474 ], [ %481, %479 ]
  %485 = load i64, ptr %484, align 8
  store i64 %485, ptr %13, align 8
  br label %528

486:                                              ; preds = %465
  %487 = load i8, ptr %12, align 1
  %488 = sext i8 %487 to i32
  %489 = icmp eq i32 %488, 104
  br i1 %489, label %490, label %509

490:                                              ; preds = %486
  %491 = load ptr, ptr %8, align 8
  %492 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 0
  %493 = load i32, ptr %492, align 8
  %494 = icmp ule i32 %493, 40
  br i1 %494, label %495, label %500

495:                                              ; preds = %490
  %496 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 3
  %497 = load ptr, ptr %496, align 8
  %498 = getelementptr i8, ptr %497, i32 %493
  %499 = add i32 %493, 8
  store i32 %499, ptr %492, align 8
  br label %504

500:                                              ; preds = %490
  %501 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 2
  %502 = load ptr, ptr %501, align 8
  %503 = getelementptr i8, ptr %502, i32 8
  store ptr %503, ptr %501, align 8
  br label %504

504:                                              ; preds = %500, %495
  %505 = phi ptr [ %498, %495 ], [ %502, %500 ]
  %506 = load i32, ptr %505, align 4
  %507 = trunc i32 %506 to i16
  %508 = sext i16 %507 to i64
  store i64 %508, ptr %13, align 8
  br label %527

509:                                              ; preds = %486
  %510 = load ptr, ptr %8, align 8
  %511 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 0
  %512 = load i32, ptr %511, align 8
  %513 = icmp ule i32 %512, 40
  br i1 %513, label %514, label %519

514:                                              ; preds = %509
  %515 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 3
  %516 = load ptr, ptr %515, align 8
  %517 = getelementptr i8, ptr %516, i32 %512
  %518 = add i32 %512, 8
  store i32 %518, ptr %511, align 8
  br label %523

519:                                              ; preds = %509
  %520 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 2
  %521 = load ptr, ptr %520, align 8
  %522 = getelementptr i8, ptr %521, i32 8
  store ptr %522, ptr %520, align 8
  br label %523

523:                                              ; preds = %519, %514
  %524 = phi ptr [ %517, %514 ], [ %521, %519 ]
  %525 = load i32, ptr %524, align 4
  %526 = sext i32 %525 to i64
  store i64 %526, ptr %13, align 8
  br label %527

527:                                              ; preds = %523, %504
  br label %528

528:                                              ; preds = %527, %483
  br label %529

529:                                              ; preds = %528, %462
  %530 = load ptr, ptr %5, align 8
  %531 = load ptr, ptr %6, align 8
  %532 = load i8, ptr %9, align 1
  %533 = load i32, ptr %10, align 4
  %534 = sext i32 %533 to i64
  %535 = load i32, ptr %11, align 4
  %536 = sext i32 %535 to i64
  %537 = load i64, ptr %13, align 8
  call void @print_formated_integer(ptr noundef %530, ptr noundef %531, i8 noundef signext %532, i64 noundef %534, i64 noundef %536, i32 noundef 1, i64 noundef %537, i32 noundef 10, i32 noundef 0)
  br label %590

538:                                              ; preds = %130
  %539 = load ptr, ptr %8, align 8
  %540 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 0
  %541 = load i32, ptr %540, align 8
  %542 = icmp ule i32 %541, 40
  br i1 %542, label %543, label %548

543:                                              ; preds = %538
  %544 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 3
  %545 = load ptr, ptr %544, align 8
  %546 = getelementptr i8, ptr %545, i32 %541
  %547 = add i32 %541, 8
  store i32 %547, ptr %540, align 8
  br label %552

548:                                              ; preds = %538
  %549 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 2
  %550 = load ptr, ptr %549, align 8
  %551 = getelementptr i8, ptr %550, i32 8
  store ptr %551, ptr %549, align 8
  br label %552

552:                                              ; preds = %548, %543
  %553 = phi ptr [ %546, %543 ], [ %550, %548 ]
  %554 = load ptr, ptr %553, align 8
  store ptr %554, ptr %14, align 8
  %555 = load ptr, ptr %5, align 8
  %556 = load ptr, ptr %6, align 8
  %557 = load i32, ptr %10, align 4
  %558 = sext i32 %557 to i64
  %559 = load ptr, ptr %14, align 8
  %560 = ptrtoint ptr %559 to i64
  call void @print_formated_integer(ptr noundef %555, ptr noundef %556, i8 noundef signext 48, i64 noundef %558, i64 noundef 16, i32 noundef 0, i64 noundef %560, i32 noundef 16, i32 noundef 0)
  br label %590

561:                                              ; preds = %130
  %562 = load ptr, ptr %8, align 8
  %563 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 0
  %564 = load i32, ptr %563, align 8
  %565 = icmp ule i32 %564, 40
  br i1 %565, label %566, label %571

566:                                              ; preds = %561
  %567 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 3
  %568 = load ptr, ptr %567, align 8
  %569 = getelementptr i8, ptr %568, i32 %564
  %570 = add i32 %564, 8
  store i32 %570, ptr %563, align 8
  br label %575

571:                                              ; preds = %561
  %572 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 2
  %573 = load ptr, ptr %572, align 8
  %574 = getelementptr i8, ptr %573, i32 8
  store ptr %574, ptr %572, align 8
  br label %575

575:                                              ; preds = %571, %566
  %576 = phi ptr [ %569, %566 ], [ %573, %571 ]
  %577 = load ptr, ptr %576, align 8
  store ptr %577, ptr %14, align 8
  %578 = load ptr, ptr %5, align 8
  %579 = load ptr, ptr %6, align 8
  %580 = load i8, ptr %9, align 1
  %581 = load i32, ptr %10, align 4
  %582 = load ptr, ptr %14, align 8
  call void @print_formated_string(ptr noundef %578, ptr noundef %579, i8 noundef signext %580, i32 noundef %581, ptr noundef %582)
  br label %590

583:                                              ; preds = %130
  %584 = load ptr, ptr %5, align 8
  %585 = load ptr, ptr %6, align 8
  call void @put_char(ptr noundef %584, ptr noundef %585, i8 noundef signext 37)
  %586 = load ptr, ptr %5, align 8
  %587 = load ptr, ptr %6, align 8
  %588 = load ptr, ptr %7, align 8
  %589 = load i8, ptr %588, align 1
  call void @put_char(ptr noundef %586, ptr noundef %587, i8 noundef signext %589)
  br label %590

590:                                              ; preds = %583, %575, %552, %529, %430, %336, %242, %153, %134
  %591 = load i32, ptr %11, align 4
  br label %592

592:                                              ; preds = %590, %25
  br label %593

593:                                              ; preds = %592
  %594 = load ptr, ptr %7, align 8
  %595 = getelementptr inbounds i8, ptr %594, i32 1
  store ptr %595, ptr %7, align 8
  br label %15, !llvm.loop !9

596:                                              ; preds = %15
  ret i32 0
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @sout(ptr noundef %0, i8 noundef signext %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  store ptr %0, ptr %3, align 8
  store i8 %1, ptr %4, align 1
  %5 = call i64 @write(i32 noundef 1, ptr noundef %4, i64 noundef 1)
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  %6 = call i32 (ptr, ...) @printf(ptr noundef @.str, ptr noundef @.str.1)
  ret i32 0
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @put_char(ptr noundef %0, ptr noundef %1, i8 noundef signext %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store i8 %2, ptr %6, align 1
  %7 = load ptr, ptr %4, align 8
  %8 = load ptr, ptr %5, align 8
  %9 = load i8, ptr %6, align 1
  call void %7(ptr noundef %8, i8 noundef signext %9)
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_integer(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i64 noundef %3, i64 noundef %4, i32 noundef %5, i64 noundef %6, i32 noundef %7, i32 noundef %8) #0 {
  %10 = alloca ptr, align 8
  %11 = alloca ptr, align 8
  %12 = alloca i8, align 1
  %13 = alloca i64, align 8
  %14 = alloca i64, align 8
  %15 = alloca i32, align 4
  %16 = alloca i64, align 8
  %17 = alloca i32, align 4
  %18 = alloca i32, align 4
  %19 = alloca i8, align 1
  %20 = alloca [65 x i8], align 16
  %21 = alloca i64, align 8
  store ptr %0, ptr %10, align 8
  store ptr %1, ptr %11, align 8
  store i8 %2, ptr %12, align 1
  store i64 %3, ptr %13, align 8
  store i64 %4, ptr %14, align 8
  store i32 %5, ptr %15, align 4
  store i64 %6, ptr %16, align 8
  store i32 %7, ptr %17, align 4
  store i32 %8, ptr %18, align 4
  %22 = load i64, ptr %13, align 8
  %23 = load i32, ptr %15, align 4
  %24 = icmp ne i32 %23, 0
  br i1 %24, label %25, label %63

25:                                               ; preds = %9
  %26 = load i64, ptr %16, align 8
  %27 = icmp slt i64 %26, 0
  br i1 %27, label %28, label %37

28:                                               ; preds = %25
  store i8 45, ptr %19, align 1
  %29 = load i64, ptr %16, align 8
  %30 = sub nsw i64 0, %29
  store i64 %30, ptr %16, align 8
  %31 = load i64, ptr %13, align 8
  %32 = icmp ugt i64 %31, 0
  br i1 %32, label %33, label %36

33:                                               ; preds = %28
  %34 = load i64, ptr %13, align 8
  %35 = add i64 %34, -1
  store i64 %35, ptr %13, align 8
  br label %36

36:                                               ; preds = %33, %28
  br label %62

37:                                               ; preds = %25
  %38 = load i8, ptr %12, align 1
  %39 = sext i8 %38 to i32
  %40 = icmp eq i32 %39, 43
  br i1 %40, label %41, label %48

41:                                               ; preds = %37
  store i8 43, ptr %19, align 1
  %42 = load i64, ptr %13, align 8
  %43 = icmp ugt i64 %42, 0
  br i1 %43, label %44, label %47

44:                                               ; preds = %41
  %45 = load i64, ptr %13, align 8
  %46 = add i64 %45, -1
  store i64 %46, ptr %13, align 8
  br label %47

47:                                               ; preds = %44, %41
  br label %61

48:                                               ; preds = %37
  %49 = load i8, ptr %12, align 1
  %50 = sext i8 %49 to i32
  %51 = icmp eq i32 %50, 32
  br i1 %51, label %52, label %59

52:                                               ; preds = %48
  store i8 32, ptr %19, align 1
  %53 = load i64, ptr %13, align 8
  %54 = icmp ugt i64 %53, 0
  br i1 %54, label %55, label %58

55:                                               ; preds = %52
  %56 = load i64, ptr %13, align 8
  %57 = add i64 %56, -1
  store i64 %57, ptr %13, align 8
  br label %58

58:                                               ; preds = %55, %52
  br label %60

59:                                               ; preds = %48
  store i8 0, ptr %19, align 1
  br label %60

60:                                               ; preds = %59, %58
  br label %61

61:                                               ; preds = %60, %47
  br label %62

62:                                               ; preds = %61, %36
  br label %64

63:                                               ; preds = %9
  store i8 0, ptr %19, align 1
  br label %64

64:                                               ; preds = %63, %62
  %65 = load i64, ptr %16, align 8
  %66 = icmp eq i64 %65, 0
  br i1 %66, label %67, label %70

67:                                               ; preds = %64
  %68 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %69 = call ptr @strcpy(ptr noundef %68, ptr noundef @.str.2)
  br label %76

70:                                               ; preds = %64
  %71 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %72 = load i64, ptr %16, align 8
  %73 = load i32, ptr %17, align 4
  %74 = load i32, ptr %18, align 4
  %75 = call ptr @print_integer(ptr noundef %71, i64 noundef %72, i32 noundef %73, i32 noundef %74)
  br label %76

76:                                               ; preds = %70, %67
  %77 = load i64, ptr %14, align 8
  %78 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %79 = call i64 @strlen(ptr noundef %78)
  %80 = icmp ult i64 %77, %79
  br i1 %80, label %81, label %84

81:                                               ; preds = %76
  %82 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %83 = call i64 @strlen(ptr noundef %82)
  store i64 %83, ptr %14, align 8
  br label %84

84:                                               ; preds = %81, %76
  %85 = load i64, ptr %13, align 8
  %86 = load i64, ptr %14, align 8
  %87 = icmp ult i64 %85, %86
  br i1 %87, label %88, label %90

88:                                               ; preds = %84
  %89 = load i64, ptr %14, align 8
  store i64 %89, ptr %13, align 8
  br label %90

90:                                               ; preds = %88, %84
  %91 = load i8, ptr %12, align 1
  %92 = sext i8 %91 to i32
  %93 = icmp ne i32 %92, 45
  br i1 %93, label %94, label %141

94:                                               ; preds = %90
  %95 = load i8, ptr %12, align 1
  %96 = sext i8 %95 to i32
  %97 = icmp eq i32 %96, 48
  br i1 %97, label %98, label %119

98:                                               ; preds = %94
  store i64 0, ptr %21, align 8
  br label %99

99:                                               ; preds = %108, %98
  %100 = load i64, ptr %21, align 8
  %101 = load i64, ptr %13, align 8
  %102 = load i64, ptr %14, align 8
  %103 = sub i64 %101, %102
  %104 = icmp ult i64 %100, %103
  br i1 %104, label %105, label %111

105:                                              ; preds = %99
  %106 = load ptr, ptr %10, align 8
  %107 = load ptr, ptr %11, align 8
  call void @put_char(ptr noundef %106, ptr noundef %107, i8 noundef signext 48)
  br label %108

108:                                              ; preds = %105
  %109 = load i64, ptr %21, align 8
  %110 = add i64 %109, 1
  store i64 %110, ptr %21, align 8
  br label %99, !llvm.loop !10

111:                                              ; preds = %99
  %112 = load i8, ptr %19, align 1
  %113 = icmp ne i8 %112, 0
  br i1 %113, label %114, label %118

114:                                              ; preds = %111
  %115 = load ptr, ptr %10, align 8
  %116 = load ptr, ptr %11, align 8
  %117 = load i8, ptr %19, align 1
  call void @put_char(ptr noundef %115, ptr noundef %116, i8 noundef signext %117)
  br label %118

118:                                              ; preds = %114, %111
  br label %140

119:                                              ; preds = %94
  %120 = load i8, ptr %19, align 1
  %121 = icmp ne i8 %120, 0
  br i1 %121, label %122, label %126

122:                                              ; preds = %119
  %123 = load ptr, ptr %10, align 8
  %124 = load ptr, ptr %11, align 8
  %125 = load i8, ptr %19, align 1
  call void @put_char(ptr noundef %123, ptr noundef %124, i8 noundef signext %125)
  br label %126

126:                                              ; preds = %122, %119
  store i64 0, ptr %21, align 8
  br label %127

127:                                              ; preds = %136, %126
  %128 = load i64, ptr %21, align 8
  %129 = load i64, ptr %13, align 8
  %130 = load i64, ptr %14, align 8
  %131 = sub i64 %129, %130
  %132 = icmp ult i64 %128, %131
  br i1 %132, label %133, label %139

133:                                              ; preds = %127
  %134 = load ptr, ptr %10, align 8
  %135 = load ptr, ptr %11, align 8
  call void @put_char(ptr noundef %134, ptr noundef %135, i8 noundef signext 32)
  br label %136

136:                                              ; preds = %133
  %137 = load i64, ptr %21, align 8
  %138 = add i64 %137, 1
  store i64 %138, ptr %21, align 8
  br label %127, !llvm.loop !11

139:                                              ; preds = %127
  br label %140

140:                                              ; preds = %139, %118
  br label %141

141:                                              ; preds = %140, %90
  store i64 0, ptr %21, align 8
  br label %142

142:                                              ; preds = %160, %141
  %143 = load i64, ptr %21, align 8
  %144 = load i64, ptr %14, align 8
  %145 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %146 = call i64 @strlen(ptr noundef %145)
  %147 = sub i64 %144, %146
  %148 = icmp ult i64 %143, %147
  br i1 %148, label %149, label %163

149:                                              ; preds = %142
  %150 = load i8, ptr %12, align 1
  %151 = sext i8 %150 to i32
  %152 = icmp eq i32 %151, 48
  br i1 %152, label %153, label %156

153:                                              ; preds = %149
  %154 = load ptr, ptr %10, align 8
  %155 = load ptr, ptr %11, align 8
  call void @put_char(ptr noundef %154, ptr noundef %155, i8 noundef signext 48)
  br label %159

156:                                              ; preds = %149
  %157 = load ptr, ptr %10, align 8
  %158 = load ptr, ptr %11, align 8
  call void @put_char(ptr noundef %157, ptr noundef %158, i8 noundef signext 32)
  br label %159

159:                                              ; preds = %156, %153
  br label %160

160:                                              ; preds = %159
  %161 = load i64, ptr %21, align 8
  %162 = add i64 %161, 1
  store i64 %162, ptr %21, align 8
  br label %142, !llvm.loop !12

163:                                              ; preds = %142
  store i64 0, ptr %21, align 8
  br label %164

164:                                              ; preds = %175, %163
  %165 = load i64, ptr %21, align 8
  %166 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %167 = call i64 @strlen(ptr noundef %166)
  %168 = icmp ult i64 %165, %167
  br i1 %168, label %169, label %178

169:                                              ; preds = %164
  %170 = load ptr, ptr %10, align 8
  %171 = load ptr, ptr %11, align 8
  %172 = load i64, ptr %21, align 8
  %173 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 %172
  %174 = load i8, ptr %173, align 1
  call void @put_char(ptr noundef %170, ptr noundef %171, i8 noundef signext %174)
  br label %175

175:                                              ; preds = %169
  %176 = load i64, ptr %21, align 8
  %177 = add i64 %176, 1
  store i64 %177, ptr %21, align 8
  br label %164, !llvm.loop !13

178:                                              ; preds = %164
  %179 = load i8, ptr %12, align 1
  %180 = sext i8 %179 to i32
  %181 = icmp eq i32 %180, 45
  br i1 %181, label %182, label %197

182:                                              ; preds = %178
  store i64 0, ptr %21, align 8
  br label %183

183:                                              ; preds = %193, %182
  %184 = load i64, ptr %21, align 8
  %185 = load i64, ptr %13, align 8
  %186 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0
  %187 = call i64 @strlen(ptr noundef %186)
  %188 = sub i64 %185, %187
  %189 = icmp ult i64 %184, %188
  br i1 %189, label %190, label %196

190:                                              ; preds = %183
  %191 = load ptr, ptr %10, align 8
  %192 = load ptr, ptr %11, align 8
  call void @put_char(ptr noundef %191, ptr noundef %192, i8 noundef signext 32)
  br label %193

193:                                              ; preds = %190
  %194 = load i64, ptr %21, align 8
  %195 = add i64 %194, 1
  store i64 %195, ptr %21, align 8
  br label %183, !llvm.loop !14

196:                                              ; preds = %183
  br label %197

197:                                              ; preds = %196, %178
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_string(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i32 noundef %3, ptr noundef %4) #0 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  store ptr %1, ptr %7, align 8
  store i8 %2, ptr %8, align 1
  store i32 %3, ptr %9, align 4
  store ptr %4, ptr %10, align 8
  %14 = load i32, ptr %9, align 4
  %15 = sext i32 %14 to i64
  %16 = load ptr, ptr %10, align 8
  %17 = call i64 @strlen(ptr noundef %16)
  %18 = sub i64 %15, %17
  %19 = trunc i64 %18 to i32
  store i32 %19, ptr %11, align 4
  %20 = load i32, ptr %11, align 4
  %21 = icmp slt i32 %20, 0
  br i1 %21, label %22, label %23

22:                                               ; preds = %5
  store i32 0, ptr %11, align 4
  br label %23

23:                                               ; preds = %22, %5
  %24 = load i8, ptr %8, align 1
  %25 = sext i8 %24 to i32
  %26 = icmp eq i32 %25, 43
  br i1 %26, label %31, label %27

27:                                               ; preds = %23
  %28 = load i8, ptr %8, align 1
  %29 = sext i8 %28 to i32
  %30 = icmp eq i32 %29, 0
  br i1 %30, label %31, label %43

31:                                               ; preds = %27, %23
  store i32 0, ptr %12, align 4
  br label %32

32:                                               ; preds = %39, %31
  %33 = load i32, ptr %12, align 4
  %34 = load i32, ptr %11, align 4
  %35 = icmp slt i32 %33, %34
  br i1 %35, label %36, label %42

36:                                               ; preds = %32
  %37 = load ptr, ptr %6, align 8
  %38 = load ptr, ptr %7, align 8
  call void @put_char(ptr noundef %37, ptr noundef %38, i8 noundef signext 32)
  br label %39

39:                                               ; preds = %36
  %40 = load i32, ptr %12, align 4
  %41 = add nsw i32 %40, 1
  store i32 %41, ptr %12, align 4
  br label %32, !llvm.loop !15

42:                                               ; preds = %32
  br label %43

43:                                               ; preds = %42, %27
  br label %44

44:                                               ; preds = %54, %43
  %45 = load ptr, ptr %10, align 8
  %46 = load i8, ptr %45, align 1
  %47 = sext i8 %46 to i32
  %48 = icmp ne i32 %47, 0
  br i1 %48, label %49, label %57

49:                                               ; preds = %44
  %50 = load ptr, ptr %6, align 8
  %51 = load ptr, ptr %7, align 8
  %52 = load ptr, ptr %10, align 8
  %53 = load i8, ptr %52, align 1
  call void @put_char(ptr noundef %50, ptr noundef %51, i8 noundef signext %53)
  br label %54

54:                                               ; preds = %49
  %55 = load ptr, ptr %10, align 8
  %56 = getelementptr inbounds i8, ptr %55, i32 1
  store ptr %56, ptr %10, align 8
  br label %44, !llvm.loop !16

57:                                               ; preds = %44
  %58 = load i8, ptr %8, align 1
  %59 = sext i8 %58 to i32
  %60 = icmp eq i32 %59, 45
  br i1 %60, label %61, label %73

61:                                               ; preds = %57
  store i32 0, ptr %13, align 4
  br label %62

62:                                               ; preds = %69, %61
  %63 = load i32, ptr %13, align 4
  %64 = load i32, ptr %11, align 4
  %65 = icmp slt i32 %63, %64
  br i1 %65, label %66, label %72

66:                                               ; preds = %62
  %67 = load ptr, ptr %6, align 8
  %68 = load ptr, ptr %7, align 8
  call void @put_char(ptr noundef %67, ptr noundef %68, i8 noundef signext 32)
  br label %69

69:                                               ; preds = %66
  %70 = load i32, ptr %13, align 4
  %71 = add nsw i32 %70, 1
  store i32 %71, ptr %13, align 4
  br label %62, !llvm.loop !17

72:                                               ; preds = %62
  br label %73

73:                                               ; preds = %72, %57
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @strcpy(ptr noalias noundef %0, ptr noalias noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  %6 = load ptr, ptr %3, align 8
  store ptr %6, ptr %5, align 8
  br label %7

7:                                                ; preds = %15, %2
  %8 = load ptr, ptr %4, align 8
  %9 = load i8, ptr %8, align 1
  %10 = load ptr, ptr %3, align 8
  store i8 %9, ptr %10, align 1
  %11 = load ptr, ptr %3, align 8
  %12 = getelementptr inbounds i8, ptr %11, i32 1
  store ptr %12, ptr %3, align 8
  %13 = load ptr, ptr %4, align 8
  %14 = getelementptr inbounds i8, ptr %13, i32 1
  store ptr %14, ptr %4, align 8
  br label %15

15:                                               ; preds = %7
  %16 = load ptr, ptr %4, align 8
  %17 = load i8, ptr %16, align 1
  %18 = sext i8 %17 to i32
  %19 = icmp ne i32 %18, 0
  br i1 %19, label %7, label %20, !llvm.loop !18

20:                                               ; preds = %15
  %21 = load ptr, ptr %5, align 8
  ret ptr %21
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @print_integer(ptr noundef %0, i64 noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  store i64 %1, ptr %6, align 8
  store i32 %2, ptr %7, align 4
  store i32 %3, ptr %8, align 4
  %9 = load i64, ptr %6, align 8
  %10 = icmp ne i64 %9, 0
  br i1 %10, label %11, label %41

11:                                               ; preds = %4
  %12 = load ptr, ptr %5, align 8
  %13 = load i64, ptr %6, align 8
  %14 = load i32, ptr %7, align 4
  %15 = zext i32 %14 to i64
  %16 = udiv i64 %13, %15
  %17 = load i32, ptr %7, align 4
  %18 = load i32, ptr %8, align 4
  %19 = call ptr @print_integer(ptr noundef %12, i64 noundef %16, i32 noundef %17, i32 noundef %18)
  store ptr %19, ptr %5, align 8
  %20 = load i32, ptr %8, align 4
  %21 = icmp ne i32 %20, 0
  br i1 %21, label %22, label %31

22:                                               ; preds = %11
  %23 = load i64, ptr %6, align 8
  %24 = load i32, ptr %7, align 4
  %25 = zext i32 %24 to i64
  %26 = urem i64 %23, %25
  %27 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT_UPPER, i64 0, i64 %26
  %28 = load i8, ptr %27, align 1
  %29 = load ptr, ptr %5, align 8
  %30 = getelementptr inbounds i8, ptr %29, i32 1
  store ptr %30, ptr %5, align 8
  store i8 %28, ptr %29, align 1
  br label %40

31:                                               ; preds = %11
  %32 = load i64, ptr %6, align 8
  %33 = load i32, ptr %7, align 4
  %34 = zext i32 %33 to i64
  %35 = urem i64 %32, %34
  %36 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT, i64 0, i64 %35
  %37 = load i8, ptr %36, align 1
  %38 = load ptr, ptr %5, align 8
  %39 = getelementptr inbounds i8, ptr %38, i32 1
  store ptr %39, ptr %5, align 8
  store i8 %37, ptr %38, align 1
  br label %40

40:                                               ; preds = %31, %22
  br label %41

41:                                               ; preds = %40, %4
  %42 = load ptr, ptr %5, align 8
  store i8 0, ptr %42, align 1
  %43 = load ptr, ptr %5, align 8
  ret ptr %43
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i64 @strlen(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  store i64 0, ptr %3, align 8
  br label %4

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8
  %6 = load i8, ptr %5, align 1
  %7 = sext i8 %6 to i32
  %8 = icmp ne i32 %7, 0
  br i1 %8, label %9, label %14

9:                                                ; preds = %4
  %10 = load ptr, ptr %2, align 8
  %11 = getelementptr inbounds i8, ptr %10, i32 1
  store ptr %11, ptr %2, align 8
  %12 = load i64, ptr %3, align 8
  %13 = add i64 %12, 1
  store i64 %13, ptr %3, align 8
  br label %4, !llvm.loop !19

14:                                               ; preds = %4
  %15 = load i64, ptr %3, align 8
  ret i64 %15
}

declare i64 @write(i32 noundef, ptr noundef, i64 noundef) #2

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind willreturn }
attributes #2 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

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
