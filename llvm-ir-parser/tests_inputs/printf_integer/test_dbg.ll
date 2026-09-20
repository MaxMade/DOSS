; ModuleID = 'printf_integer/test.c'
source_filename = "printf_integer/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

@.str = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [2 x i8] c"0\00", align 1, !dbg !7
@print_integer.DIGIT = internal constant [17 x i8] c"0123456789abcdef\00", align 16, !dbg !12
@print_integer.DIGIT_UPPER = internal constant [17 x i8] c"0123456789ABCDEF\00", align 16, !dbg !28

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @printf(ptr noundef %0, ...) #0 !dbg !43 {
  %2 = alloca ptr, align 8
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !47, metadata !DIExpression()), !dbg !48
  call void @llvm.dbg.declare(metadata ptr %3, metadata !49, metadata !DIExpression()), !dbg !62
  %4 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !63
  call void @llvm.va_start(ptr %4), !dbg !63
  %5 = load ptr, ptr %2, align 8, !dbg !64
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !65
  %7 = call i32 @do_vprintf(ptr noundef @sout, ptr noundef null, ptr noundef %5, ptr noundef %6), !dbg !66
  %8 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !67
  call void @llvm.va_end(ptr %8), !dbg !67
  ret i32 1, !dbg !68
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @do_vprintf(ptr noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 !dbg !69 {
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
  call void @llvm.dbg.declare(metadata ptr %5, metadata !76, metadata !DIExpression()), !dbg !77
  store ptr %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !78, metadata !DIExpression()), !dbg !79
  store ptr %2, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !80, metadata !DIExpression()), !dbg !81
  store ptr %3, ptr %8, align 8
  call void @llvm.dbg.declare(metadata ptr %8, metadata !82, metadata !DIExpression()), !dbg !83
  call void @llvm.dbg.declare(metadata ptr %9, metadata !84, metadata !DIExpression()), !dbg !85
  call void @llvm.dbg.declare(metadata ptr %10, metadata !86, metadata !DIExpression()), !dbg !87
  call void @llvm.dbg.declare(metadata ptr %11, metadata !88, metadata !DIExpression()), !dbg !89
  call void @llvm.dbg.declare(metadata ptr %12, metadata !90, metadata !DIExpression()), !dbg !91
  call void @llvm.dbg.declare(metadata ptr %13, metadata !92, metadata !DIExpression()), !dbg !94
  call void @llvm.dbg.declare(metadata ptr %14, metadata !95, metadata !DIExpression()), !dbg !96
  br label %15, !dbg !97

15:                                               ; preds = %593, %4
  %16 = load ptr, ptr %7, align 8, !dbg !98
  %17 = load i8, ptr %16, align 1, !dbg !101
  %18 = sext i8 %17 to i32, !dbg !101
  %19 = icmp ne i32 %18, 0, !dbg !102
  br i1 %19, label %20, label %596, !dbg !103

20:                                               ; preds = %15
  %21 = load ptr, ptr %7, align 8, !dbg !104
  %22 = load i8, ptr %21, align 1, !dbg !107
  %23 = sext i8 %22 to i32, !dbg !107
  %24 = icmp ne i32 %23, 37, !dbg !108
  br i1 %24, label %25, label %30, !dbg !109

25:                                               ; preds = %20
  %26 = load ptr, ptr %5, align 8, !dbg !110
  %27 = load ptr, ptr %6, align 8, !dbg !112
  %28 = load ptr, ptr %7, align 8, !dbg !113
  %29 = load i8, ptr %28, align 1, !dbg !114
  call void @put_char(ptr noundef %26, ptr noundef %27, i8 noundef signext %29), !dbg !115
  br label %592, !dbg !116

30:                                               ; preds = %20
  %31 = load ptr, ptr %7, align 8, !dbg !117
  %32 = getelementptr inbounds i8, ptr %31, i32 1, !dbg !117
  store ptr %32, ptr %7, align 8, !dbg !117
  %33 = load ptr, ptr %7, align 8, !dbg !119
  %34 = load i8, ptr %33, align 1, !dbg !120
  %35 = sext i8 %34 to i32, !dbg !120
  switch i32 %35, label %41 [
    i32 45, label %36
    i32 43, label %36
    i32 32, label %36
    i32 48, label %36
  ], !dbg !121

36:                                               ; preds = %30, %30, %30, %30
  %37 = load ptr, ptr %7, align 8, !dbg !122
  %38 = load i8, ptr %37, align 1, !dbg !124
  store i8 %38, ptr %9, align 1, !dbg !125
  %39 = load ptr, ptr %7, align 8, !dbg !126
  %40 = getelementptr inbounds i8, ptr %39, i32 1, !dbg !126
  store ptr %40, ptr %7, align 8, !dbg !126
  br label %42, !dbg !127

41:                                               ; preds = %30
  store i8 0, ptr %9, align 1, !dbg !128
  br label %42, !dbg !129

42:                                               ; preds = %41, %36
  %43 = load ptr, ptr %7, align 8, !dbg !130
  %44 = load i8, ptr %43, align 1, !dbg !132
  %45 = sext i8 %44 to i32, !dbg !132
  %46 = icmp sle i32 48, %45, !dbg !133
  br i1 %46, label %47, label %77, !dbg !134

47:                                               ; preds = %42
  %48 = load ptr, ptr %7, align 8, !dbg !135
  %49 = load i8, ptr %48, align 1, !dbg !136
  %50 = sext i8 %49 to i32, !dbg !136
  %51 = icmp sle i32 %50, 57, !dbg !137
  br i1 %51, label %52, label %77, !dbg !138

52:                                               ; preds = %47
  store i32 0, ptr %10, align 4, !dbg !139
  br label %53, !dbg !141

53:                                               ; preds = %65, %52
  %54 = load ptr, ptr %7, align 8, !dbg !142
  %55 = load i8, ptr %54, align 1, !dbg !143
  %56 = sext i8 %55 to i32, !dbg !143
  %57 = icmp sle i32 48, %56, !dbg !144
  br i1 %57, label %58, label %63, !dbg !145

58:                                               ; preds = %53
  %59 = load ptr, ptr %7, align 8, !dbg !146
  %60 = load i8, ptr %59, align 1, !dbg !147
  %61 = sext i8 %60 to i32, !dbg !147
  %62 = icmp sle i32 %61, 57, !dbg !148
  br label %63

63:                                               ; preds = %58, %53
  %64 = phi i1 [ false, %53 ], [ %62, %58 ], !dbg !149
  br i1 %64, label %65, label %76, !dbg !141

65:                                               ; preds = %63
  %66 = load i32, ptr %10, align 4, !dbg !150
  %67 = mul nsw i32 %66, 10, !dbg !150
  store i32 %67, ptr %10, align 4, !dbg !150
  %68 = load ptr, ptr %7, align 8, !dbg !152
  %69 = load i8, ptr %68, align 1, !dbg !153
  %70 = sext i8 %69 to i32, !dbg !153
  %71 = sub nsw i32 %70, 48, !dbg !154
  %72 = load i32, ptr %10, align 4, !dbg !155
  %73 = add nsw i32 %72, %71, !dbg !155
  store i32 %73, ptr %10, align 4, !dbg !155
  %74 = load ptr, ptr %7, align 8, !dbg !156
  %75 = getelementptr inbounds i8, ptr %74, i32 1, !dbg !156
  store ptr %75, ptr %7, align 8, !dbg !156
  br label %53, !dbg !141, !llvm.loop !157

76:                                               ; preds = %63
  br label %78, !dbg !160

77:                                               ; preds = %47, %42
  store i32 0, ptr %10, align 4, !dbg !161
  br label %78

78:                                               ; preds = %77, %76
  %79 = load ptr, ptr %7, align 8, !dbg !163
  %80 = load i8, ptr %79, align 1, !dbg !165
  %81 = sext i8 %80 to i32, !dbg !165
  %82 = icmp eq i32 %81, 46, !dbg !166
  br i1 %82, label %83, label %110, !dbg !167

83:                                               ; preds = %78
  %84 = load ptr, ptr %7, align 8, !dbg !168
  %85 = getelementptr inbounds i8, ptr %84, i32 1, !dbg !168
  store ptr %85, ptr %7, align 8, !dbg !168
  store i32 0, ptr %11, align 4, !dbg !170
  br label %86, !dbg !171

86:                                               ; preds = %98, %83
  %87 = load ptr, ptr %7, align 8, !dbg !172
  %88 = load i8, ptr %87, align 1, !dbg !173
  %89 = sext i8 %88 to i32, !dbg !173
  %90 = icmp sle i32 48, %89, !dbg !174
  br i1 %90, label %91, label %96, !dbg !175

91:                                               ; preds = %86
  %92 = load ptr, ptr %7, align 8, !dbg !176
  %93 = load i8, ptr %92, align 1, !dbg !177
  %94 = sext i8 %93 to i32, !dbg !177
  %95 = icmp sle i32 %94, 57, !dbg !178
  br label %96

96:                                               ; preds = %91, %86
  %97 = phi i1 [ false, %86 ], [ %95, %91 ], !dbg !179
  br i1 %97, label %98, label %109, !dbg !171

98:                                               ; preds = %96
  %99 = load i32, ptr %11, align 4, !dbg !180
  %100 = mul nsw i32 %99, 10, !dbg !180
  store i32 %100, ptr %11, align 4, !dbg !180
  %101 = load ptr, ptr %7, align 8, !dbg !182
  %102 = load i8, ptr %101, align 1, !dbg !183
  %103 = sext i8 %102 to i32, !dbg !183
  %104 = sub nsw i32 %103, 48, !dbg !184
  %105 = load i32, ptr %11, align 4, !dbg !185
  %106 = add nsw i32 %105, %104, !dbg !185
  store i32 %106, ptr %11, align 4, !dbg !185
  %107 = load ptr, ptr %7, align 8, !dbg !186
  %108 = getelementptr inbounds i8, ptr %107, i32 1, !dbg !186
  store ptr %108, ptr %7, align 8, !dbg !186
  br label %86, !dbg !171, !llvm.loop !187

109:                                              ; preds = %96
  br label %111, !dbg !189

110:                                              ; preds = %78
  store i32 1, ptr %11, align 4, !dbg !190
  br label %111

111:                                              ; preds = %110, %109
  %112 = load ptr, ptr %7, align 8, !dbg !192
  %113 = load i8, ptr %112, align 1, !dbg !193
  %114 = sext i8 %113 to i32, !dbg !193
  switch i32 %114, label %129 [
    i32 104, label %115
    i32 108, label %118
    i32 122, label %118
  ], !dbg !194

115:                                              ; preds = %111
  store i8 104, ptr %12, align 1, !dbg !195
  %116 = load ptr, ptr %7, align 8, !dbg !197
  %117 = getelementptr inbounds i8, ptr %116, i32 1, !dbg !197
  store ptr %117, ptr %7, align 8, !dbg !197
  br label %130, !dbg !198

118:                                              ; preds = %111, %111
  store i8 108, ptr %12, align 1, !dbg !199
  %119 = load ptr, ptr %7, align 8, !dbg !200
  %120 = getelementptr inbounds i8, ptr %119, i32 1, !dbg !200
  store ptr %120, ptr %7, align 8, !dbg !200
  %121 = load ptr, ptr %7, align 8, !dbg !201
  %122 = load i8, ptr %121, align 1, !dbg !203
  %123 = sext i8 %122 to i32, !dbg !203
  %124 = icmp eq i32 %123, 108, !dbg !204
  br i1 %124, label %125, label %128, !dbg !205

125:                                              ; preds = %118
  store i8 76, ptr %12, align 1, !dbg !206
  %126 = load ptr, ptr %7, align 8, !dbg !208
  %127 = getelementptr inbounds i8, ptr %126, i32 1, !dbg !208
  store ptr %127, ptr %7, align 8, !dbg !208
  br label %128, !dbg !209

128:                                              ; preds = %125, %118
  br label %130, !dbg !210

129:                                              ; preds = %111
  store i8 0, ptr %12, align 1, !dbg !211
  br label %130, !dbg !212

130:                                              ; preds = %129, %128, %115
  %131 = load ptr, ptr %7, align 8, !dbg !213
  %132 = load i8, ptr %131, align 1, !dbg !214
  %133 = sext i8 %132 to i32, !dbg !214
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
  ], !dbg !215

134:                                              ; preds = %130
  %135 = load ptr, ptr %5, align 8, !dbg !216
  %136 = load ptr, ptr %6, align 8, !dbg !218
  call void @put_char(ptr noundef %135, ptr noundef %136, i8 noundef signext 37), !dbg !219
  br label %590, !dbg !220

137:                                              ; preds = %130
  %138 = load ptr, ptr %5, align 8, !dbg !221
  %139 = load ptr, ptr %6, align 8, !dbg !222
  %140 = load ptr, ptr %8, align 8, !dbg !223
  %141 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 0, !dbg !223
  %142 = load i32, ptr %141, align 8, !dbg !223
  %143 = icmp ule i32 %142, 40, !dbg !223
  br i1 %143, label %144, label %149, !dbg !223

144:                                              ; preds = %137
  %145 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 3, !dbg !223
  %146 = load ptr, ptr %145, align 8, !dbg !223
  %147 = getelementptr i8, ptr %146, i32 %142, !dbg !223
  %148 = add i32 %142, 8, !dbg !223
  store i32 %148, ptr %141, align 8, !dbg !223
  br label %153, !dbg !223

149:                                              ; preds = %137
  %150 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 2, !dbg !223
  %151 = load ptr, ptr %150, align 8, !dbg !223
  %152 = getelementptr i8, ptr %151, i32 8, !dbg !223
  store ptr %152, ptr %150, align 8, !dbg !223
  br label %153, !dbg !223

153:                                              ; preds = %149, %144
  %154 = phi ptr [ %147, %144 ], [ %151, %149 ], !dbg !223
  %155 = load i32, ptr %154, align 4, !dbg !223
  %156 = trunc i32 %155 to i8, !dbg !224
  call void @put_char(ptr noundef %138, ptr noundef %139, i8 noundef signext %156), !dbg !225
  br label %590, !dbg !226

157:                                              ; preds = %130
  %158 = load i8, ptr %12, align 1, !dbg !227
  %159 = sext i8 %158 to i32, !dbg !227
  %160 = icmp eq i32 %159, 76, !dbg !229
  br i1 %160, label %161, label %178, !dbg !230

161:                                              ; preds = %157
  %162 = load ptr, ptr %8, align 8, !dbg !231
  %163 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 0, !dbg !231
  %164 = load i32, ptr %163, align 8, !dbg !231
  %165 = icmp ule i32 %164, 40, !dbg !231
  br i1 %165, label %166, label %171, !dbg !231

166:                                              ; preds = %161
  %167 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 3, !dbg !231
  %168 = load ptr, ptr %167, align 8, !dbg !231
  %169 = getelementptr i8, ptr %168, i32 %164, !dbg !231
  %170 = add i32 %164, 8, !dbg !231
  store i32 %170, ptr %163, align 8, !dbg !231
  br label %175, !dbg !231

171:                                              ; preds = %161
  %172 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 2, !dbg !231
  %173 = load ptr, ptr %172, align 8, !dbg !231
  %174 = getelementptr i8, ptr %173, i32 8, !dbg !231
  store ptr %174, ptr %172, align 8, !dbg !231
  br label %175, !dbg !231

175:                                              ; preds = %171, %166
  %176 = phi ptr [ %169, %166 ], [ %173, %171 ], !dbg !231
  %177 = load i64, ptr %176, align 8, !dbg !231
  store i64 %177, ptr %13, align 8, !dbg !233
  br label %242, !dbg !234

178:                                              ; preds = %157
  %179 = load i8, ptr %12, align 1, !dbg !235
  %180 = sext i8 %179 to i32, !dbg !235
  %181 = icmp eq i32 %180, 108, !dbg !237
  br i1 %181, label %182, label %199, !dbg !238

182:                                              ; preds = %178
  %183 = load ptr, ptr %8, align 8, !dbg !239
  %184 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 0, !dbg !239
  %185 = load i32, ptr %184, align 8, !dbg !239
  %186 = icmp ule i32 %185, 40, !dbg !239
  br i1 %186, label %187, label %192, !dbg !239

187:                                              ; preds = %182
  %188 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 3, !dbg !239
  %189 = load ptr, ptr %188, align 8, !dbg !239
  %190 = getelementptr i8, ptr %189, i32 %185, !dbg !239
  %191 = add i32 %185, 8, !dbg !239
  store i32 %191, ptr %184, align 8, !dbg !239
  br label %196, !dbg !239

192:                                              ; preds = %182
  %193 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 2, !dbg !239
  %194 = load ptr, ptr %193, align 8, !dbg !239
  %195 = getelementptr i8, ptr %194, i32 8, !dbg !239
  store ptr %195, ptr %193, align 8, !dbg !239
  br label %196, !dbg !239

196:                                              ; preds = %192, %187
  %197 = phi ptr [ %190, %187 ], [ %194, %192 ], !dbg !239
  %198 = load i64, ptr %197, align 8, !dbg !239
  store i64 %198, ptr %13, align 8, !dbg !241
  br label %241, !dbg !242

199:                                              ; preds = %178
  %200 = load i8, ptr %12, align 1, !dbg !243
  %201 = sext i8 %200 to i32, !dbg !243
  %202 = icmp eq i32 %201, 104, !dbg !245
  br i1 %202, label %203, label %222, !dbg !246

203:                                              ; preds = %199
  %204 = load ptr, ptr %8, align 8, !dbg !247
  %205 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 0, !dbg !247
  %206 = load i32, ptr %205, align 8, !dbg !247
  %207 = icmp ule i32 %206, 40, !dbg !247
  br i1 %207, label %208, label %213, !dbg !247

208:                                              ; preds = %203
  %209 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 3, !dbg !247
  %210 = load ptr, ptr %209, align 8, !dbg !247
  %211 = getelementptr i8, ptr %210, i32 %206, !dbg !247
  %212 = add i32 %206, 8, !dbg !247
  store i32 %212, ptr %205, align 8, !dbg !247
  br label %217, !dbg !247

213:                                              ; preds = %203
  %214 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 2, !dbg !247
  %215 = load ptr, ptr %214, align 8, !dbg !247
  %216 = getelementptr i8, ptr %215, i32 8, !dbg !247
  store ptr %216, ptr %214, align 8, !dbg !247
  br label %217, !dbg !247

217:                                              ; preds = %213, %208
  %218 = phi ptr [ %211, %208 ], [ %215, %213 ], !dbg !247
  %219 = load i32, ptr %218, align 4, !dbg !247
  %220 = trunc i32 %219 to i16, !dbg !249
  %221 = zext i16 %220 to i64, !dbg !249
  store i64 %221, ptr %13, align 8, !dbg !250
  br label %240, !dbg !251

222:                                              ; preds = %199
  %223 = load ptr, ptr %8, align 8, !dbg !252
  %224 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 0, !dbg !252
  %225 = load i32, ptr %224, align 8, !dbg !252
  %226 = icmp ule i32 %225, 40, !dbg !252
  br i1 %226, label %227, label %232, !dbg !252

227:                                              ; preds = %222
  %228 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 3, !dbg !252
  %229 = load ptr, ptr %228, align 8, !dbg !252
  %230 = getelementptr i8, ptr %229, i32 %225, !dbg !252
  %231 = add i32 %225, 8, !dbg !252
  store i32 %231, ptr %224, align 8, !dbg !252
  br label %236, !dbg !252

232:                                              ; preds = %222
  %233 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 2, !dbg !252
  %234 = load ptr, ptr %233, align 8, !dbg !252
  %235 = getelementptr i8, ptr %234, i32 8, !dbg !252
  store ptr %235, ptr %233, align 8, !dbg !252
  br label %236, !dbg !252

236:                                              ; preds = %232, %227
  %237 = phi ptr [ %230, %227 ], [ %234, %232 ], !dbg !252
  %238 = load i32, ptr %237, align 4, !dbg !252
  %239 = zext i32 %238 to i64, !dbg !252
  store i64 %239, ptr %13, align 8, !dbg !254
  br label %240

240:                                              ; preds = %236, %217
  br label %241

241:                                              ; preds = %240, %196
  br label %242

242:                                              ; preds = %241, %175
  %243 = load ptr, ptr %5, align 8, !dbg !255
  %244 = load ptr, ptr %6, align 8, !dbg !256
  %245 = load i8, ptr %9, align 1, !dbg !257
  %246 = load i32, ptr %10, align 4, !dbg !258
  %247 = sext i32 %246 to i64, !dbg !258
  %248 = load i32, ptr %11, align 4, !dbg !259
  %249 = sext i32 %248 to i64, !dbg !259
  %250 = load i64, ptr %13, align 8, !dbg !260
  call void @print_formated_integer(ptr noundef %243, ptr noundef %244, i8 noundef signext %245, i64 noundef %247, i64 noundef %249, i32 noundef 0, i64 noundef %250, i32 noundef 10, i32 noundef 0), !dbg !261
  br label %590, !dbg !262

251:                                              ; preds = %130
  %252 = load i8, ptr %12, align 1, !dbg !263
  %253 = sext i8 %252 to i32, !dbg !263
  %254 = icmp eq i32 %253, 76, !dbg !265
  br i1 %254, label %255, label %272, !dbg !266

255:                                              ; preds = %251
  %256 = load ptr, ptr %8, align 8, !dbg !267
  %257 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 0, !dbg !267
  %258 = load i32, ptr %257, align 8, !dbg !267
  %259 = icmp ule i32 %258, 40, !dbg !267
  br i1 %259, label %260, label %265, !dbg !267

260:                                              ; preds = %255
  %261 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 3, !dbg !267
  %262 = load ptr, ptr %261, align 8, !dbg !267
  %263 = getelementptr i8, ptr %262, i32 %258, !dbg !267
  %264 = add i32 %258, 8, !dbg !267
  store i32 %264, ptr %257, align 8, !dbg !267
  br label %269, !dbg !267

265:                                              ; preds = %255
  %266 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 2, !dbg !267
  %267 = load ptr, ptr %266, align 8, !dbg !267
  %268 = getelementptr i8, ptr %267, i32 8, !dbg !267
  store ptr %268, ptr %266, align 8, !dbg !267
  br label %269, !dbg !267

269:                                              ; preds = %265, %260
  %270 = phi ptr [ %263, %260 ], [ %267, %265 ], !dbg !267
  %271 = load i64, ptr %270, align 8, !dbg !267
  store i64 %271, ptr %13, align 8, !dbg !269
  br label %336, !dbg !270

272:                                              ; preds = %251
  %273 = load i8, ptr %12, align 1, !dbg !271
  %274 = sext i8 %273 to i32, !dbg !271
  %275 = icmp eq i32 %274, 108, !dbg !273
  br i1 %275, label %276, label %293, !dbg !274

276:                                              ; preds = %272
  %277 = load ptr, ptr %8, align 8, !dbg !275
  %278 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 0, !dbg !275
  %279 = load i32, ptr %278, align 8, !dbg !275
  %280 = icmp ule i32 %279, 40, !dbg !275
  br i1 %280, label %281, label %286, !dbg !275

281:                                              ; preds = %276
  %282 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 3, !dbg !275
  %283 = load ptr, ptr %282, align 8, !dbg !275
  %284 = getelementptr i8, ptr %283, i32 %279, !dbg !275
  %285 = add i32 %279, 8, !dbg !275
  store i32 %285, ptr %278, align 8, !dbg !275
  br label %290, !dbg !275

286:                                              ; preds = %276
  %287 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 2, !dbg !275
  %288 = load ptr, ptr %287, align 8, !dbg !275
  %289 = getelementptr i8, ptr %288, i32 8, !dbg !275
  store ptr %289, ptr %287, align 8, !dbg !275
  br label %290, !dbg !275

290:                                              ; preds = %286, %281
  %291 = phi ptr [ %284, %281 ], [ %288, %286 ], !dbg !275
  %292 = load i64, ptr %291, align 8, !dbg !275
  store i64 %292, ptr %13, align 8, !dbg !277
  br label %335, !dbg !278

293:                                              ; preds = %272
  %294 = load i8, ptr %12, align 1, !dbg !279
  %295 = sext i8 %294 to i32, !dbg !279
  %296 = icmp eq i32 %295, 104, !dbg !281
  br i1 %296, label %297, label %316, !dbg !282

297:                                              ; preds = %293
  %298 = load ptr, ptr %8, align 8, !dbg !283
  %299 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 0, !dbg !283
  %300 = load i32, ptr %299, align 8, !dbg !283
  %301 = icmp ule i32 %300, 40, !dbg !283
  br i1 %301, label %302, label %307, !dbg !283

302:                                              ; preds = %297
  %303 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 3, !dbg !283
  %304 = load ptr, ptr %303, align 8, !dbg !283
  %305 = getelementptr i8, ptr %304, i32 %300, !dbg !283
  %306 = add i32 %300, 8, !dbg !283
  store i32 %306, ptr %299, align 8, !dbg !283
  br label %311, !dbg !283

307:                                              ; preds = %297
  %308 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 2, !dbg !283
  %309 = load ptr, ptr %308, align 8, !dbg !283
  %310 = getelementptr i8, ptr %309, i32 8, !dbg !283
  store ptr %310, ptr %308, align 8, !dbg !283
  br label %311, !dbg !283

311:                                              ; preds = %307, %302
  %312 = phi ptr [ %305, %302 ], [ %309, %307 ], !dbg !283
  %313 = load i32, ptr %312, align 4, !dbg !283
  %314 = trunc i32 %313 to i16, !dbg !285
  %315 = zext i16 %314 to i64, !dbg !285
  store i64 %315, ptr %13, align 8, !dbg !286
  br label %334, !dbg !287

316:                                              ; preds = %293
  %317 = load ptr, ptr %8, align 8, !dbg !288
  %318 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 0, !dbg !288
  %319 = load i32, ptr %318, align 8, !dbg !288
  %320 = icmp ule i32 %319, 40, !dbg !288
  br i1 %320, label %321, label %326, !dbg !288

321:                                              ; preds = %316
  %322 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 3, !dbg !288
  %323 = load ptr, ptr %322, align 8, !dbg !288
  %324 = getelementptr i8, ptr %323, i32 %319, !dbg !288
  %325 = add i32 %319, 8, !dbg !288
  store i32 %325, ptr %318, align 8, !dbg !288
  br label %330, !dbg !288

326:                                              ; preds = %316
  %327 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 2, !dbg !288
  %328 = load ptr, ptr %327, align 8, !dbg !288
  %329 = getelementptr i8, ptr %328, i32 8, !dbg !288
  store ptr %329, ptr %327, align 8, !dbg !288
  br label %330, !dbg !288

330:                                              ; preds = %326, %321
  %331 = phi ptr [ %324, %321 ], [ %328, %326 ], !dbg !288
  %332 = load i32, ptr %331, align 4, !dbg !288
  %333 = zext i32 %332 to i64, !dbg !288
  store i64 %333, ptr %13, align 8, !dbg !290
  br label %334

334:                                              ; preds = %330, %311
  br label %335

335:                                              ; preds = %334, %290
  br label %336

336:                                              ; preds = %335, %269
  %337 = load ptr, ptr %5, align 8, !dbg !291
  %338 = load ptr, ptr %6, align 8, !dbg !292
  %339 = load i8, ptr %9, align 1, !dbg !293
  %340 = load i32, ptr %10, align 4, !dbg !294
  %341 = sext i32 %340 to i64, !dbg !294
  %342 = load i32, ptr %11, align 4, !dbg !295
  %343 = sext i32 %342 to i64, !dbg !295
  %344 = load i64, ptr %13, align 8, !dbg !296
  call void @print_formated_integer(ptr noundef %337, ptr noundef %338, i8 noundef signext %339, i64 noundef %341, i64 noundef %343, i32 noundef 0, i64 noundef %344, i32 noundef 8, i32 noundef 0), !dbg !297
  br label %590, !dbg !298

345:                                              ; preds = %130, %130
  %346 = load i8, ptr %12, align 1, !dbg !299
  %347 = sext i8 %346 to i32, !dbg !299
  %348 = icmp eq i32 %347, 76, !dbg !301
  br i1 %348, label %349, label %366, !dbg !302

349:                                              ; preds = %345
  %350 = load ptr, ptr %8, align 8, !dbg !303
  %351 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 0, !dbg !303
  %352 = load i32, ptr %351, align 8, !dbg !303
  %353 = icmp ule i32 %352, 40, !dbg !303
  br i1 %353, label %354, label %359, !dbg !303

354:                                              ; preds = %349
  %355 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 3, !dbg !303
  %356 = load ptr, ptr %355, align 8, !dbg !303
  %357 = getelementptr i8, ptr %356, i32 %352, !dbg !303
  %358 = add i32 %352, 8, !dbg !303
  store i32 %358, ptr %351, align 8, !dbg !303
  br label %363, !dbg !303

359:                                              ; preds = %349
  %360 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 2, !dbg !303
  %361 = load ptr, ptr %360, align 8, !dbg !303
  %362 = getelementptr i8, ptr %361, i32 8, !dbg !303
  store ptr %362, ptr %360, align 8, !dbg !303
  br label %363, !dbg !303

363:                                              ; preds = %359, %354
  %364 = phi ptr [ %357, %354 ], [ %361, %359 ], !dbg !303
  %365 = load i64, ptr %364, align 8, !dbg !303
  store i64 %365, ptr %13, align 8, !dbg !305
  br label %430, !dbg !306

366:                                              ; preds = %345
  %367 = load i8, ptr %12, align 1, !dbg !307
  %368 = sext i8 %367 to i32, !dbg !307
  %369 = icmp eq i32 %368, 108, !dbg !309
  br i1 %369, label %370, label %387, !dbg !310

370:                                              ; preds = %366
  %371 = load ptr, ptr %8, align 8, !dbg !311
  %372 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 0, !dbg !311
  %373 = load i32, ptr %372, align 8, !dbg !311
  %374 = icmp ule i32 %373, 40, !dbg !311
  br i1 %374, label %375, label %380, !dbg !311

375:                                              ; preds = %370
  %376 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 3, !dbg !311
  %377 = load ptr, ptr %376, align 8, !dbg !311
  %378 = getelementptr i8, ptr %377, i32 %373, !dbg !311
  %379 = add i32 %373, 8, !dbg !311
  store i32 %379, ptr %372, align 8, !dbg !311
  br label %384, !dbg !311

380:                                              ; preds = %370
  %381 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 2, !dbg !311
  %382 = load ptr, ptr %381, align 8, !dbg !311
  %383 = getelementptr i8, ptr %382, i32 8, !dbg !311
  store ptr %383, ptr %381, align 8, !dbg !311
  br label %384, !dbg !311

384:                                              ; preds = %380, %375
  %385 = phi ptr [ %378, %375 ], [ %382, %380 ], !dbg !311
  %386 = load i64, ptr %385, align 8, !dbg !311
  store i64 %386, ptr %13, align 8, !dbg !313
  br label %429, !dbg !314

387:                                              ; preds = %366
  %388 = load i8, ptr %12, align 1, !dbg !315
  %389 = sext i8 %388 to i32, !dbg !315
  %390 = icmp eq i32 %389, 104, !dbg !317
  br i1 %390, label %391, label %410, !dbg !318

391:                                              ; preds = %387
  %392 = load ptr, ptr %8, align 8, !dbg !319
  %393 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 0, !dbg !319
  %394 = load i32, ptr %393, align 8, !dbg !319
  %395 = icmp ule i32 %394, 40, !dbg !319
  br i1 %395, label %396, label %401, !dbg !319

396:                                              ; preds = %391
  %397 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 3, !dbg !319
  %398 = load ptr, ptr %397, align 8, !dbg !319
  %399 = getelementptr i8, ptr %398, i32 %394, !dbg !319
  %400 = add i32 %394, 8, !dbg !319
  store i32 %400, ptr %393, align 8, !dbg !319
  br label %405, !dbg !319

401:                                              ; preds = %391
  %402 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 2, !dbg !319
  %403 = load ptr, ptr %402, align 8, !dbg !319
  %404 = getelementptr i8, ptr %403, i32 8, !dbg !319
  store ptr %404, ptr %402, align 8, !dbg !319
  br label %405, !dbg !319

405:                                              ; preds = %401, %396
  %406 = phi ptr [ %399, %396 ], [ %403, %401 ], !dbg !319
  %407 = load i32, ptr %406, align 4, !dbg !319
  %408 = trunc i32 %407 to i16, !dbg !321
  %409 = zext i16 %408 to i64, !dbg !321
  store i64 %409, ptr %13, align 8, !dbg !322
  br label %428, !dbg !323

410:                                              ; preds = %387
  %411 = load ptr, ptr %8, align 8, !dbg !324
  %412 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 0, !dbg !324
  %413 = load i32, ptr %412, align 8, !dbg !324
  %414 = icmp ule i32 %413, 40, !dbg !324
  br i1 %414, label %415, label %420, !dbg !324

415:                                              ; preds = %410
  %416 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 3, !dbg !324
  %417 = load ptr, ptr %416, align 8, !dbg !324
  %418 = getelementptr i8, ptr %417, i32 %413, !dbg !324
  %419 = add i32 %413, 8, !dbg !324
  store i32 %419, ptr %412, align 8, !dbg !324
  br label %424, !dbg !324

420:                                              ; preds = %410
  %421 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 2, !dbg !324
  %422 = load ptr, ptr %421, align 8, !dbg !324
  %423 = getelementptr i8, ptr %422, i32 8, !dbg !324
  store ptr %423, ptr %421, align 8, !dbg !324
  br label %424, !dbg !324

424:                                              ; preds = %420, %415
  %425 = phi ptr [ %418, %415 ], [ %422, %420 ], !dbg !324
  %426 = load i32, ptr %425, align 4, !dbg !324
  %427 = zext i32 %426 to i64, !dbg !324
  store i64 %427, ptr %13, align 8, !dbg !326
  br label %428

428:                                              ; preds = %424, %405
  br label %429

429:                                              ; preds = %428, %384
  br label %430

430:                                              ; preds = %429, %363
  %431 = load ptr, ptr %5, align 8, !dbg !327
  %432 = load ptr, ptr %6, align 8, !dbg !328
  %433 = load i8, ptr %9, align 1, !dbg !329
  %434 = load i32, ptr %10, align 4, !dbg !330
  %435 = sext i32 %434 to i64, !dbg !330
  %436 = load i32, ptr %11, align 4, !dbg !331
  %437 = sext i32 %436 to i64, !dbg !331
  %438 = load i64, ptr %13, align 8, !dbg !332
  %439 = load ptr, ptr %7, align 8, !dbg !333
  %440 = load i8, ptr %439, align 1, !dbg !334
  %441 = sext i8 %440 to i32, !dbg !334
  %442 = icmp eq i32 %441, 88, !dbg !335
  %443 = zext i1 %442 to i32, !dbg !335
  call void @print_formated_integer(ptr noundef %431, ptr noundef %432, i8 noundef signext %433, i64 noundef %435, i64 noundef %437, i32 noundef 0, i64 noundef %438, i32 noundef 16, i32 noundef %443), !dbg !336
  br label %590, !dbg !337

444:                                              ; preds = %130, %130
  %445 = load i8, ptr %12, align 1, !dbg !338
  %446 = sext i8 %445 to i32, !dbg !338
  %447 = icmp eq i32 %446, 76, !dbg !340
  br i1 %447, label %448, label %465, !dbg !341

448:                                              ; preds = %444
  %449 = load ptr, ptr %8, align 8, !dbg !342
  %450 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 0, !dbg !342
  %451 = load i32, ptr %450, align 8, !dbg !342
  %452 = icmp ule i32 %451, 40, !dbg !342
  br i1 %452, label %453, label %458, !dbg !342

453:                                              ; preds = %448
  %454 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 3, !dbg !342
  %455 = load ptr, ptr %454, align 8, !dbg !342
  %456 = getelementptr i8, ptr %455, i32 %451, !dbg !342
  %457 = add i32 %451, 8, !dbg !342
  store i32 %457, ptr %450, align 8, !dbg !342
  br label %462, !dbg !342

458:                                              ; preds = %448
  %459 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 2, !dbg !342
  %460 = load ptr, ptr %459, align 8, !dbg !342
  %461 = getelementptr i8, ptr %460, i32 8, !dbg !342
  store ptr %461, ptr %459, align 8, !dbg !342
  br label %462, !dbg !342

462:                                              ; preds = %458, %453
  %463 = phi ptr [ %456, %453 ], [ %460, %458 ], !dbg !342
  %464 = load i64, ptr %463, align 8, !dbg !342
  store i64 %464, ptr %13, align 8, !dbg !344
  br label %529, !dbg !345

465:                                              ; preds = %444
  %466 = load i8, ptr %12, align 1, !dbg !346
  %467 = sext i8 %466 to i32, !dbg !346
  %468 = icmp eq i32 %467, 108, !dbg !348
  br i1 %468, label %469, label %486, !dbg !349

469:                                              ; preds = %465
  %470 = load ptr, ptr %8, align 8, !dbg !350
  %471 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 0, !dbg !350
  %472 = load i32, ptr %471, align 8, !dbg !350
  %473 = icmp ule i32 %472, 40, !dbg !350
  br i1 %473, label %474, label %479, !dbg !350

474:                                              ; preds = %469
  %475 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 3, !dbg !350
  %476 = load ptr, ptr %475, align 8, !dbg !350
  %477 = getelementptr i8, ptr %476, i32 %472, !dbg !350
  %478 = add i32 %472, 8, !dbg !350
  store i32 %478, ptr %471, align 8, !dbg !350
  br label %483, !dbg !350

479:                                              ; preds = %469
  %480 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 2, !dbg !350
  %481 = load ptr, ptr %480, align 8, !dbg !350
  %482 = getelementptr i8, ptr %481, i32 8, !dbg !350
  store ptr %482, ptr %480, align 8, !dbg !350
  br label %483, !dbg !350

483:                                              ; preds = %479, %474
  %484 = phi ptr [ %477, %474 ], [ %481, %479 ], !dbg !350
  %485 = load i64, ptr %484, align 8, !dbg !350
  store i64 %485, ptr %13, align 8, !dbg !352
  br label %528, !dbg !353

486:                                              ; preds = %465
  %487 = load i8, ptr %12, align 1, !dbg !354
  %488 = sext i8 %487 to i32, !dbg !354
  %489 = icmp eq i32 %488, 104, !dbg !356
  br i1 %489, label %490, label %509, !dbg !357

490:                                              ; preds = %486
  %491 = load ptr, ptr %8, align 8, !dbg !358
  %492 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 0, !dbg !358
  %493 = load i32, ptr %492, align 8, !dbg !358
  %494 = icmp ule i32 %493, 40, !dbg !358
  br i1 %494, label %495, label %500, !dbg !358

495:                                              ; preds = %490
  %496 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 3, !dbg !358
  %497 = load ptr, ptr %496, align 8, !dbg !358
  %498 = getelementptr i8, ptr %497, i32 %493, !dbg !358
  %499 = add i32 %493, 8, !dbg !358
  store i32 %499, ptr %492, align 8, !dbg !358
  br label %504, !dbg !358

500:                                              ; preds = %490
  %501 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 2, !dbg !358
  %502 = load ptr, ptr %501, align 8, !dbg !358
  %503 = getelementptr i8, ptr %502, i32 8, !dbg !358
  store ptr %503, ptr %501, align 8, !dbg !358
  br label %504, !dbg !358

504:                                              ; preds = %500, %495
  %505 = phi ptr [ %498, %495 ], [ %502, %500 ], !dbg !358
  %506 = load i32, ptr %505, align 4, !dbg !358
  %507 = trunc i32 %506 to i16, !dbg !360
  %508 = sext i16 %507 to i64, !dbg !360
  store i64 %508, ptr %13, align 8, !dbg !361
  br label %527, !dbg !362

509:                                              ; preds = %486
  %510 = load ptr, ptr %8, align 8, !dbg !363
  %511 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 0, !dbg !363
  %512 = load i32, ptr %511, align 8, !dbg !363
  %513 = icmp ule i32 %512, 40, !dbg !363
  br i1 %513, label %514, label %519, !dbg !363

514:                                              ; preds = %509
  %515 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 3, !dbg !363
  %516 = load ptr, ptr %515, align 8, !dbg !363
  %517 = getelementptr i8, ptr %516, i32 %512, !dbg !363
  %518 = add i32 %512, 8, !dbg !363
  store i32 %518, ptr %511, align 8, !dbg !363
  br label %523, !dbg !363

519:                                              ; preds = %509
  %520 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 2, !dbg !363
  %521 = load ptr, ptr %520, align 8, !dbg !363
  %522 = getelementptr i8, ptr %521, i32 8, !dbg !363
  store ptr %522, ptr %520, align 8, !dbg !363
  br label %523, !dbg !363

523:                                              ; preds = %519, %514
  %524 = phi ptr [ %517, %514 ], [ %521, %519 ], !dbg !363
  %525 = load i32, ptr %524, align 4, !dbg !363
  %526 = sext i32 %525 to i64, !dbg !363
  store i64 %526, ptr %13, align 8, !dbg !365
  br label %527

527:                                              ; preds = %523, %504
  br label %528

528:                                              ; preds = %527, %483
  br label %529

529:                                              ; preds = %528, %462
  %530 = load ptr, ptr %5, align 8, !dbg !366
  %531 = load ptr, ptr %6, align 8, !dbg !367
  %532 = load i8, ptr %9, align 1, !dbg !368
  %533 = load i32, ptr %10, align 4, !dbg !369
  %534 = sext i32 %533 to i64, !dbg !369
  %535 = load i32, ptr %11, align 4, !dbg !370
  %536 = sext i32 %535 to i64, !dbg !370
  %537 = load i64, ptr %13, align 8, !dbg !371
  call void @print_formated_integer(ptr noundef %530, ptr noundef %531, i8 noundef signext %532, i64 noundef %534, i64 noundef %536, i32 noundef 1, i64 noundef %537, i32 noundef 10, i32 noundef 0), !dbg !372
  br label %590, !dbg !373

538:                                              ; preds = %130
  %539 = load ptr, ptr %8, align 8, !dbg !374
  %540 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 0, !dbg !374
  %541 = load i32, ptr %540, align 8, !dbg !374
  %542 = icmp ule i32 %541, 40, !dbg !374
  br i1 %542, label %543, label %548, !dbg !374

543:                                              ; preds = %538
  %544 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 3, !dbg !374
  %545 = load ptr, ptr %544, align 8, !dbg !374
  %546 = getelementptr i8, ptr %545, i32 %541, !dbg !374
  %547 = add i32 %541, 8, !dbg !374
  store i32 %547, ptr %540, align 8, !dbg !374
  br label %552, !dbg !374

548:                                              ; preds = %538
  %549 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 2, !dbg !374
  %550 = load ptr, ptr %549, align 8, !dbg !374
  %551 = getelementptr i8, ptr %550, i32 8, !dbg !374
  store ptr %551, ptr %549, align 8, !dbg !374
  br label %552, !dbg !374

552:                                              ; preds = %548, %543
  %553 = phi ptr [ %546, %543 ], [ %550, %548 ], !dbg !374
  %554 = load ptr, ptr %553, align 8, !dbg !374
  store ptr %554, ptr %14, align 8, !dbg !375
  %555 = load ptr, ptr %5, align 8, !dbg !376
  %556 = load ptr, ptr %6, align 8, !dbg !377
  %557 = load i32, ptr %10, align 4, !dbg !378
  %558 = sext i32 %557 to i64, !dbg !378
  %559 = load ptr, ptr %14, align 8, !dbg !379
  %560 = ptrtoint ptr %559 to i64, !dbg !380
  call void @print_formated_integer(ptr noundef %555, ptr noundef %556, i8 noundef signext 48, i64 noundef %558, i64 noundef 16, i32 noundef 0, i64 noundef %560, i32 noundef 16, i32 noundef 0), !dbg !381
  br label %590, !dbg !382

561:                                              ; preds = %130
  %562 = load ptr, ptr %8, align 8, !dbg !383
  %563 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 0, !dbg !383
  %564 = load i32, ptr %563, align 8, !dbg !383
  %565 = icmp ule i32 %564, 40, !dbg !383
  br i1 %565, label %566, label %571, !dbg !383

566:                                              ; preds = %561
  %567 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 3, !dbg !383
  %568 = load ptr, ptr %567, align 8, !dbg !383
  %569 = getelementptr i8, ptr %568, i32 %564, !dbg !383
  %570 = add i32 %564, 8, !dbg !383
  store i32 %570, ptr %563, align 8, !dbg !383
  br label %575, !dbg !383

571:                                              ; preds = %561
  %572 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 2, !dbg !383
  %573 = load ptr, ptr %572, align 8, !dbg !383
  %574 = getelementptr i8, ptr %573, i32 8, !dbg !383
  store ptr %574, ptr %572, align 8, !dbg !383
  br label %575, !dbg !383

575:                                              ; preds = %571, %566
  %576 = phi ptr [ %569, %566 ], [ %573, %571 ], !dbg !383
  %577 = load ptr, ptr %576, align 8, !dbg !383
  store ptr %577, ptr %14, align 8, !dbg !384
  %578 = load ptr, ptr %5, align 8, !dbg !385
  %579 = load ptr, ptr %6, align 8, !dbg !386
  %580 = load i8, ptr %9, align 1, !dbg !387
  %581 = load i32, ptr %10, align 4, !dbg !388
  %582 = load ptr, ptr %14, align 8, !dbg !389
  call void @print_formated_string(ptr noundef %578, ptr noundef %579, i8 noundef signext %580, i32 noundef %581, ptr noundef %582), !dbg !390
  br label %590, !dbg !391

583:                                              ; preds = %130
  %584 = load ptr, ptr %5, align 8, !dbg !392
  %585 = load ptr, ptr %6, align 8, !dbg !393
  call void @put_char(ptr noundef %584, ptr noundef %585, i8 noundef signext 37), !dbg !394
  %586 = load ptr, ptr %5, align 8, !dbg !395
  %587 = load ptr, ptr %6, align 8, !dbg !396
  %588 = load ptr, ptr %7, align 8, !dbg !397
  %589 = load i8, ptr %588, align 1, !dbg !398
  call void @put_char(ptr noundef %586, ptr noundef %587, i8 noundef signext %589), !dbg !399
  br label %590, !dbg !400

590:                                              ; preds = %583, %575, %552, %529, %430, %336, %242, %153, %134
  %591 = load i32, ptr %11, align 4, !dbg !401
  br label %592

592:                                              ; preds = %590, %25
  br label %593, !dbg !402

593:                                              ; preds = %592
  %594 = load ptr, ptr %7, align 8, !dbg !403
  %595 = getelementptr inbounds i8, ptr %594, i32 1, !dbg !403
  store ptr %595, ptr %7, align 8, !dbg !403
  br label %15, !dbg !404, !llvm.loop !405

596:                                              ; preds = %15
  ret i32 0, !dbg !407
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @sout(ptr noundef %0, i8 noundef signext %1) #0 !dbg !408 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !409, metadata !DIExpression()), !dbg !410
  store i8 %1, ptr %4, align 1
  call void @llvm.dbg.declare(metadata ptr %4, metadata !411, metadata !DIExpression()), !dbg !412
  %5 = call i64 @write(i32 noundef 1, ptr noundef %4, i64 noundef 1), !dbg !413
  ret void, !dbg !414
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !415 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !419, metadata !DIExpression()), !dbg !420
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !421, metadata !DIExpression()), !dbg !422
  %6 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef 42), !dbg !423
  ret i32 0, !dbg !424
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @put_char(ptr noundef %0, ptr noundef %1, i8 noundef signext %2) #0 !dbg !425 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !428, metadata !DIExpression()), !dbg !429
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !430, metadata !DIExpression()), !dbg !431
  store i8 %2, ptr %6, align 1
  call void @llvm.dbg.declare(metadata ptr %6, metadata !432, metadata !DIExpression()), !dbg !433
  %7 = load ptr, ptr %4, align 8, !dbg !434
  %8 = load ptr, ptr %5, align 8, !dbg !435
  %9 = load i8, ptr %6, align 1, !dbg !436
  call void %7(ptr noundef %8, i8 noundef signext %9), !dbg !437
  ret void, !dbg !438
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_integer(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i64 noundef %3, i64 noundef %4, i32 noundef %5, i64 noundef %6, i32 noundef %7, i32 noundef %8) #0 !dbg !439 {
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
  call void @llvm.dbg.declare(metadata ptr %10, metadata !444, metadata !DIExpression()), !dbg !445
  store ptr %1, ptr %11, align 8
  call void @llvm.dbg.declare(metadata ptr %11, metadata !446, metadata !DIExpression()), !dbg !447
  store i8 %2, ptr %12, align 1
  call void @llvm.dbg.declare(metadata ptr %12, metadata !448, metadata !DIExpression()), !dbg !449
  store i64 %3, ptr %13, align 8
  call void @llvm.dbg.declare(metadata ptr %13, metadata !450, metadata !DIExpression()), !dbg !451
  store i64 %4, ptr %14, align 8
  call void @llvm.dbg.declare(metadata ptr %14, metadata !452, metadata !DIExpression()), !dbg !453
  store i32 %5, ptr %15, align 4
  call void @llvm.dbg.declare(metadata ptr %15, metadata !454, metadata !DIExpression()), !dbg !455
  store i64 %6, ptr %16, align 8
  call void @llvm.dbg.declare(metadata ptr %16, metadata !456, metadata !DIExpression()), !dbg !457
  store i32 %7, ptr %17, align 4
  call void @llvm.dbg.declare(metadata ptr %17, metadata !458, metadata !DIExpression()), !dbg !459
  store i32 %8, ptr %18, align 4
  call void @llvm.dbg.declare(metadata ptr %18, metadata !460, metadata !DIExpression()), !dbg !461
  call void @llvm.dbg.declare(metadata ptr %19, metadata !462, metadata !DIExpression()), !dbg !463
  call void @llvm.dbg.declare(metadata ptr %20, metadata !464, metadata !DIExpression()), !dbg !468
  call void @llvm.dbg.declare(metadata ptr %21, metadata !469, metadata !DIExpression()), !dbg !470
  %22 = load i64, ptr %13, align 8, !dbg !471
  %23 = load i32, ptr %15, align 4, !dbg !472
  %24 = icmp ne i32 %23, 0, !dbg !472
  br i1 %24, label %25, label %63, !dbg !474

25:                                               ; preds = %9
  %26 = load i64, ptr %16, align 8, !dbg !475
  %27 = icmp slt i64 %26, 0, !dbg !478
  br i1 %27, label %28, label %37, !dbg !479

28:                                               ; preds = %25
  store i8 45, ptr %19, align 1, !dbg !480
  %29 = load i64, ptr %16, align 8, !dbg !482
  %30 = sub nsw i64 0, %29, !dbg !483
  store i64 %30, ptr %16, align 8, !dbg !484
  %31 = load i64, ptr %13, align 8, !dbg !485
  %32 = icmp ugt i64 %31, 0, !dbg !487
  br i1 %32, label %33, label %36, !dbg !488

33:                                               ; preds = %28
  %34 = load i64, ptr %13, align 8, !dbg !489
  %35 = add i64 %34, -1, !dbg !489
  store i64 %35, ptr %13, align 8, !dbg !489
  br label %36, !dbg !491

36:                                               ; preds = %33, %28
  br label %62, !dbg !492

37:                                               ; preds = %25
  %38 = load i8, ptr %12, align 1, !dbg !493
  %39 = sext i8 %38 to i32, !dbg !493
  %40 = icmp eq i32 %39, 43, !dbg !495
  br i1 %40, label %41, label %48, !dbg !496

41:                                               ; preds = %37
  store i8 43, ptr %19, align 1, !dbg !497
  %42 = load i64, ptr %13, align 8, !dbg !499
  %43 = icmp ugt i64 %42, 0, !dbg !501
  br i1 %43, label %44, label %47, !dbg !502

44:                                               ; preds = %41
  %45 = load i64, ptr %13, align 8, !dbg !503
  %46 = add i64 %45, -1, !dbg !503
  store i64 %46, ptr %13, align 8, !dbg !503
  br label %47, !dbg !505

47:                                               ; preds = %44, %41
  br label %61, !dbg !506

48:                                               ; preds = %37
  %49 = load i8, ptr %12, align 1, !dbg !507
  %50 = sext i8 %49 to i32, !dbg !507
  %51 = icmp eq i32 %50, 32, !dbg !509
  br i1 %51, label %52, label %59, !dbg !510

52:                                               ; preds = %48
  store i8 32, ptr %19, align 1, !dbg !511
  %53 = load i64, ptr %13, align 8, !dbg !513
  %54 = icmp ugt i64 %53, 0, !dbg !515
  br i1 %54, label %55, label %58, !dbg !516

55:                                               ; preds = %52
  %56 = load i64, ptr %13, align 8, !dbg !517
  %57 = add i64 %56, -1, !dbg !517
  store i64 %57, ptr %13, align 8, !dbg !517
  br label %58, !dbg !519

58:                                               ; preds = %55, %52
  br label %60, !dbg !520

59:                                               ; preds = %48
  store i8 0, ptr %19, align 1, !dbg !521
  br label %60

60:                                               ; preds = %59, %58
  br label %61

61:                                               ; preds = %60, %47
  br label %62

62:                                               ; preds = %61, %36
  br label %64, !dbg !523

63:                                               ; preds = %9
  store i8 0, ptr %19, align 1, !dbg !524
  br label %64

64:                                               ; preds = %63, %62
  %65 = load i64, ptr %16, align 8, !dbg !526
  %66 = icmp eq i64 %65, 0, !dbg !528
  br i1 %66, label %67, label %70, !dbg !529

67:                                               ; preds = %64
  %68 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !530
  %69 = call ptr @strcpy(ptr noundef %68, ptr noundef @.str.1), !dbg !532
  br label %76, !dbg !533

70:                                               ; preds = %64
  %71 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !534
  %72 = load i64, ptr %16, align 8, !dbg !536
  %73 = load i32, ptr %17, align 4, !dbg !537
  %74 = load i32, ptr %18, align 4, !dbg !538
  %75 = call ptr @print_integer(ptr noundef %71, i64 noundef %72, i32 noundef %73, i32 noundef %74), !dbg !539
  br label %76

76:                                               ; preds = %70, %67
  %77 = load i64, ptr %14, align 8, !dbg !540
  %78 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !542
  %79 = call i64 @strlen(ptr noundef %78), !dbg !543
  %80 = icmp ult i64 %77, %79, !dbg !544
  br i1 %80, label %81, label %84, !dbg !545

81:                                               ; preds = %76
  %82 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !546
  %83 = call i64 @strlen(ptr noundef %82), !dbg !548
  store i64 %83, ptr %14, align 8, !dbg !549
  br label %84, !dbg !550

84:                                               ; preds = %81, %76
  %85 = load i64, ptr %13, align 8, !dbg !551
  %86 = load i64, ptr %14, align 8, !dbg !553
  %87 = icmp ult i64 %85, %86, !dbg !554
  br i1 %87, label %88, label %90, !dbg !555

88:                                               ; preds = %84
  %89 = load i64, ptr %14, align 8, !dbg !556
  store i64 %89, ptr %13, align 8, !dbg !558
  br label %90, !dbg !559

90:                                               ; preds = %88, %84
  %91 = load i8, ptr %12, align 1, !dbg !560
  %92 = sext i8 %91 to i32, !dbg !560
  %93 = icmp ne i32 %92, 45, !dbg !562
  br i1 %93, label %94, label %141, !dbg !563

94:                                               ; preds = %90
  %95 = load i8, ptr %12, align 1, !dbg !564
  %96 = sext i8 %95 to i32, !dbg !564
  %97 = icmp eq i32 %96, 48, !dbg !567
  br i1 %97, label %98, label %119, !dbg !568

98:                                               ; preds = %94
  store i64 0, ptr %21, align 8, !dbg !569
  br label %99, !dbg !572

99:                                               ; preds = %108, %98
  %100 = load i64, ptr %21, align 8, !dbg !573
  %101 = load i64, ptr %13, align 8, !dbg !575
  %102 = load i64, ptr %14, align 8, !dbg !576
  %103 = sub i64 %101, %102, !dbg !577
  %104 = icmp ult i64 %100, %103, !dbg !578
  br i1 %104, label %105, label %111, !dbg !579

105:                                              ; preds = %99
  %106 = load ptr, ptr %10, align 8, !dbg !580
  %107 = load ptr, ptr %11, align 8, !dbg !582
  call void @put_char(ptr noundef %106, ptr noundef %107, i8 noundef signext 48), !dbg !583
  br label %108, !dbg !584

108:                                              ; preds = %105
  %109 = load i64, ptr %21, align 8, !dbg !585
  %110 = add i64 %109, 1, !dbg !585
  store i64 %110, ptr %21, align 8, !dbg !585
  br label %99, !dbg !586, !llvm.loop !587

111:                                              ; preds = %99
  %112 = load i8, ptr %19, align 1, !dbg !589
  %113 = icmp ne i8 %112, 0, !dbg !589
  br i1 %113, label %114, label %118, !dbg !591

114:                                              ; preds = %111
  %115 = load ptr, ptr %10, align 8, !dbg !592
  %116 = load ptr, ptr %11, align 8, !dbg !594
  %117 = load i8, ptr %19, align 1, !dbg !595
  call void @put_char(ptr noundef %115, ptr noundef %116, i8 noundef signext %117), !dbg !596
  br label %118, !dbg !597

118:                                              ; preds = %114, %111
  br label %140, !dbg !598

119:                                              ; preds = %94
  %120 = load i8, ptr %19, align 1, !dbg !599
  %121 = icmp ne i8 %120, 0, !dbg !599
  br i1 %121, label %122, label %126, !dbg !602

122:                                              ; preds = %119
  %123 = load ptr, ptr %10, align 8, !dbg !603
  %124 = load ptr, ptr %11, align 8, !dbg !605
  %125 = load i8, ptr %19, align 1, !dbg !606
  call void @put_char(ptr noundef %123, ptr noundef %124, i8 noundef signext %125), !dbg !607
  br label %126, !dbg !608

126:                                              ; preds = %122, %119
  store i64 0, ptr %21, align 8, !dbg !609
  br label %127, !dbg !611

127:                                              ; preds = %136, %126
  %128 = load i64, ptr %21, align 8, !dbg !612
  %129 = load i64, ptr %13, align 8, !dbg !614
  %130 = load i64, ptr %14, align 8, !dbg !615
  %131 = sub i64 %129, %130, !dbg !616
  %132 = icmp ult i64 %128, %131, !dbg !617
  br i1 %132, label %133, label %139, !dbg !618

133:                                              ; preds = %127
  %134 = load ptr, ptr %10, align 8, !dbg !619
  %135 = load ptr, ptr %11, align 8, !dbg !621
  call void @put_char(ptr noundef %134, ptr noundef %135, i8 noundef signext 32), !dbg !622
  br label %136, !dbg !623

136:                                              ; preds = %133
  %137 = load i64, ptr %21, align 8, !dbg !624
  %138 = add i64 %137, 1, !dbg !624
  store i64 %138, ptr %21, align 8, !dbg !624
  br label %127, !dbg !625, !llvm.loop !626

139:                                              ; preds = %127
  br label %140

140:                                              ; preds = %139, %118
  br label %141, !dbg !628

141:                                              ; preds = %140, %90
  store i64 0, ptr %21, align 8, !dbg !629
  br label %142, !dbg !631

142:                                              ; preds = %160, %141
  %143 = load i64, ptr %21, align 8, !dbg !632
  %144 = load i64, ptr %14, align 8, !dbg !634
  %145 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !635
  %146 = call i64 @strlen(ptr noundef %145), !dbg !636
  %147 = sub i64 %144, %146, !dbg !637
  %148 = icmp ult i64 %143, %147, !dbg !638
  br i1 %148, label %149, label %163, !dbg !639

149:                                              ; preds = %142
  %150 = load i8, ptr %12, align 1, !dbg !640
  %151 = sext i8 %150 to i32, !dbg !640
  %152 = icmp eq i32 %151, 48, !dbg !643
  br i1 %152, label %153, label %156, !dbg !644

153:                                              ; preds = %149
  %154 = load ptr, ptr %10, align 8, !dbg !645
  %155 = load ptr, ptr %11, align 8, !dbg !647
  call void @put_char(ptr noundef %154, ptr noundef %155, i8 noundef signext 48), !dbg !648
  br label %159, !dbg !649

156:                                              ; preds = %149
  %157 = load ptr, ptr %10, align 8, !dbg !650
  %158 = load ptr, ptr %11, align 8, !dbg !652
  call void @put_char(ptr noundef %157, ptr noundef %158, i8 noundef signext 32), !dbg !653
  br label %159

159:                                              ; preds = %156, %153
  br label %160, !dbg !654

160:                                              ; preds = %159
  %161 = load i64, ptr %21, align 8, !dbg !655
  %162 = add i64 %161, 1, !dbg !655
  store i64 %162, ptr %21, align 8, !dbg !655
  br label %142, !dbg !656, !llvm.loop !657

163:                                              ; preds = %142
  store i64 0, ptr %21, align 8, !dbg !659
  br label %164, !dbg !661

164:                                              ; preds = %175, %163
  %165 = load i64, ptr %21, align 8, !dbg !662
  %166 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !664
  %167 = call i64 @strlen(ptr noundef %166), !dbg !665
  %168 = icmp ult i64 %165, %167, !dbg !666
  br i1 %168, label %169, label %178, !dbg !667

169:                                              ; preds = %164
  %170 = load ptr, ptr %10, align 8, !dbg !668
  %171 = load ptr, ptr %11, align 8, !dbg !670
  %172 = load i64, ptr %21, align 8, !dbg !671
  %173 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 %172, !dbg !672
  %174 = load i8, ptr %173, align 1, !dbg !672
  call void @put_char(ptr noundef %170, ptr noundef %171, i8 noundef signext %174), !dbg !673
  br label %175, !dbg !674

175:                                              ; preds = %169
  %176 = load i64, ptr %21, align 8, !dbg !675
  %177 = add i64 %176, 1, !dbg !675
  store i64 %177, ptr %21, align 8, !dbg !675
  br label %164, !dbg !676, !llvm.loop !677

178:                                              ; preds = %164
  %179 = load i8, ptr %12, align 1, !dbg !679
  %180 = sext i8 %179 to i32, !dbg !679
  %181 = icmp eq i32 %180, 45, !dbg !681
  br i1 %181, label %182, label %197, !dbg !682

182:                                              ; preds = %178
  store i64 0, ptr %21, align 8, !dbg !683
  br label %183, !dbg !686

183:                                              ; preds = %193, %182
  %184 = load i64, ptr %21, align 8, !dbg !687
  %185 = load i64, ptr %13, align 8, !dbg !689
  %186 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !690
  %187 = call i64 @strlen(ptr noundef %186), !dbg !691
  %188 = sub i64 %185, %187, !dbg !692
  %189 = icmp ult i64 %184, %188, !dbg !693
  br i1 %189, label %190, label %196, !dbg !694

190:                                              ; preds = %183
  %191 = load ptr, ptr %10, align 8, !dbg !695
  %192 = load ptr, ptr %11, align 8, !dbg !697
  call void @put_char(ptr noundef %191, ptr noundef %192, i8 noundef signext 32), !dbg !698
  br label %193, !dbg !699

193:                                              ; preds = %190
  %194 = load i64, ptr %21, align 8, !dbg !700
  %195 = add i64 %194, 1, !dbg !700
  store i64 %195, ptr %21, align 8, !dbg !700
  br label %183, !dbg !701, !llvm.loop !702

196:                                              ; preds = %183
  br label %197, !dbg !704

197:                                              ; preds = %196, %178
  ret void, !dbg !705
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_string(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i32 noundef %3, ptr noundef %4) #0 !dbg !706 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !709, metadata !DIExpression()), !dbg !710
  store ptr %1, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !711, metadata !DIExpression()), !dbg !712
  store i8 %2, ptr %8, align 1
  call void @llvm.dbg.declare(metadata ptr %8, metadata !713, metadata !DIExpression()), !dbg !714
  store i32 %3, ptr %9, align 4
  call void @llvm.dbg.declare(metadata ptr %9, metadata !715, metadata !DIExpression()), !dbg !716
  store ptr %4, ptr %10, align 8
  call void @llvm.dbg.declare(metadata ptr %10, metadata !717, metadata !DIExpression()), !dbg !718
  call void @llvm.dbg.declare(metadata ptr %11, metadata !719, metadata !DIExpression()), !dbg !720
  %14 = load i32, ptr %9, align 4, !dbg !721
  %15 = sext i32 %14 to i64, !dbg !721
  %16 = load ptr, ptr %10, align 8, !dbg !722
  %17 = call i64 @strlen(ptr noundef %16), !dbg !723
  %18 = sub i64 %15, %17, !dbg !724
  %19 = trunc i64 %18 to i32, !dbg !721
  store i32 %19, ptr %11, align 4, !dbg !720
  %20 = load i32, ptr %11, align 4, !dbg !725
  %21 = icmp slt i32 %20, 0, !dbg !727
  br i1 %21, label %22, label %23, !dbg !728

22:                                               ; preds = %5
  store i32 0, ptr %11, align 4, !dbg !729
  br label %23, !dbg !731

23:                                               ; preds = %22, %5
  %24 = load i8, ptr %8, align 1, !dbg !732
  %25 = sext i8 %24 to i32, !dbg !732
  %26 = icmp eq i32 %25, 43, !dbg !734
  br i1 %26, label %31, label %27, !dbg !735

27:                                               ; preds = %23
  %28 = load i8, ptr %8, align 1, !dbg !736
  %29 = sext i8 %28 to i32, !dbg !736
  %30 = icmp eq i32 %29, 0, !dbg !737
  br i1 %30, label %31, label %43, !dbg !738

31:                                               ; preds = %27, %23
  call void @llvm.dbg.declare(metadata ptr %12, metadata !739, metadata !DIExpression()), !dbg !742
  store i32 0, ptr %12, align 4, !dbg !742
  br label %32, !dbg !743

32:                                               ; preds = %39, %31
  %33 = load i32, ptr %12, align 4, !dbg !744
  %34 = load i32, ptr %11, align 4, !dbg !746
  %35 = icmp slt i32 %33, %34, !dbg !747
  br i1 %35, label %36, label %42, !dbg !748

36:                                               ; preds = %32
  %37 = load ptr, ptr %6, align 8, !dbg !749
  %38 = load ptr, ptr %7, align 8, !dbg !751
  call void @put_char(ptr noundef %37, ptr noundef %38, i8 noundef signext 32), !dbg !752
  br label %39, !dbg !753

39:                                               ; preds = %36
  %40 = load i32, ptr %12, align 4, !dbg !754
  %41 = add nsw i32 %40, 1, !dbg !754
  store i32 %41, ptr %12, align 4, !dbg !754
  br label %32, !dbg !755, !llvm.loop !756

42:                                               ; preds = %32
  br label %43, !dbg !758

43:                                               ; preds = %42, %27
  br label %44, !dbg !759

44:                                               ; preds = %54, %43
  %45 = load ptr, ptr %10, align 8, !dbg !760
  %46 = load i8, ptr %45, align 1, !dbg !763
  %47 = sext i8 %46 to i32, !dbg !763
  %48 = icmp ne i32 %47, 0, !dbg !764
  br i1 %48, label %49, label %57, !dbg !765

49:                                               ; preds = %44
  %50 = load ptr, ptr %6, align 8, !dbg !766
  %51 = load ptr, ptr %7, align 8, !dbg !768
  %52 = load ptr, ptr %10, align 8, !dbg !769
  %53 = load i8, ptr %52, align 1, !dbg !770
  call void @put_char(ptr noundef %50, ptr noundef %51, i8 noundef signext %53), !dbg !771
  br label %54, !dbg !772

54:                                               ; preds = %49
  %55 = load ptr, ptr %10, align 8, !dbg !773
  %56 = getelementptr inbounds i8, ptr %55, i32 1, !dbg !773
  store ptr %56, ptr %10, align 8, !dbg !773
  br label %44, !dbg !774, !llvm.loop !775

57:                                               ; preds = %44
  %58 = load i8, ptr %8, align 1, !dbg !777
  %59 = sext i8 %58 to i32, !dbg !777
  %60 = icmp eq i32 %59, 45, !dbg !779
  br i1 %60, label %61, label %73, !dbg !780

61:                                               ; preds = %57
  call void @llvm.dbg.declare(metadata ptr %13, metadata !781, metadata !DIExpression()), !dbg !784
  store i32 0, ptr %13, align 4, !dbg !784
  br label %62, !dbg !785

62:                                               ; preds = %69, %61
  %63 = load i32, ptr %13, align 4, !dbg !786
  %64 = load i32, ptr %11, align 4, !dbg !788
  %65 = icmp slt i32 %63, %64, !dbg !789
  br i1 %65, label %66, label %72, !dbg !790

66:                                               ; preds = %62
  %67 = load ptr, ptr %6, align 8, !dbg !791
  %68 = load ptr, ptr %7, align 8, !dbg !793
  call void @put_char(ptr noundef %67, ptr noundef %68, i8 noundef signext 32), !dbg !794
  br label %69, !dbg !795

69:                                               ; preds = %66
  %70 = load i32, ptr %13, align 4, !dbg !796
  %71 = add nsw i32 %70, 1, !dbg !796
  store i32 %71, ptr %13, align 4, !dbg !796
  br label %62, !dbg !797, !llvm.loop !798

72:                                               ; preds = %62
  br label %73, !dbg !800

73:                                               ; preds = %72, %57
  ret void, !dbg !801
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @strcpy(ptr noalias noundef %0, ptr noalias noundef %1) #0 !dbg !802 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !807, metadata !DIExpression()), !dbg !808
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !809, metadata !DIExpression()), !dbg !810
  call void @llvm.dbg.declare(metadata ptr %5, metadata !811, metadata !DIExpression()), !dbg !812
  %6 = load ptr, ptr %3, align 8, !dbg !813
  store ptr %6, ptr %5, align 8, !dbg !812
  br label %7, !dbg !814

7:                                                ; preds = %15, %2
  %8 = load ptr, ptr %4, align 8, !dbg !815
  %9 = load i8, ptr %8, align 1, !dbg !817
  %10 = load ptr, ptr %3, align 8, !dbg !818
  store i8 %9, ptr %10, align 1, !dbg !819
  %11 = load ptr, ptr %3, align 8, !dbg !820
  %12 = getelementptr inbounds i8, ptr %11, i32 1, !dbg !820
  store ptr %12, ptr %3, align 8, !dbg !820
  %13 = load ptr, ptr %4, align 8, !dbg !821
  %14 = getelementptr inbounds i8, ptr %13, i32 1, !dbg !821
  store ptr %14, ptr %4, align 8, !dbg !821
  br label %15, !dbg !822

15:                                               ; preds = %7
  %16 = load ptr, ptr %4, align 8, !dbg !823
  %17 = load i8, ptr %16, align 1, !dbg !824
  %18 = sext i8 %17 to i32, !dbg !824
  %19 = icmp ne i32 %18, 0, !dbg !825
  br i1 %19, label %7, label %20, !dbg !822, !llvm.loop !826

20:                                               ; preds = %15
  %21 = load ptr, ptr %5, align 8, !dbg !828
  ret ptr %21, !dbg !829
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @print_integer(ptr noundef %0, i64 noundef %1, i32 noundef %2, i32 noundef %3) #0 !dbg !14 {
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !830, metadata !DIExpression()), !dbg !831
  store i64 %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !832, metadata !DIExpression()), !dbg !833
  store i32 %2, ptr %7, align 4
  call void @llvm.dbg.declare(metadata ptr %7, metadata !834, metadata !DIExpression()), !dbg !835
  store i32 %3, ptr %8, align 4
  call void @llvm.dbg.declare(metadata ptr %8, metadata !836, metadata !DIExpression()), !dbg !837
  %9 = load i64, ptr %6, align 8, !dbg !838
  %10 = icmp ne i64 %9, 0, !dbg !840
  br i1 %10, label %11, label %41, !dbg !841

11:                                               ; preds = %4
  %12 = load ptr, ptr %5, align 8, !dbg !842
  %13 = load i64, ptr %6, align 8, !dbg !844
  %14 = load i32, ptr %7, align 4, !dbg !845
  %15 = zext i32 %14 to i64, !dbg !845
  %16 = udiv i64 %13, %15, !dbg !846
  %17 = load i32, ptr %7, align 4, !dbg !847
  %18 = load i32, ptr %8, align 4, !dbg !848
  %19 = call ptr @print_integer(ptr noundef %12, i64 noundef %16, i32 noundef %17, i32 noundef %18), !dbg !849
  store ptr %19, ptr %5, align 8, !dbg !850
  %20 = load i32, ptr %8, align 4, !dbg !851
  %21 = icmp ne i32 %20, 0, !dbg !851
  br i1 %21, label %22, label %31, !dbg !853

22:                                               ; preds = %11
  %23 = load i64, ptr %6, align 8, !dbg !854
  %24 = load i32, ptr %7, align 4, !dbg !856
  %25 = zext i32 %24 to i64, !dbg !856
  %26 = urem i64 %23, %25, !dbg !857
  %27 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT_UPPER, i64 0, i64 %26, !dbg !858
  %28 = load i8, ptr %27, align 1, !dbg !858
  %29 = load ptr, ptr %5, align 8, !dbg !859
  %30 = getelementptr inbounds i8, ptr %29, i32 1, !dbg !859
  store ptr %30, ptr %5, align 8, !dbg !859
  store i8 %28, ptr %29, align 1, !dbg !860
  br label %40, !dbg !861

31:                                               ; preds = %11
  %32 = load i64, ptr %6, align 8, !dbg !862
  %33 = load i32, ptr %7, align 4, !dbg !864
  %34 = zext i32 %33 to i64, !dbg !864
  %35 = urem i64 %32, %34, !dbg !865
  %36 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT, i64 0, i64 %35, !dbg !866
  %37 = load i8, ptr %36, align 1, !dbg !866
  %38 = load ptr, ptr %5, align 8, !dbg !867
  %39 = getelementptr inbounds i8, ptr %38, i32 1, !dbg !867
  store ptr %39, ptr %5, align 8, !dbg !867
  store i8 %37, ptr %38, align 1, !dbg !868
  br label %40

40:                                               ; preds = %31, %22
  br label %41, !dbg !869

41:                                               ; preds = %40, %4
  %42 = load ptr, ptr %5, align 8, !dbg !870
  store i8 0, ptr %42, align 1, !dbg !871
  %43 = load ptr, ptr %5, align 8, !dbg !872
  ret ptr %43, !dbg !873
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i64 @strlen(ptr noundef %0) #0 !dbg !874 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !877, metadata !DIExpression()), !dbg !878
  call void @llvm.dbg.declare(metadata ptr %3, metadata !879, metadata !DIExpression()), !dbg !880
  store i64 0, ptr %3, align 8, !dbg !881
  br label %4, !dbg !882

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8, !dbg !883
  %6 = load i8, ptr %5, align 1, !dbg !884
  %7 = sext i8 %6 to i32, !dbg !884
  %8 = icmp ne i32 %7, 0, !dbg !885
  br i1 %8, label %9, label %14, !dbg !882

9:                                                ; preds = %4
  %10 = load ptr, ptr %2, align 8, !dbg !886
  %11 = getelementptr inbounds i8, ptr %10, i32 1, !dbg !886
  store ptr %11, ptr %2, align 8, !dbg !886
  %12 = load i64, ptr %3, align 8, !dbg !888
  %13 = add i64 %12, 1, !dbg !888
  store i64 %13, ptr %3, align 8, !dbg !888
  br label %4, !dbg !882, !llvm.loop !889

14:                                               ; preds = %4
  %15 = load i64, ptr %3, align 8, !dbg !891
  ret i64 %15, !dbg !892
}

declare i64 @write(i32 noundef, ptr noundef, i64 noundef) #3

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }
attributes #3 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }

!llvm.dbg.cu = !{!21}
!llvm.module.flags = !{!35, !36, !37, !38, !39, !40, !41}
!llvm.ident = !{!42}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 357, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "printf_integer/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "ddacc69756b8aa3af22c7e63ffa6098c")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 32, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 4)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 103, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 16, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 2)
!12 = !DIGlobalVariableExpression(var: !13, expr: !DIExpression())
!13 = distinct !DIGlobalVariable(name: "DIGIT", scope: !14, file: !2, line: 38, type: !30, isLocal: true, isDefinition: true)
!14 = distinct !DISubprogram(name: "print_integer", scope: !2, file: !2, line: 37, type: !15, scopeLine: 37, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!15 = !DISubroutineType(types: !16)
!16 = !{!17, !17, !18, !19, !20}
!17 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!18 = !DIBasicType(name: "unsigned long long", size: 64, encoding: DW_ATE_unsigned)
!19 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!20 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!21 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !22, globals: !27, splitDebugInlining: false, nameTableKind: None)
!22 = !{!23, !4, !24, !25, !26, !18, !19}
!23 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!24 = !DIBasicType(name: "unsigned short", size: 16, encoding: DW_ATE_unsigned)
!25 = !DIBasicType(name: "short", size: 16, encoding: DW_ATE_signed)
!26 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!27 = !{!0, !7, !12, !28}
!28 = !DIGlobalVariableExpression(var: !29, expr: !DIExpression())
!29 = distinct !DIGlobalVariable(name: "DIGIT_UPPER", scope: !14, file: !2, line: 39, type: !30, isLocal: true, isDefinition: true)
!30 = !DICompositeType(tag: DW_TAG_array_type, baseType: !31, size: 136, elements: !32)
!31 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!32 = !{!33}
!33 = !DISubrange(count: 17)
!34 = !{}
!35 = !{i32 7, !"Dwarf Version", i32 5}
!36 = !{i32 2, !"Debug Info Version", i32 3}
!37 = !{i32 1, !"wchar_size", i32 4}
!38 = !{i32 8, !"PIC Level", i32 2}
!39 = !{i32 7, !"PIE Level", i32 2}
!40 = !{i32 7, !"uwtable", i32 2}
!41 = !{i32 7, !"frame-pointer", i32 2}
!42 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!43 = distinct !DISubprogram(name: "printf", scope: !2, file: !2, line: 343, type: !44, scopeLine: 343, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !21, retainedNodes: !34)
!44 = !DISubroutineType(types: !45)
!45 = !{!20, !46, null}
!46 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !31, size: 64)
!47 = !DILocalVariable(name: "fmt", arg: 1, scope: !43, file: !2, line: 343, type: !46)
!48 = !DILocation(line: 343, column: 24, scope: !43)
!49 = !DILocalVariable(name: "args", scope: !43, file: !2, line: 344, type: !50)
!50 = !DIDerivedType(tag: DW_TAG_typedef, name: "va_list", file: !51, line: 12, baseType: !52)
!51 = !DIFile(filename: "./include/__stdarg_va_list.h", directory: "", checksumkind: CSK_MD5, checksum: "7bd78a282b99fcfe41a9e3c566d14f7d")
!52 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !2, baseType: !53)
!53 = !DICompositeType(tag: DW_TAG_array_type, baseType: !54, size: 192, elements: !60)
!54 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !55)
!55 = !{!56, !57, !58, !59}
!56 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !54, file: !2, line: 344, baseType: !19, size: 32)
!57 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !54, file: !2, line: 344, baseType: !19, size: 32, offset: 32)
!58 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !54, file: !2, line: 344, baseType: !23, size: 64, offset: 64)
!59 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !54, file: !2, line: 344, baseType: !23, size: 64, offset: 128)
!60 = !{!61}
!61 = !DISubrange(count: 1)
!62 = !DILocation(line: 344, column: 10, scope: !43)
!63 = !DILocation(line: 346, column: 2, scope: !43)
!64 = !DILocation(line: 348, column: 25, scope: !43)
!65 = !DILocation(line: 348, column: 30, scope: !43)
!66 = !DILocation(line: 348, column: 2, scope: !43)
!67 = !DILocation(line: 350, column: 2, scope: !43)
!68 = !DILocation(line: 352, column: 2, scope: !43)
!69 = distinct !DISubprogram(name: "do_vprintf", scope: !2, file: !2, line: 183, type: !70, scopeLine: 184, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!70 = !DISubroutineType(types: !71)
!71 = !{!20, !72, !23, !46, !75}
!72 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !73, size: 64)
!73 = !DISubroutineType(types: !74)
!74 = !{null, !23, !4}
!75 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !54, size: 64)
!76 = !DILocalVariable(name: "func", arg: 1, scope: !69, file: !2, line: 183, type: !72)
!77 = !DILocation(line: 183, column: 19, scope: !69)
!78 = !DILocalVariable(name: "state", arg: 2, scope: !69, file: !2, line: 183, type: !23)
!79 = !DILocation(line: 183, column: 53, scope: !69)
!80 = !DILocalVariable(name: "fmt", arg: 3, scope: !69, file: !2, line: 183, type: !46)
!81 = !DILocation(line: 183, column: 72, scope: !69)
!82 = !DILocalVariable(name: "args", arg: 4, scope: !69, file: !2, line: 183, type: !75)
!83 = !DILocation(line: 183, column: 85, scope: !69)
!84 = !DILocalVariable(name: "flag", scope: !69, file: !2, line: 185, type: !4)
!85 = !DILocation(line: 185, column: 7, scope: !69)
!86 = !DILocalVariable(name: "width", scope: !69, file: !2, line: 186, type: !20)
!87 = !DILocation(line: 186, column: 6, scope: !69)
!88 = !DILocalVariable(name: "precision", scope: !69, file: !2, line: 187, type: !20)
!89 = !DILocation(line: 187, column: 6, scope: !69)
!90 = !DILocalVariable(name: "modifier", scope: !69, file: !2, line: 188, type: !4)
!91 = !DILocation(line: 188, column: 7, scope: !69)
!92 = !DILocalVariable(name: "val", scope: !69, file: !2, line: 189, type: !93)
!93 = !DIBasicType(name: "long long", size: 64, encoding: DW_ATE_signed)
!94 = !DILocation(line: 189, column: 12, scope: !69)
!95 = !DILocalVariable(name: "p", scope: !69, file: !2, line: 190, type: !46)
!96 = !DILocation(line: 190, column: 14, scope: !69)
!97 = !DILocation(line: 192, column: 2, scope: !69)
!98 = !DILocation(line: 192, column: 11, scope: !99)
!99 = distinct !DILexicalBlock(scope: !100, file: !2, line: 192, column: 2)
!100 = distinct !DILexicalBlock(scope: !69, file: !2, line: 192, column: 2)
!101 = !DILocation(line: 192, column: 10, scope: !99)
!102 = !DILocation(line: 192, column: 15, scope: !99)
!103 = !DILocation(line: 192, column: 2, scope: !100)
!104 = !DILocation(line: 193, column: 8, scope: !105)
!105 = distinct !DILexicalBlock(scope: !106, file: !2, line: 193, column: 7)
!106 = distinct !DILexicalBlock(scope: !99, file: !2, line: 192, column: 31)
!107 = !DILocation(line: 193, column: 7, scope: !105)
!108 = !DILocation(line: 193, column: 12, scope: !105)
!109 = !DILocation(line: 193, column: 7, scope: !106)
!110 = !DILocation(line: 194, column: 13, scope: !111)
!111 = distinct !DILexicalBlock(scope: !105, file: !2, line: 193, column: 20)
!112 = !DILocation(line: 194, column: 19, scope: !111)
!113 = !DILocation(line: 194, column: 27, scope: !111)
!114 = !DILocation(line: 194, column: 26, scope: !111)
!115 = !DILocation(line: 194, column: 4, scope: !111)
!116 = !DILocation(line: 196, column: 3, scope: !111)
!117 = !DILocation(line: 198, column: 7, scope: !118)
!118 = distinct !DILexicalBlock(scope: !105, file: !2, line: 196, column: 10)
!119 = !DILocation(line: 201, column: 13, scope: !118)
!120 = !DILocation(line: 201, column: 12, scope: !118)
!121 = !DILocation(line: 201, column: 4, scope: !118)
!122 = !DILocation(line: 206, column: 13, scope: !123)
!123 = distinct !DILexicalBlock(scope: !118, file: !2, line: 201, column: 18)
!124 = !DILocation(line: 206, column: 12, scope: !123)
!125 = !DILocation(line: 206, column: 10, scope: !123)
!126 = !DILocation(line: 207, column: 8, scope: !123)
!127 = !DILocation(line: 208, column: 5, scope: !123)
!128 = !DILocation(line: 210, column: 10, scope: !123)
!129 = !DILocation(line: 211, column: 5, scope: !123)
!130 = !DILocation(line: 215, column: 16, scope: !131)
!131 = distinct !DILexicalBlock(scope: !118, file: !2, line: 215, column: 8)
!132 = !DILocation(line: 215, column: 15, scope: !131)
!133 = !DILocation(line: 215, column: 12, scope: !131)
!134 = !DILocation(line: 215, column: 20, scope: !131)
!135 = !DILocation(line: 215, column: 24, scope: !131)
!136 = !DILocation(line: 215, column: 23, scope: !131)
!137 = !DILocation(line: 215, column: 28, scope: !131)
!138 = !DILocation(line: 215, column: 8, scope: !118)
!139 = !DILocation(line: 216, column: 11, scope: !140)
!140 = distinct !DILexicalBlock(scope: !131, file: !2, line: 215, column: 36)
!141 = !DILocation(line: 217, column: 5, scope: !140)
!142 = !DILocation(line: 217, column: 20, scope: !140)
!143 = !DILocation(line: 217, column: 19, scope: !140)
!144 = !DILocation(line: 217, column: 16, scope: !140)
!145 = !DILocation(line: 217, column: 24, scope: !140)
!146 = !DILocation(line: 217, column: 28, scope: !140)
!147 = !DILocation(line: 217, column: 27, scope: !140)
!148 = !DILocation(line: 217, column: 32, scope: !140)
!149 = !DILocation(line: 0, scope: !140)
!150 = !DILocation(line: 218, column: 12, scope: !151)
!151 = distinct !DILexicalBlock(scope: !140, file: !2, line: 217, column: 40)
!152 = !DILocation(line: 219, column: 16, scope: !151)
!153 = !DILocation(line: 219, column: 15, scope: !151)
!154 = !DILocation(line: 219, column: 20, scope: !151)
!155 = !DILocation(line: 219, column: 12, scope: !151)
!156 = !DILocation(line: 220, column: 9, scope: !151)
!157 = distinct !{!157, !141, !158, !159}
!158 = !DILocation(line: 221, column: 5, scope: !140)
!159 = !{!"llvm.loop.mustprogress"}
!160 = !DILocation(line: 223, column: 4, scope: !140)
!161 = !DILocation(line: 224, column: 11, scope: !162)
!162 = distinct !DILexicalBlock(scope: !131, file: !2, line: 223, column: 11)
!163 = !DILocation(line: 228, column: 9, scope: !164)
!164 = distinct !DILexicalBlock(scope: !118, file: !2, line: 228, column: 8)
!165 = !DILocation(line: 228, column: 8, scope: !164)
!166 = !DILocation(line: 228, column: 13, scope: !164)
!167 = !DILocation(line: 228, column: 8, scope: !118)
!168 = !DILocation(line: 229, column: 8, scope: !169)
!169 = distinct !DILexicalBlock(scope: !164, file: !2, line: 228, column: 21)
!170 = !DILocation(line: 230, column: 15, scope: !169)
!171 = !DILocation(line: 231, column: 5, scope: !169)
!172 = !DILocation(line: 231, column: 20, scope: !169)
!173 = !DILocation(line: 231, column: 19, scope: !169)
!174 = !DILocation(line: 231, column: 16, scope: !169)
!175 = !DILocation(line: 231, column: 24, scope: !169)
!176 = !DILocation(line: 231, column: 28, scope: !169)
!177 = !DILocation(line: 231, column: 27, scope: !169)
!178 = !DILocation(line: 231, column: 32, scope: !169)
!179 = !DILocation(line: 0, scope: !169)
!180 = !DILocation(line: 232, column: 16, scope: !181)
!181 = distinct !DILexicalBlock(scope: !169, file: !2, line: 231, column: 40)
!182 = !DILocation(line: 233, column: 20, scope: !181)
!183 = !DILocation(line: 233, column: 19, scope: !181)
!184 = !DILocation(line: 233, column: 24, scope: !181)
!185 = !DILocation(line: 233, column: 16, scope: !181)
!186 = !DILocation(line: 234, column: 9, scope: !181)
!187 = distinct !{!187, !171, !188, !159}
!188 = !DILocation(line: 235, column: 5, scope: !169)
!189 = !DILocation(line: 237, column: 4, scope: !169)
!190 = !DILocation(line: 238, column: 15, scope: !191)
!191 = distinct !DILexicalBlock(scope: !164, file: !2, line: 237, column: 11)
!192 = !DILocation(line: 242, column: 13, scope: !118)
!193 = !DILocation(line: 242, column: 12, scope: !118)
!194 = !DILocation(line: 242, column: 4, scope: !118)
!195 = !DILocation(line: 244, column: 14, scope: !196)
!196 = distinct !DILexicalBlock(scope: !118, file: !2, line: 242, column: 18)
!197 = !DILocation(line: 245, column: 8, scope: !196)
!198 = !DILocation(line: 246, column: 5, scope: !196)
!199 = !DILocation(line: 249, column: 14, scope: !196)
!200 = !DILocation(line: 250, column: 8, scope: !196)
!201 = !DILocation(line: 251, column: 10, scope: !202)
!202 = distinct !DILexicalBlock(scope: !196, file: !2, line: 251, column: 9)
!203 = !DILocation(line: 251, column: 9, scope: !202)
!204 = !DILocation(line: 251, column: 14, scope: !202)
!205 = !DILocation(line: 251, column: 9, scope: !196)
!206 = !DILocation(line: 252, column: 15, scope: !207)
!207 = distinct !DILexicalBlock(scope: !202, file: !2, line: 251, column: 22)
!208 = !DILocation(line: 253, column: 9, scope: !207)
!209 = !DILocation(line: 254, column: 5, scope: !207)
!210 = !DILocation(line: 255, column: 5, scope: !196)
!211 = !DILocation(line: 257, column: 14, scope: !196)
!212 = !DILocation(line: 258, column: 5, scope: !196)
!213 = !DILocation(line: 261, column: 13, scope: !118)
!214 = !DILocation(line: 261, column: 12, scope: !118)
!215 = !DILocation(line: 261, column: 4, scope: !118)
!216 = !DILocation(line: 263, column: 14, scope: !217)
!217 = distinct !DILexicalBlock(scope: !118, file: !2, line: 261, column: 18)
!218 = !DILocation(line: 263, column: 20, scope: !217)
!219 = !DILocation(line: 263, column: 5, scope: !217)
!220 = !DILocation(line: 264, column: 5, scope: !217)
!221 = !DILocation(line: 266, column: 14, scope: !217)
!222 = !DILocation(line: 266, column: 20, scope: !217)
!223 = !DILocation(line: 266, column: 34, scope: !217)
!224 = !DILocation(line: 266, column: 27, scope: !217)
!225 = !DILocation(line: 266, column: 5, scope: !217)
!226 = !DILocation(line: 267, column: 5, scope: !217)
!227 = !DILocation(line: 269, column: 9, scope: !228)
!228 = distinct !DILexicalBlock(scope: !217, file: !2, line: 269, column: 9)
!229 = !DILocation(line: 269, column: 18, scope: !228)
!230 = !DILocation(line: 269, column: 9, scope: !217)
!231 = !DILocation(line: 270, column: 12, scope: !232)
!232 = distinct !DILexicalBlock(scope: !228, file: !2, line: 269, column: 26)
!233 = !DILocation(line: 270, column: 10, scope: !232)
!234 = !DILocation(line: 271, column: 5, scope: !232)
!235 = !DILocation(line: 271, column: 16, scope: !236)
!236 = distinct !DILexicalBlock(scope: !228, file: !2, line: 271, column: 16)
!237 = !DILocation(line: 271, column: 25, scope: !236)
!238 = !DILocation(line: 271, column: 16, scope: !228)
!239 = !DILocation(line: 272, column: 12, scope: !240)
!240 = distinct !DILexicalBlock(scope: !236, file: !2, line: 271, column: 33)
!241 = !DILocation(line: 272, column: 10, scope: !240)
!242 = !DILocation(line: 273, column: 5, scope: !240)
!243 = !DILocation(line: 273, column: 16, scope: !244)
!244 = distinct !DILexicalBlock(scope: !236, file: !2, line: 273, column: 16)
!245 = !DILocation(line: 273, column: 25, scope: !244)
!246 = !DILocation(line: 273, column: 16, scope: !236)
!247 = !DILocation(line: 274, column: 29, scope: !248)
!248 = distinct !DILexicalBlock(scope: !244, file: !2, line: 273, column: 33)
!249 = !DILocation(line: 274, column: 12, scope: !248)
!250 = !DILocation(line: 274, column: 10, scope: !248)
!251 = !DILocation(line: 275, column: 5, scope: !248)
!252 = !DILocation(line: 276, column: 12, scope: !253)
!253 = distinct !DILexicalBlock(scope: !244, file: !2, line: 275, column: 12)
!254 = !DILocation(line: 276, column: 10, scope: !253)
!255 = !DILocation(line: 278, column: 28, scope: !217)
!256 = !DILocation(line: 278, column: 34, scope: !217)
!257 = !DILocation(line: 278, column: 41, scope: !217)
!258 = !DILocation(line: 278, column: 47, scope: !217)
!259 = !DILocation(line: 278, column: 54, scope: !217)
!260 = !DILocation(line: 278, column: 68, scope: !217)
!261 = !DILocation(line: 278, column: 5, scope: !217)
!262 = !DILocation(line: 279, column: 5, scope: !217)
!263 = !DILocation(line: 281, column: 9, scope: !264)
!264 = distinct !DILexicalBlock(scope: !217, file: !2, line: 281, column: 9)
!265 = !DILocation(line: 281, column: 18, scope: !264)
!266 = !DILocation(line: 281, column: 9, scope: !217)
!267 = !DILocation(line: 282, column: 12, scope: !268)
!268 = distinct !DILexicalBlock(scope: !264, file: !2, line: 281, column: 26)
!269 = !DILocation(line: 282, column: 10, scope: !268)
!270 = !DILocation(line: 283, column: 5, scope: !268)
!271 = !DILocation(line: 283, column: 16, scope: !272)
!272 = distinct !DILexicalBlock(scope: !264, file: !2, line: 283, column: 16)
!273 = !DILocation(line: 283, column: 25, scope: !272)
!274 = !DILocation(line: 283, column: 16, scope: !264)
!275 = !DILocation(line: 284, column: 12, scope: !276)
!276 = distinct !DILexicalBlock(scope: !272, file: !2, line: 283, column: 33)
!277 = !DILocation(line: 284, column: 10, scope: !276)
!278 = !DILocation(line: 285, column: 5, scope: !276)
!279 = !DILocation(line: 285, column: 16, scope: !280)
!280 = distinct !DILexicalBlock(scope: !272, file: !2, line: 285, column: 16)
!281 = !DILocation(line: 285, column: 25, scope: !280)
!282 = !DILocation(line: 285, column: 16, scope: !272)
!283 = !DILocation(line: 286, column: 29, scope: !284)
!284 = distinct !DILexicalBlock(scope: !280, file: !2, line: 285, column: 33)
!285 = !DILocation(line: 286, column: 12, scope: !284)
!286 = !DILocation(line: 286, column: 10, scope: !284)
!287 = !DILocation(line: 287, column: 5, scope: !284)
!288 = !DILocation(line: 288, column: 12, scope: !289)
!289 = distinct !DILexicalBlock(scope: !280, file: !2, line: 287, column: 12)
!290 = !DILocation(line: 288, column: 10, scope: !289)
!291 = !DILocation(line: 290, column: 28, scope: !217)
!292 = !DILocation(line: 290, column: 34, scope: !217)
!293 = !DILocation(line: 290, column: 41, scope: !217)
!294 = !DILocation(line: 290, column: 47, scope: !217)
!295 = !DILocation(line: 290, column: 54, scope: !217)
!296 = !DILocation(line: 290, column: 68, scope: !217)
!297 = !DILocation(line: 290, column: 5, scope: !217)
!298 = !DILocation(line: 291, column: 5, scope: !217)
!299 = !DILocation(line: 294, column: 9, scope: !300)
!300 = distinct !DILexicalBlock(scope: !217, file: !2, line: 294, column: 9)
!301 = !DILocation(line: 294, column: 18, scope: !300)
!302 = !DILocation(line: 294, column: 9, scope: !217)
!303 = !DILocation(line: 295, column: 12, scope: !304)
!304 = distinct !DILexicalBlock(scope: !300, file: !2, line: 294, column: 26)
!305 = !DILocation(line: 295, column: 10, scope: !304)
!306 = !DILocation(line: 296, column: 5, scope: !304)
!307 = !DILocation(line: 296, column: 16, scope: !308)
!308 = distinct !DILexicalBlock(scope: !300, file: !2, line: 296, column: 16)
!309 = !DILocation(line: 296, column: 25, scope: !308)
!310 = !DILocation(line: 296, column: 16, scope: !300)
!311 = !DILocation(line: 297, column: 12, scope: !312)
!312 = distinct !DILexicalBlock(scope: !308, file: !2, line: 296, column: 33)
!313 = !DILocation(line: 297, column: 10, scope: !312)
!314 = !DILocation(line: 298, column: 5, scope: !312)
!315 = !DILocation(line: 298, column: 16, scope: !316)
!316 = distinct !DILexicalBlock(scope: !308, file: !2, line: 298, column: 16)
!317 = !DILocation(line: 298, column: 25, scope: !316)
!318 = !DILocation(line: 298, column: 16, scope: !308)
!319 = !DILocation(line: 299, column: 29, scope: !320)
!320 = distinct !DILexicalBlock(scope: !316, file: !2, line: 298, column: 33)
!321 = !DILocation(line: 299, column: 12, scope: !320)
!322 = !DILocation(line: 299, column: 10, scope: !320)
!323 = !DILocation(line: 300, column: 5, scope: !320)
!324 = !DILocation(line: 301, column: 12, scope: !325)
!325 = distinct !DILexicalBlock(scope: !316, file: !2, line: 300, column: 12)
!326 = !DILocation(line: 301, column: 10, scope: !325)
!327 = !DILocation(line: 303, column: 28, scope: !217)
!328 = !DILocation(line: 303, column: 34, scope: !217)
!329 = !DILocation(line: 303, column: 41, scope: !217)
!330 = !DILocation(line: 303, column: 47, scope: !217)
!331 = !DILocation(line: 303, column: 54, scope: !217)
!332 = !DILocation(line: 303, column: 68, scope: !217)
!333 = !DILocation(line: 303, column: 78, scope: !217)
!334 = !DILocation(line: 303, column: 77, scope: !217)
!335 = !DILocation(line: 303, column: 82, scope: !217)
!336 = !DILocation(line: 303, column: 5, scope: !217)
!337 = !DILocation(line: 304, column: 5, scope: !217)
!338 = !DILocation(line: 307, column: 9, scope: !339)
!339 = distinct !DILexicalBlock(scope: !217, file: !2, line: 307, column: 9)
!340 = !DILocation(line: 307, column: 18, scope: !339)
!341 = !DILocation(line: 307, column: 9, scope: !217)
!342 = !DILocation(line: 308, column: 12, scope: !343)
!343 = distinct !DILexicalBlock(scope: !339, file: !2, line: 307, column: 26)
!344 = !DILocation(line: 308, column: 10, scope: !343)
!345 = !DILocation(line: 309, column: 5, scope: !343)
!346 = !DILocation(line: 309, column: 16, scope: !347)
!347 = distinct !DILexicalBlock(scope: !339, file: !2, line: 309, column: 16)
!348 = !DILocation(line: 309, column: 25, scope: !347)
!349 = !DILocation(line: 309, column: 16, scope: !339)
!350 = !DILocation(line: 310, column: 12, scope: !351)
!351 = distinct !DILexicalBlock(scope: !347, file: !2, line: 309, column: 33)
!352 = !DILocation(line: 310, column: 10, scope: !351)
!353 = !DILocation(line: 311, column: 5, scope: !351)
!354 = !DILocation(line: 311, column: 16, scope: !355)
!355 = distinct !DILexicalBlock(scope: !347, file: !2, line: 311, column: 16)
!356 = !DILocation(line: 311, column: 25, scope: !355)
!357 = !DILocation(line: 311, column: 16, scope: !347)
!358 = !DILocation(line: 312, column: 24, scope: !359)
!359 = distinct !DILexicalBlock(scope: !355, file: !2, line: 311, column: 33)
!360 = !DILocation(line: 312, column: 12, scope: !359)
!361 = !DILocation(line: 312, column: 10, scope: !359)
!362 = !DILocation(line: 313, column: 5, scope: !359)
!363 = !DILocation(line: 314, column: 12, scope: !364)
!364 = distinct !DILexicalBlock(scope: !355, file: !2, line: 313, column: 12)
!365 = !DILocation(line: 314, column: 10, scope: !364)
!366 = !DILocation(line: 316, column: 28, scope: !217)
!367 = !DILocation(line: 316, column: 34, scope: !217)
!368 = !DILocation(line: 316, column: 41, scope: !217)
!369 = !DILocation(line: 316, column: 47, scope: !217)
!370 = !DILocation(line: 316, column: 54, scope: !217)
!371 = !DILocation(line: 316, column: 68, scope: !217)
!372 = !DILocation(line: 316, column: 5, scope: !217)
!373 = !DILocation(line: 317, column: 5, scope: !217)
!374 = !DILocation(line: 319, column: 9, scope: !217)
!375 = !DILocation(line: 319, column: 7, scope: !217)
!376 = !DILocation(line: 320, column: 28, scope: !217)
!377 = !DILocation(line: 320, column: 34, scope: !217)
!378 = !DILocation(line: 320, column: 46, scope: !217)
!379 = !DILocation(line: 320, column: 90, scope: !217)
!380 = !DILocation(line: 320, column: 74, scope: !217)
!381 = !DILocation(line: 320, column: 5, scope: !217)
!382 = !DILocation(line: 321, column: 5, scope: !217)
!383 = !DILocation(line: 323, column: 9, scope: !217)
!384 = !DILocation(line: 323, column: 7, scope: !217)
!385 = !DILocation(line: 324, column: 27, scope: !217)
!386 = !DILocation(line: 324, column: 33, scope: !217)
!387 = !DILocation(line: 324, column: 40, scope: !217)
!388 = !DILocation(line: 324, column: 46, scope: !217)
!389 = !DILocation(line: 324, column: 53, scope: !217)
!390 = !DILocation(line: 324, column: 5, scope: !217)
!391 = !DILocation(line: 325, column: 5, scope: !217)
!392 = !DILocation(line: 327, column: 14, scope: !217)
!393 = !DILocation(line: 327, column: 20, scope: !217)
!394 = !DILocation(line: 327, column: 5, scope: !217)
!395 = !DILocation(line: 328, column: 14, scope: !217)
!396 = !DILocation(line: 328, column: 20, scope: !217)
!397 = !DILocation(line: 328, column: 28, scope: !217)
!398 = !DILocation(line: 328, column: 27, scope: !217)
!399 = !DILocation(line: 328, column: 5, scope: !217)
!400 = !DILocation(line: 329, column: 5, scope: !217)
!401 = !DILocation(line: 331, column: 11, scope: !118)
!402 = !DILocation(line: 333, column: 2, scope: !106)
!403 = !DILocation(line: 192, column: 27, scope: !99)
!404 = !DILocation(line: 192, column: 2, scope: !99)
!405 = distinct !{!405, !103, !406, !159}
!406 = !DILocation(line: 333, column: 2, scope: !100)
!407 = !DILocation(line: 335, column: 2, scope: !69)
!408 = distinct !DISubprogram(name: "sout", scope: !2, file: !2, line: 339, type: !73, scopeLine: 339, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!409 = !DILocalVariable(name: "state", arg: 1, scope: !408, file: !2, line: 339, type: !23)
!410 = !DILocation(line: 339, column: 24, scope: !408)
!411 = !DILocalVariable(name: "c", arg: 2, scope: !408, file: !2, line: 339, type: !4)
!412 = !DILocation(line: 339, column: 36, scope: !408)
!413 = !DILocation(line: 340, column: 2, scope: !408)
!414 = !DILocation(line: 341, column: 1, scope: !408)
!415 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 355, type: !416, scopeLine: 356, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !21, retainedNodes: !34)
!416 = !DISubroutineType(types: !417)
!417 = !{!20, !20, !418}
!418 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !17, size: 64)
!419 = !DILocalVariable(name: "argc", arg: 1, scope: !415, file: !2, line: 355, type: !20)
!420 = !DILocation(line: 355, column: 15, scope: !415)
!421 = !DILocalVariable(name: "argv", arg: 2, scope: !415, file: !2, line: 355, type: !418)
!422 = !DILocation(line: 355, column: 27, scope: !415)
!423 = !DILocation(line: 357, column: 2, scope: !415)
!424 = !DILocation(line: 358, column: 2, scope: !415)
!425 = distinct !DISubprogram(name: "put_char", scope: !2, file: !2, line: 54, type: !426, scopeLine: 54, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!426 = !DISubroutineType(types: !427)
!427 = !{null, !72, !23, !4}
!428 = !DILocalVariable(name: "out", arg: 1, scope: !425, file: !2, line: 54, type: !72)
!429 = !DILocation(line: 54, column: 29, scope: !425)
!430 = !DILocalVariable(name: "state", arg: 2, scope: !425, file: !2, line: 54, type: !23)
!431 = !DILocation(line: 54, column: 62, scope: !425)
!432 = !DILocalVariable(name: "c", arg: 3, scope: !425, file: !2, line: 54, type: !4)
!433 = !DILocation(line: 54, column: 74, scope: !425)
!434 = !DILocation(line: 55, column: 4, scope: !425)
!435 = !DILocation(line: 55, column: 9, scope: !425)
!436 = !DILocation(line: 55, column: 16, scope: !425)
!437 = !DILocation(line: 55, column: 2, scope: !425)
!438 = !DILocation(line: 56, column: 1, scope: !425)
!439 = distinct !DISubprogram(name: "print_formated_integer", scope: !2, file: !2, line: 58, type: !440, scopeLine: 69, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!440 = !DISubroutineType(types: !441)
!441 = !{null, !72, !23, !4, !442, !442, !20, !93, !20, !20}
!442 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !443, line: 18, baseType: !26)
!443 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!444 = !DILocalVariable(name: "out", arg: 1, scope: !439, file: !2, line: 59, type: !72)
!445 = !DILocation(line: 59, column: 9, scope: !439)
!446 = !DILocalVariable(name: "state", arg: 2, scope: !439, file: !2, line: 60, type: !23)
!447 = !DILocation(line: 60, column: 8, scope: !439)
!448 = !DILocalVariable(name: "flag", arg: 3, scope: !439, file: !2, line: 61, type: !4)
!449 = !DILocation(line: 61, column: 7, scope: !439)
!450 = !DILocalVariable(name: "width", arg: 4, scope: !439, file: !2, line: 62, type: !442)
!451 = !DILocation(line: 62, column: 9, scope: !439)
!452 = !DILocalVariable(name: "precision", arg: 5, scope: !439, file: !2, line: 63, type: !442)
!453 = !DILocation(line: 63, column: 9, scope: !439)
!454 = !DILocalVariable(name: "sign", arg: 6, scope: !439, file: !2, line: 64, type: !20)
!455 = !DILocation(line: 64, column: 6, scope: !439)
!456 = !DILocalVariable(name: "val", arg: 7, scope: !439, file: !2, line: 65, type: !93)
!457 = !DILocation(line: 65, column: 12, scope: !439)
!458 = !DILocalVariable(name: "base", arg: 8, scope: !439, file: !2, line: 66, type: !20)
!459 = !DILocation(line: 66, column: 6, scope: !439)
!460 = !DILocalVariable(name: "uppercasedigits", arg: 9, scope: !439, file: !2, line: 67, type: !20)
!461 = !DILocation(line: 67, column: 6, scope: !439)
!462 = !DILocalVariable(name: "extra", scope: !439, file: !2, line: 70, type: !4)
!463 = !DILocation(line: 70, column: 7, scope: !439)
!464 = !DILocalVariable(name: "buf", scope: !439, file: !2, line: 71, type: !465)
!465 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 520, elements: !466)
!466 = !{!467}
!467 = !DISubrange(count: 65)
!468 = !DILocation(line: 71, column: 7, scope: !439)
!469 = !DILocalVariable(name: "i", scope: !439, file: !2, line: 72, type: !442)
!470 = !DILocation(line: 72, column: 9, scope: !439)
!471 = !DILocation(line: 74, column: 9, scope: !439)
!472 = !DILocation(line: 77, column: 6, scope: !473)
!473 = distinct !DILexicalBlock(scope: !439, file: !2, line: 77, column: 6)
!474 = !DILocation(line: 77, column: 6, scope: !439)
!475 = !DILocation(line: 78, column: 7, scope: !476)
!476 = distinct !DILexicalBlock(scope: !477, file: !2, line: 78, column: 7)
!477 = distinct !DILexicalBlock(scope: !473, file: !2, line: 77, column: 12)
!478 = !DILocation(line: 78, column: 11, scope: !476)
!479 = !DILocation(line: 78, column: 7, scope: !477)
!480 = !DILocation(line: 79, column: 10, scope: !481)
!481 = distinct !DILexicalBlock(scope: !476, file: !2, line: 78, column: 16)
!482 = !DILocation(line: 80, column: 11, scope: !481)
!483 = !DILocation(line: 80, column: 10, scope: !481)
!484 = !DILocation(line: 80, column: 8, scope: !481)
!485 = !DILocation(line: 81, column: 8, scope: !486)
!486 = distinct !DILexicalBlock(scope: !481, file: !2, line: 81, column: 8)
!487 = !DILocation(line: 81, column: 14, scope: !486)
!488 = !DILocation(line: 81, column: 8, scope: !481)
!489 = !DILocation(line: 82, column: 10, scope: !490)
!490 = distinct !DILexicalBlock(scope: !486, file: !2, line: 81, column: 19)
!491 = !DILocation(line: 83, column: 4, scope: !490)
!492 = !DILocation(line: 84, column: 3, scope: !481)
!493 = !DILocation(line: 84, column: 14, scope: !494)
!494 = distinct !DILexicalBlock(scope: !476, file: !2, line: 84, column: 14)
!495 = !DILocation(line: 84, column: 19, scope: !494)
!496 = !DILocation(line: 84, column: 14, scope: !476)
!497 = !DILocation(line: 85, column: 10, scope: !498)
!498 = distinct !DILexicalBlock(scope: !494, file: !2, line: 84, column: 27)
!499 = !DILocation(line: 86, column: 8, scope: !500)
!500 = distinct !DILexicalBlock(scope: !498, file: !2, line: 86, column: 8)
!501 = !DILocation(line: 86, column: 14, scope: !500)
!502 = !DILocation(line: 86, column: 8, scope: !498)
!503 = !DILocation(line: 87, column: 10, scope: !504)
!504 = distinct !DILexicalBlock(scope: !500, file: !2, line: 86, column: 19)
!505 = !DILocation(line: 88, column: 4, scope: !504)
!506 = !DILocation(line: 89, column: 3, scope: !498)
!507 = !DILocation(line: 89, column: 14, scope: !508)
!508 = distinct !DILexicalBlock(scope: !494, file: !2, line: 89, column: 14)
!509 = !DILocation(line: 89, column: 19, scope: !508)
!510 = !DILocation(line: 89, column: 14, scope: !494)
!511 = !DILocation(line: 90, column: 10, scope: !512)
!512 = distinct !DILexicalBlock(scope: !508, file: !2, line: 89, column: 27)
!513 = !DILocation(line: 91, column: 8, scope: !514)
!514 = distinct !DILexicalBlock(scope: !512, file: !2, line: 91, column: 8)
!515 = !DILocation(line: 91, column: 14, scope: !514)
!516 = !DILocation(line: 91, column: 8, scope: !512)
!517 = !DILocation(line: 92, column: 10, scope: !518)
!518 = distinct !DILexicalBlock(scope: !514, file: !2, line: 91, column: 19)
!519 = !DILocation(line: 93, column: 4, scope: !518)
!520 = !DILocation(line: 94, column: 3, scope: !512)
!521 = !DILocation(line: 95, column: 10, scope: !522)
!522 = distinct !DILexicalBlock(scope: !508, file: !2, line: 94, column: 10)
!523 = !DILocation(line: 97, column: 2, scope: !477)
!524 = !DILocation(line: 98, column: 9, scope: !525)
!525 = distinct !DILexicalBlock(scope: !473, file: !2, line: 97, column: 9)
!526 = !DILocation(line: 102, column: 6, scope: !527)
!527 = distinct !DILexicalBlock(scope: !439, file: !2, line: 102, column: 6)
!528 = !DILocation(line: 102, column: 10, scope: !527)
!529 = !DILocation(line: 102, column: 6, scope: !439)
!530 = !DILocation(line: 103, column: 10, scope: !531)
!531 = distinct !DILexicalBlock(scope: !527, file: !2, line: 102, column: 16)
!532 = !DILocation(line: 103, column: 3, scope: !531)
!533 = !DILocation(line: 104, column: 2, scope: !531)
!534 = !DILocation(line: 105, column: 17, scope: !535)
!535 = distinct !DILexicalBlock(scope: !527, file: !2, line: 104, column: 9)
!536 = !DILocation(line: 105, column: 43, scope: !535)
!537 = !DILocation(line: 105, column: 63, scope: !535)
!538 = !DILocation(line: 105, column: 69, scope: !535)
!539 = !DILocation(line: 105, column: 3, scope: !535)
!540 = !DILocation(line: 109, column: 6, scope: !541)
!541 = distinct !DILexicalBlock(scope: !439, file: !2, line: 109, column: 6)
!542 = !DILocation(line: 109, column: 25, scope: !541)
!543 = !DILocation(line: 109, column: 18, scope: !541)
!544 = !DILocation(line: 109, column: 16, scope: !541)
!545 = !DILocation(line: 109, column: 6, scope: !439)
!546 = !DILocation(line: 110, column: 22, scope: !547)
!547 = distinct !DILexicalBlock(scope: !541, file: !2, line: 109, column: 31)
!548 = !DILocation(line: 110, column: 15, scope: !547)
!549 = !DILocation(line: 110, column: 13, scope: !547)
!550 = !DILocation(line: 111, column: 2, scope: !547)
!551 = !DILocation(line: 112, column: 6, scope: !552)
!552 = distinct !DILexicalBlock(scope: !439, file: !2, line: 112, column: 6)
!553 = !DILocation(line: 112, column: 14, scope: !552)
!554 = !DILocation(line: 112, column: 12, scope: !552)
!555 = !DILocation(line: 112, column: 6, scope: !439)
!556 = !DILocation(line: 113, column: 11, scope: !557)
!557 = distinct !DILexicalBlock(scope: !552, file: !2, line: 112, column: 25)
!558 = !DILocation(line: 113, column: 9, scope: !557)
!559 = !DILocation(line: 114, column: 2, scope: !557)
!560 = !DILocation(line: 116, column: 6, scope: !561)
!561 = distinct !DILexicalBlock(scope: !439, file: !2, line: 116, column: 6)
!562 = !DILocation(line: 116, column: 11, scope: !561)
!563 = !DILocation(line: 116, column: 6, scope: !439)
!564 = !DILocation(line: 117, column: 7, scope: !565)
!565 = distinct !DILexicalBlock(scope: !566, file: !2, line: 117, column: 7)
!566 = distinct !DILexicalBlock(scope: !561, file: !2, line: 116, column: 19)
!567 = !DILocation(line: 117, column: 12, scope: !565)
!568 = !DILocation(line: 117, column: 7, scope: !566)
!569 = !DILocation(line: 119, column: 11, scope: !570)
!570 = distinct !DILexicalBlock(scope: !571, file: !2, line: 119, column: 4)
!571 = distinct !DILexicalBlock(scope: !565, file: !2, line: 117, column: 20)
!572 = !DILocation(line: 119, column: 9, scope: !570)
!573 = !DILocation(line: 119, column: 16, scope: !574)
!574 = distinct !DILexicalBlock(scope: !570, file: !2, line: 119, column: 4)
!575 = !DILocation(line: 119, column: 20, scope: !574)
!576 = !DILocation(line: 119, column: 28, scope: !574)
!577 = !DILocation(line: 119, column: 26, scope: !574)
!578 = !DILocation(line: 119, column: 18, scope: !574)
!579 = !DILocation(line: 119, column: 4, scope: !570)
!580 = !DILocation(line: 120, column: 14, scope: !581)
!581 = distinct !DILexicalBlock(scope: !574, file: !2, line: 119, column: 44)
!582 = !DILocation(line: 120, column: 19, scope: !581)
!583 = !DILocation(line: 120, column: 5, scope: !581)
!584 = !DILocation(line: 121, column: 4, scope: !581)
!585 = !DILocation(line: 119, column: 40, scope: !574)
!586 = !DILocation(line: 119, column: 4, scope: !574)
!587 = distinct !{!587, !579, !588, !159}
!588 = !DILocation(line: 121, column: 4, scope: !570)
!589 = !DILocation(line: 122, column: 8, scope: !590)
!590 = distinct !DILexicalBlock(scope: !571, file: !2, line: 122, column: 8)
!591 = !DILocation(line: 122, column: 8, scope: !571)
!592 = !DILocation(line: 124, column: 14, scope: !593)
!593 = distinct !DILexicalBlock(scope: !590, file: !2, line: 122, column: 15)
!594 = !DILocation(line: 124, column: 19, scope: !593)
!595 = !DILocation(line: 124, column: 26, scope: !593)
!596 = !DILocation(line: 124, column: 5, scope: !593)
!597 = !DILocation(line: 125, column: 4, scope: !593)
!598 = !DILocation(line: 126, column: 3, scope: !571)
!599 = !DILocation(line: 127, column: 8, scope: !600)
!600 = distinct !DILexicalBlock(scope: !601, file: !2, line: 127, column: 8)
!601 = distinct !DILexicalBlock(scope: !565, file: !2, line: 126, column: 10)
!602 = !DILocation(line: 127, column: 8, scope: !601)
!603 = !DILocation(line: 129, column: 14, scope: !604)
!604 = distinct !DILexicalBlock(scope: !600, file: !2, line: 127, column: 15)
!605 = !DILocation(line: 129, column: 19, scope: !604)
!606 = !DILocation(line: 129, column: 26, scope: !604)
!607 = !DILocation(line: 129, column: 5, scope: !604)
!608 = !DILocation(line: 130, column: 4, scope: !604)
!609 = !DILocation(line: 132, column: 11, scope: !610)
!610 = distinct !DILexicalBlock(scope: !601, file: !2, line: 132, column: 4)
!611 = !DILocation(line: 132, column: 9, scope: !610)
!612 = !DILocation(line: 132, column: 16, scope: !613)
!613 = distinct !DILexicalBlock(scope: !610, file: !2, line: 132, column: 4)
!614 = !DILocation(line: 132, column: 20, scope: !613)
!615 = !DILocation(line: 132, column: 28, scope: !613)
!616 = !DILocation(line: 132, column: 26, scope: !613)
!617 = !DILocation(line: 132, column: 18, scope: !613)
!618 = !DILocation(line: 132, column: 4, scope: !610)
!619 = !DILocation(line: 133, column: 14, scope: !620)
!620 = distinct !DILexicalBlock(scope: !613, file: !2, line: 132, column: 44)
!621 = !DILocation(line: 133, column: 19, scope: !620)
!622 = !DILocation(line: 133, column: 5, scope: !620)
!623 = !DILocation(line: 134, column: 4, scope: !620)
!624 = !DILocation(line: 132, column: 40, scope: !613)
!625 = !DILocation(line: 132, column: 4, scope: !613)
!626 = distinct !{!626, !618, !627, !159}
!627 = !DILocation(line: 134, column: 4, scope: !610)
!628 = !DILocation(line: 136, column: 2, scope: !566)
!629 = !DILocation(line: 138, column: 9, scope: !630)
!630 = distinct !DILexicalBlock(scope: !439, file: !2, line: 138, column: 2)
!631 = !DILocation(line: 138, column: 7, scope: !630)
!632 = !DILocation(line: 138, column: 14, scope: !633)
!633 = distinct !DILexicalBlock(scope: !630, file: !2, line: 138, column: 2)
!634 = !DILocation(line: 138, column: 18, scope: !633)
!635 = !DILocation(line: 138, column: 37, scope: !633)
!636 = !DILocation(line: 138, column: 30, scope: !633)
!637 = !DILocation(line: 138, column: 28, scope: !633)
!638 = !DILocation(line: 138, column: 16, scope: !633)
!639 = !DILocation(line: 138, column: 2, scope: !630)
!640 = !DILocation(line: 139, column: 7, scope: !641)
!641 = distinct !DILexicalBlock(scope: !642, file: !2, line: 139, column: 7)
!642 = distinct !DILexicalBlock(scope: !633, file: !2, line: 138, column: 48)
!643 = !DILocation(line: 139, column: 12, scope: !641)
!644 = !DILocation(line: 139, column: 7, scope: !642)
!645 = !DILocation(line: 140, column: 13, scope: !646)
!646 = distinct !DILexicalBlock(scope: !641, file: !2, line: 139, column: 20)
!647 = !DILocation(line: 140, column: 18, scope: !646)
!648 = !DILocation(line: 140, column: 4, scope: !646)
!649 = !DILocation(line: 141, column: 3, scope: !646)
!650 = !DILocation(line: 142, column: 13, scope: !651)
!651 = distinct !DILexicalBlock(scope: !641, file: !2, line: 141, column: 10)
!652 = !DILocation(line: 142, column: 18, scope: !651)
!653 = !DILocation(line: 142, column: 4, scope: !651)
!654 = !DILocation(line: 144, column: 2, scope: !642)
!655 = !DILocation(line: 138, column: 44, scope: !633)
!656 = !DILocation(line: 138, column: 2, scope: !633)
!657 = distinct !{!657, !639, !658, !159}
!658 = !DILocation(line: 144, column: 2, scope: !630)
!659 = !DILocation(line: 146, column: 9, scope: !660)
!660 = distinct !DILexicalBlock(scope: !439, file: !2, line: 146, column: 2)
!661 = !DILocation(line: 146, column: 7, scope: !660)
!662 = !DILocation(line: 146, column: 14, scope: !663)
!663 = distinct !DILexicalBlock(scope: !660, file: !2, line: 146, column: 2)
!664 = !DILocation(line: 146, column: 25, scope: !663)
!665 = !DILocation(line: 146, column: 18, scope: !663)
!666 = !DILocation(line: 146, column: 16, scope: !663)
!667 = !DILocation(line: 146, column: 2, scope: !660)
!668 = !DILocation(line: 147, column: 12, scope: !669)
!669 = distinct !DILexicalBlock(scope: !663, file: !2, line: 146, column: 36)
!670 = !DILocation(line: 147, column: 17, scope: !669)
!671 = !DILocation(line: 147, column: 28, scope: !669)
!672 = !DILocation(line: 147, column: 24, scope: !669)
!673 = !DILocation(line: 147, column: 3, scope: !669)
!674 = !DILocation(line: 148, column: 2, scope: !669)
!675 = !DILocation(line: 146, column: 32, scope: !663)
!676 = !DILocation(line: 146, column: 2, scope: !663)
!677 = distinct !{!677, !667, !678, !159}
!678 = !DILocation(line: 148, column: 2, scope: !660)
!679 = !DILocation(line: 149, column: 6, scope: !680)
!680 = distinct !DILexicalBlock(scope: !439, file: !2, line: 149, column: 6)
!681 = !DILocation(line: 149, column: 11, scope: !680)
!682 = !DILocation(line: 149, column: 6, scope: !439)
!683 = !DILocation(line: 151, column: 10, scope: !684)
!684 = distinct !DILexicalBlock(scope: !685, file: !2, line: 151, column: 3)
!685 = distinct !DILexicalBlock(scope: !680, file: !2, line: 149, column: 19)
!686 = !DILocation(line: 151, column: 8, scope: !684)
!687 = !DILocation(line: 151, column: 15, scope: !688)
!688 = distinct !DILexicalBlock(scope: !684, file: !2, line: 151, column: 3)
!689 = !DILocation(line: 151, column: 19, scope: !688)
!690 = !DILocation(line: 151, column: 34, scope: !688)
!691 = !DILocation(line: 151, column: 27, scope: !688)
!692 = !DILocation(line: 151, column: 25, scope: !688)
!693 = !DILocation(line: 151, column: 17, scope: !688)
!694 = !DILocation(line: 151, column: 3, scope: !684)
!695 = !DILocation(line: 152, column: 13, scope: !696)
!696 = distinct !DILexicalBlock(scope: !688, file: !2, line: 151, column: 45)
!697 = !DILocation(line: 152, column: 18, scope: !696)
!698 = !DILocation(line: 152, column: 4, scope: !696)
!699 = !DILocation(line: 153, column: 3, scope: !696)
!700 = !DILocation(line: 151, column: 41, scope: !688)
!701 = !DILocation(line: 151, column: 3, scope: !688)
!702 = distinct !{!702, !694, !703, !159}
!703 = !DILocation(line: 153, column: 3, scope: !684)
!704 = !DILocation(line: 154, column: 2, scope: !685)
!705 = !DILocation(line: 155, column: 1, scope: !439)
!706 = distinct !DISubprogram(name: "print_formated_string", scope: !2, file: !2, line: 158, type: !707, scopeLine: 159, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!707 = !DISubroutineType(types: !708)
!708 = !{null, !72, !23, !4, !20, !46}
!709 = !DILocalVariable(name: "out", arg: 1, scope: !706, file: !2, line: 158, type: !72)
!710 = !DILocation(line: 158, column: 30, scope: !706)
!711 = !DILocalVariable(name: "state", arg: 2, scope: !706, file: !2, line: 158, type: !23)
!712 = !DILocation(line: 158, column: 63, scope: !706)
!713 = !DILocalVariable(name: "flag", arg: 3, scope: !706, file: !2, line: 158, type: !4)
!714 = !DILocation(line: 158, column: 75, scope: !706)
!715 = !DILocalVariable(name: "width", arg: 4, scope: !706, file: !2, line: 158, type: !20)
!716 = !DILocation(line: 158, column: 85, scope: !706)
!717 = !DILocalVariable(name: "p", arg: 5, scope: !706, file: !2, line: 158, type: !46)
!718 = !DILocation(line: 158, column: 104, scope: !706)
!719 = !DILocalVariable(name: "pad", scope: !706, file: !2, line: 160, type: !20)
!720 = !DILocation(line: 160, column: 6, scope: !706)
!721 = !DILocation(line: 160, column: 12, scope: !706)
!722 = !DILocation(line: 160, column: 27, scope: !706)
!723 = !DILocation(line: 160, column: 20, scope: !706)
!724 = !DILocation(line: 160, column: 18, scope: !706)
!725 = !DILocation(line: 161, column: 6, scope: !726)
!726 = distinct !DILexicalBlock(scope: !706, file: !2, line: 161, column: 6)
!727 = !DILocation(line: 161, column: 10, scope: !726)
!728 = !DILocation(line: 161, column: 6, scope: !706)
!729 = !DILocation(line: 162, column: 7, scope: !730)
!730 = distinct !DILexicalBlock(scope: !726, file: !2, line: 161, column: 15)
!731 = !DILocation(line: 163, column: 2, scope: !730)
!732 = !DILocation(line: 165, column: 6, scope: !733)
!733 = distinct !DILexicalBlock(scope: !706, file: !2, line: 165, column: 6)
!734 = !DILocation(line: 165, column: 11, scope: !733)
!735 = !DILocation(line: 165, column: 18, scope: !733)
!736 = !DILocation(line: 165, column: 21, scope: !733)
!737 = !DILocation(line: 165, column: 26, scope: !733)
!738 = !DILocation(line: 165, column: 6, scope: !706)
!739 = !DILocalVariable(name: "i", scope: !740, file: !2, line: 166, type: !20)
!740 = distinct !DILexicalBlock(scope: !741, file: !2, line: 166, column: 3)
!741 = distinct !DILexicalBlock(scope: !733, file: !2, line: 165, column: 35)
!742 = !DILocation(line: 166, column: 12, scope: !740)
!743 = !DILocation(line: 166, column: 8, scope: !740)
!744 = !DILocation(line: 166, column: 19, scope: !745)
!745 = distinct !DILexicalBlock(scope: !740, file: !2, line: 166, column: 3)
!746 = !DILocation(line: 166, column: 23, scope: !745)
!747 = !DILocation(line: 166, column: 21, scope: !745)
!748 = !DILocation(line: 166, column: 3, scope: !740)
!749 = !DILocation(line: 167, column: 13, scope: !750)
!750 = distinct !DILexicalBlock(scope: !745, file: !2, line: 166, column: 33)
!751 = !DILocation(line: 167, column: 18, scope: !750)
!752 = !DILocation(line: 167, column: 4, scope: !750)
!753 = !DILocation(line: 168, column: 3, scope: !750)
!754 = !DILocation(line: 166, column: 29, scope: !745)
!755 = !DILocation(line: 166, column: 3, scope: !745)
!756 = distinct !{!756, !748, !757, !159}
!757 = !DILocation(line: 168, column: 3, scope: !740)
!758 = !DILocation(line: 169, column: 2, scope: !741)
!759 = !DILocation(line: 171, column: 2, scope: !706)
!760 = !DILocation(line: 171, column: 11, scope: !761)
!761 = distinct !DILexicalBlock(scope: !762, file: !2, line: 171, column: 2)
!762 = distinct !DILexicalBlock(scope: !706, file: !2, line: 171, column: 2)
!763 = !DILocation(line: 171, column: 10, scope: !761)
!764 = !DILocation(line: 171, column: 13, scope: !761)
!765 = !DILocation(line: 171, column: 2, scope: !762)
!766 = !DILocation(line: 172, column: 12, scope: !767)
!767 = distinct !DILexicalBlock(scope: !761, file: !2, line: 171, column: 27)
!768 = !DILocation(line: 172, column: 17, scope: !767)
!769 = !DILocation(line: 172, column: 25, scope: !767)
!770 = !DILocation(line: 172, column: 24, scope: !767)
!771 = !DILocation(line: 172, column: 3, scope: !767)
!772 = !DILocation(line: 173, column: 2, scope: !767)
!773 = !DILocation(line: 171, column: 23, scope: !761)
!774 = !DILocation(line: 171, column: 2, scope: !761)
!775 = distinct !{!775, !765, !776, !159}
!776 = !DILocation(line: 173, column: 2, scope: !762)
!777 = !DILocation(line: 175, column: 6, scope: !778)
!778 = distinct !DILexicalBlock(scope: !706, file: !2, line: 175, column: 6)
!779 = !DILocation(line: 175, column: 11, scope: !778)
!780 = !DILocation(line: 175, column: 6, scope: !706)
!781 = !DILocalVariable(name: "i", scope: !782, file: !2, line: 176, type: !20)
!782 = distinct !DILexicalBlock(scope: !783, file: !2, line: 176, column: 3)
!783 = distinct !DILexicalBlock(scope: !778, file: !2, line: 175, column: 19)
!784 = !DILocation(line: 176, column: 12, scope: !782)
!785 = !DILocation(line: 176, column: 8, scope: !782)
!786 = !DILocation(line: 176, column: 19, scope: !787)
!787 = distinct !DILexicalBlock(scope: !782, file: !2, line: 176, column: 3)
!788 = !DILocation(line: 176, column: 23, scope: !787)
!789 = !DILocation(line: 176, column: 21, scope: !787)
!790 = !DILocation(line: 176, column: 3, scope: !782)
!791 = !DILocation(line: 177, column: 13, scope: !792)
!792 = distinct !DILexicalBlock(scope: !787, file: !2, line: 176, column: 33)
!793 = !DILocation(line: 177, column: 18, scope: !792)
!794 = !DILocation(line: 177, column: 4, scope: !792)
!795 = !DILocation(line: 178, column: 3, scope: !792)
!796 = !DILocation(line: 176, column: 29, scope: !787)
!797 = !DILocation(line: 176, column: 3, scope: !787)
!798 = distinct !{!798, !790, !799, !159}
!799 = !DILocation(line: 178, column: 3, scope: !782)
!800 = !DILocation(line: 179, column: 2, scope: !783)
!801 = !DILocation(line: 180, column: 1, scope: !706)
!802 = distinct !DISubprogram(name: "strcpy", scope: !2, file: !2, line: 24, type: !803, scopeLine: 24, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!803 = !DISubroutineType(types: !804)
!804 = !{!17, !805, !806}
!805 = !DIDerivedType(tag: DW_TAG_restrict_type, baseType: !17)
!806 = !DIDerivedType(tag: DW_TAG_restrict_type, baseType: !46)
!807 = !DILocalVariable(name: "dst", arg: 1, scope: !802, file: !2, line: 24, type: !805)
!808 = !DILocation(line: 24, column: 36, scope: !802)
!809 = !DILocalVariable(name: "src", arg: 2, scope: !802, file: !2, line: 24, type: !806)
!810 = !DILocation(line: 24, column: 62, scope: !802)
!811 = !DILocalVariable(name: "ret", scope: !802, file: !2, line: 25, type: !17)
!812 = !DILocation(line: 25, column: 8, scope: !802)
!813 = !DILocation(line: 25, column: 14, scope: !802)
!814 = !DILocation(line: 27, column: 2, scope: !802)
!815 = !DILocation(line: 28, column: 11, scope: !816)
!816 = distinct !DILexicalBlock(scope: !802, file: !2, line: 27, column: 5)
!817 = !DILocation(line: 28, column: 10, scope: !816)
!818 = !DILocation(line: 28, column: 4, scope: !816)
!819 = !DILocation(line: 28, column: 8, scope: !816)
!820 = !DILocation(line: 29, column: 6, scope: !816)
!821 = !DILocation(line: 30, column: 6, scope: !816)
!822 = !DILocation(line: 32, column: 2, scope: !816)
!823 = !DILocation(line: 32, column: 12, scope: !802)
!824 = !DILocation(line: 32, column: 11, scope: !802)
!825 = !DILocation(line: 32, column: 16, scope: !802)
!826 = distinct !{!826, !814, !827, !159}
!827 = !DILocation(line: 32, column: 23, scope: !802)
!828 = !DILocation(line: 34, column: 9, scope: !802)
!829 = !DILocation(line: 34, column: 2, scope: !802)
!830 = !DILocalVariable(name: "buf", arg: 1, scope: !14, file: !2, line: 37, type: !17)
!831 = !DILocation(line: 37, column: 34, scope: !14)
!832 = !DILocalVariable(name: "val", arg: 2, scope: !14, file: !2, line: 37, type: !18)
!833 = !DILocation(line: 37, column: 58, scope: !14)
!834 = !DILocalVariable(name: "base", arg: 3, scope: !14, file: !2, line: 37, type: !19)
!835 = !DILocation(line: 37, column: 76, scope: !14)
!836 = !DILocalVariable(name: "uppercasedigits", arg: 4, scope: !14, file: !2, line: 37, type: !20)
!837 = !DILocation(line: 37, column: 86, scope: !14)
!838 = !DILocation(line: 41, column: 6, scope: !839)
!839 = distinct !DILexicalBlock(scope: !14, file: !2, line: 41, column: 6)
!840 = !DILocation(line: 41, column: 10, scope: !839)
!841 = !DILocation(line: 41, column: 6, scope: !14)
!842 = !DILocation(line: 42, column: 23, scope: !843)
!843 = distinct !DILexicalBlock(scope: !839, file: !2, line: 41, column: 16)
!844 = !DILocation(line: 42, column: 28, scope: !843)
!845 = !DILocation(line: 42, column: 34, scope: !843)
!846 = !DILocation(line: 42, column: 32, scope: !843)
!847 = !DILocation(line: 42, column: 40, scope: !843)
!848 = !DILocation(line: 42, column: 46, scope: !843)
!849 = !DILocation(line: 42, column: 9, scope: !843)
!850 = !DILocation(line: 42, column: 7, scope: !843)
!851 = !DILocation(line: 43, column: 7, scope: !852)
!852 = distinct !DILexicalBlock(scope: !843, file: !2, line: 43, column: 7)
!853 = !DILocation(line: 43, column: 7, scope: !843)
!854 = !DILocation(line: 44, column: 25, scope: !855)
!855 = distinct !DILexicalBlock(scope: !852, file: !2, line: 43, column: 24)
!856 = !DILocation(line: 44, column: 31, scope: !855)
!857 = !DILocation(line: 44, column: 29, scope: !855)
!858 = !DILocation(line: 44, column: 13, scope: !855)
!859 = !DILocation(line: 44, column: 8, scope: !855)
!860 = !DILocation(line: 44, column: 11, scope: !855)
!861 = !DILocation(line: 45, column: 3, scope: !855)
!862 = !DILocation(line: 46, column: 19, scope: !863)
!863 = distinct !DILexicalBlock(scope: !852, file: !2, line: 45, column: 10)
!864 = !DILocation(line: 46, column: 25, scope: !863)
!865 = !DILocation(line: 46, column: 23, scope: !863)
!866 = !DILocation(line: 46, column: 13, scope: !863)
!867 = !DILocation(line: 46, column: 8, scope: !863)
!868 = !DILocation(line: 46, column: 11, scope: !863)
!869 = !DILocation(line: 48, column: 2, scope: !843)
!870 = !DILocation(line: 49, column: 3, scope: !14)
!871 = !DILocation(line: 49, column: 7, scope: !14)
!872 = !DILocation(line: 51, column: 9, scope: !14)
!873 = !DILocation(line: 51, column: 2, scope: !14)
!874 = distinct !DISubprogram(name: "strlen", scope: !2, file: !2, line: 12, type: !875, scopeLine: 12, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !21, retainedNodes: !34)
!875 = !DISubroutineType(types: !876)
!876 = !{!442, !46}
!877 = !DILocalVariable(name: "s", arg: 1, scope: !874, file: !2, line: 12, type: !46)
!878 = !DILocation(line: 12, column: 34, scope: !874)
!879 = !DILocalVariable(name: "len", scope: !874, file: !2, line: 13, type: !442)
!880 = !DILocation(line: 13, column: 9, scope: !874)
!881 = !DILocation(line: 15, column: 6, scope: !874)
!882 = !DILocation(line: 16, column: 2, scope: !874)
!883 = !DILocation(line: 16, column: 10, scope: !874)
!884 = !DILocation(line: 16, column: 9, scope: !874)
!885 = !DILocation(line: 16, column: 12, scope: !874)
!886 = !DILocation(line: 17, column: 4, scope: !887)
!887 = distinct !DILexicalBlock(scope: !874, file: !2, line: 16, column: 21)
!888 = !DILocation(line: 18, column: 6, scope: !887)
!889 = distinct !{!889, !882, !890, !159}
!890 = !DILocation(line: 19, column: 2, scope: !874)
!891 = !DILocation(line: 21, column: 9, scope: !874)
!892 = !DILocation(line: 21, column: 2, scope: !874)
