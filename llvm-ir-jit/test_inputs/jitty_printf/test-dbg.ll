; ModuleID = 'jitty_printf/test.c'
source_filename = "jitty_printf/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

@.str = private unnamed_addr constant [56 x i8] c"%s: %02d %02d %02d %02d %02d %02d %02d %02d %02d %02d!\0A\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [12 x i8] c"Hello World\00", align 1, !dbg !7
@.str.2 = private unnamed_addr constant [2 x i8] c"0\00", align 1, !dbg !12
@do_print.DIGIT = internal constant [17 x i8] c"0123456789abcdef\00", align 16, !dbg !17
@do_print.DIGIT_UPPER = internal constant [17 x i8] c"0123456789ABCDEF\00", align 16, !dbg !33

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kputchar(ptr noundef %0, ptr noundef %1, i8 noundef signext %2) #0 !dbg !48 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !54, metadata !DIExpression()), !dbg !55
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !56, metadata !DIExpression()), !dbg !57
  store i8 %2, ptr %6, align 1
  call void @llvm.dbg.declare(metadata ptr %6, metadata !58, metadata !DIExpression()), !dbg !59
  %7 = load ptr, ptr %4, align 8, !dbg !60
  %8 = load ptr, ptr %5, align 8, !dbg !61
  %9 = load i8, ptr %6, align 1, !dbg !62
  call void %7(ptr noundef %8, i8 noundef signext %9), !dbg !60
  ret void, !dbg !63
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @kprintf(ptr noundef %0, ...) #0 !dbg !64 {
  %2 = alloca ptr, align 8
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !68, metadata !DIExpression()), !dbg !69
  call void @llvm.dbg.declare(metadata ptr %3, metadata !70, metadata !DIExpression()), !dbg !85
  %4 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !86
  call void @llvm.va_start(ptr %4), !dbg !86
  %5 = load ptr, ptr %2, align 8, !dbg !87
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !88
  %7 = call i32 @do_vprintf(ptr noundef @write, ptr noundef null, ptr noundef %5, ptr noundef %6), !dbg !89
  %8 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !90
  call void @llvm.va_end(ptr %8), !dbg !90
  ret void, !dbg !91
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @do_vprintf(ptr noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 !dbg !92 {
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
  call void @llvm.dbg.declare(metadata ptr %5, metadata !96, metadata !DIExpression()), !dbg !97
  store ptr %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !98, metadata !DIExpression()), !dbg !99
  store ptr %2, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !100, metadata !DIExpression()), !dbg !101
  store ptr %3, ptr %8, align 8
  call void @llvm.dbg.declare(metadata ptr %8, metadata !102, metadata !DIExpression()), !dbg !103
  call void @llvm.dbg.declare(metadata ptr %9, metadata !104, metadata !DIExpression()), !dbg !105
  call void @llvm.dbg.declare(metadata ptr %10, metadata !106, metadata !DIExpression()), !dbg !107
  call void @llvm.dbg.declare(metadata ptr %11, metadata !108, metadata !DIExpression()), !dbg !109
  call void @llvm.dbg.declare(metadata ptr %12, metadata !110, metadata !DIExpression()), !dbg !111
  call void @llvm.dbg.declare(metadata ptr %13, metadata !112, metadata !DIExpression()), !dbg !114
  call void @llvm.dbg.declare(metadata ptr %14, metadata !115, metadata !DIExpression()), !dbg !116
  br label %15, !dbg !117

15:                                               ; preds = %593, %4
  %16 = load ptr, ptr %7, align 8, !dbg !118
  %17 = load i8, ptr %16, align 1, !dbg !121
  %18 = sext i8 %17 to i32, !dbg !121
  %19 = icmp ne i32 %18, 0, !dbg !122
  br i1 %19, label %20, label %596, !dbg !123

20:                                               ; preds = %15
  %21 = load ptr, ptr %7, align 8, !dbg !124
  %22 = load i8, ptr %21, align 1, !dbg !127
  %23 = sext i8 %22 to i32, !dbg !127
  %24 = icmp ne i32 %23, 37, !dbg !128
  br i1 %24, label %25, label %30, !dbg !129

25:                                               ; preds = %20
  %26 = load ptr, ptr %5, align 8, !dbg !130
  %27 = load ptr, ptr %6, align 8, !dbg !132
  %28 = load ptr, ptr %7, align 8, !dbg !133
  %29 = load i8, ptr %28, align 1, !dbg !134
  call void @kputchar(ptr noundef %26, ptr noundef %27, i8 noundef signext %29), !dbg !135
  br label %592, !dbg !136

30:                                               ; preds = %20
  %31 = load ptr, ptr %7, align 8, !dbg !137
  %32 = getelementptr inbounds i8, ptr %31, i32 1, !dbg !137
  store ptr %32, ptr %7, align 8, !dbg !137
  %33 = load ptr, ptr %7, align 8, !dbg !139
  %34 = load i8, ptr %33, align 1, !dbg !140
  %35 = sext i8 %34 to i32, !dbg !140
  switch i32 %35, label %41 [
    i32 45, label %36
    i32 43, label %36
    i32 32, label %36
    i32 48, label %36
  ], !dbg !141

36:                                               ; preds = %30, %30, %30, %30
  %37 = load ptr, ptr %7, align 8, !dbg !142
  %38 = load i8, ptr %37, align 1, !dbg !144
  store i8 %38, ptr %9, align 1, !dbg !145
  %39 = load ptr, ptr %7, align 8, !dbg !146
  %40 = getelementptr inbounds i8, ptr %39, i32 1, !dbg !146
  store ptr %40, ptr %7, align 8, !dbg !146
  br label %42, !dbg !147

41:                                               ; preds = %30
  store i8 0, ptr %9, align 1, !dbg !148
  br label %42, !dbg !149

42:                                               ; preds = %41, %36
  %43 = load ptr, ptr %7, align 8, !dbg !150
  %44 = load i8, ptr %43, align 1, !dbg !152
  %45 = sext i8 %44 to i32, !dbg !152
  %46 = icmp sle i32 48, %45, !dbg !153
  br i1 %46, label %47, label %77, !dbg !154

47:                                               ; preds = %42
  %48 = load ptr, ptr %7, align 8, !dbg !155
  %49 = load i8, ptr %48, align 1, !dbg !156
  %50 = sext i8 %49 to i32, !dbg !156
  %51 = icmp sle i32 %50, 57, !dbg !157
  br i1 %51, label %52, label %77, !dbg !158

52:                                               ; preds = %47
  store i32 0, ptr %10, align 4, !dbg !159
  br label %53, !dbg !161

53:                                               ; preds = %65, %52
  %54 = load ptr, ptr %7, align 8, !dbg !162
  %55 = load i8, ptr %54, align 1, !dbg !163
  %56 = sext i8 %55 to i32, !dbg !163
  %57 = icmp sle i32 48, %56, !dbg !164
  br i1 %57, label %58, label %63, !dbg !165

58:                                               ; preds = %53
  %59 = load ptr, ptr %7, align 8, !dbg !166
  %60 = load i8, ptr %59, align 1, !dbg !167
  %61 = sext i8 %60 to i32, !dbg !167
  %62 = icmp sle i32 %61, 57, !dbg !168
  br label %63

63:                                               ; preds = %58, %53
  %64 = phi i1 [ false, %53 ], [ %62, %58 ], !dbg !169
  br i1 %64, label %65, label %76, !dbg !161

65:                                               ; preds = %63
  %66 = load i32, ptr %10, align 4, !dbg !170
  %67 = mul nsw i32 %66, 10, !dbg !170
  store i32 %67, ptr %10, align 4, !dbg !170
  %68 = load ptr, ptr %7, align 8, !dbg !172
  %69 = load i8, ptr %68, align 1, !dbg !173
  %70 = sext i8 %69 to i32, !dbg !173
  %71 = sub nsw i32 %70, 48, !dbg !174
  %72 = load i32, ptr %10, align 4, !dbg !175
  %73 = add nsw i32 %72, %71, !dbg !175
  store i32 %73, ptr %10, align 4, !dbg !175
  %74 = load ptr, ptr %7, align 8, !dbg !176
  %75 = getelementptr inbounds i8, ptr %74, i32 1, !dbg !176
  store ptr %75, ptr %7, align 8, !dbg !176
  br label %53, !dbg !161, !llvm.loop !177

76:                                               ; preds = %63
  br label %78, !dbg !180

77:                                               ; preds = %47, %42
  store i32 0, ptr %10, align 4, !dbg !181
  br label %78

78:                                               ; preds = %77, %76
  %79 = load ptr, ptr %7, align 8, !dbg !183
  %80 = load i8, ptr %79, align 1, !dbg !185
  %81 = sext i8 %80 to i32, !dbg !185
  %82 = icmp eq i32 %81, 46, !dbg !186
  br i1 %82, label %83, label %110, !dbg !187

83:                                               ; preds = %78
  %84 = load ptr, ptr %7, align 8, !dbg !188
  %85 = getelementptr inbounds i8, ptr %84, i32 1, !dbg !188
  store ptr %85, ptr %7, align 8, !dbg !188
  store i32 0, ptr %11, align 4, !dbg !190
  br label %86, !dbg !191

86:                                               ; preds = %98, %83
  %87 = load ptr, ptr %7, align 8, !dbg !192
  %88 = load i8, ptr %87, align 1, !dbg !193
  %89 = sext i8 %88 to i32, !dbg !193
  %90 = icmp sle i32 48, %89, !dbg !194
  br i1 %90, label %91, label %96, !dbg !195

91:                                               ; preds = %86
  %92 = load ptr, ptr %7, align 8, !dbg !196
  %93 = load i8, ptr %92, align 1, !dbg !197
  %94 = sext i8 %93 to i32, !dbg !197
  %95 = icmp sle i32 %94, 57, !dbg !198
  br label %96

96:                                               ; preds = %91, %86
  %97 = phi i1 [ false, %86 ], [ %95, %91 ], !dbg !199
  br i1 %97, label %98, label %109, !dbg !191

98:                                               ; preds = %96
  %99 = load i32, ptr %11, align 4, !dbg !200
  %100 = mul nsw i32 %99, 10, !dbg !200
  store i32 %100, ptr %11, align 4, !dbg !200
  %101 = load ptr, ptr %7, align 8, !dbg !202
  %102 = load i8, ptr %101, align 1, !dbg !203
  %103 = sext i8 %102 to i32, !dbg !203
  %104 = sub nsw i32 %103, 48, !dbg !204
  %105 = load i32, ptr %11, align 4, !dbg !205
  %106 = add nsw i32 %105, %104, !dbg !205
  store i32 %106, ptr %11, align 4, !dbg !205
  %107 = load ptr, ptr %7, align 8, !dbg !206
  %108 = getelementptr inbounds i8, ptr %107, i32 1, !dbg !206
  store ptr %108, ptr %7, align 8, !dbg !206
  br label %86, !dbg !191, !llvm.loop !207

109:                                              ; preds = %96
  br label %111, !dbg !209

110:                                              ; preds = %78
  store i32 1, ptr %11, align 4, !dbg !210
  br label %111

111:                                              ; preds = %110, %109
  %112 = load ptr, ptr %7, align 8, !dbg !212
  %113 = load i8, ptr %112, align 1, !dbg !213
  %114 = sext i8 %113 to i32, !dbg !213
  switch i32 %114, label %129 [
    i32 104, label %115
    i32 108, label %118
    i32 122, label %118
  ], !dbg !214

115:                                              ; preds = %111
  store i8 104, ptr %12, align 1, !dbg !215
  %116 = load ptr, ptr %7, align 8, !dbg !217
  %117 = getelementptr inbounds i8, ptr %116, i32 1, !dbg !217
  store ptr %117, ptr %7, align 8, !dbg !217
  br label %130, !dbg !218

118:                                              ; preds = %111, %111
  store i8 108, ptr %12, align 1, !dbg !219
  %119 = load ptr, ptr %7, align 8, !dbg !220
  %120 = getelementptr inbounds i8, ptr %119, i32 1, !dbg !220
  store ptr %120, ptr %7, align 8, !dbg !220
  %121 = load ptr, ptr %7, align 8, !dbg !221
  %122 = load i8, ptr %121, align 1, !dbg !223
  %123 = sext i8 %122 to i32, !dbg !223
  %124 = icmp eq i32 %123, 108, !dbg !224
  br i1 %124, label %125, label %128, !dbg !225

125:                                              ; preds = %118
  store i8 76, ptr %12, align 1, !dbg !226
  %126 = load ptr, ptr %7, align 8, !dbg !228
  %127 = getelementptr inbounds i8, ptr %126, i32 1, !dbg !228
  store ptr %127, ptr %7, align 8, !dbg !228
  br label %128, !dbg !229

128:                                              ; preds = %125, %118
  br label %130, !dbg !230

129:                                              ; preds = %111
  store i8 0, ptr %12, align 1, !dbg !231
  br label %130, !dbg !232

130:                                              ; preds = %129, %128, %115
  %131 = load ptr, ptr %7, align 8, !dbg !233
  %132 = load i8, ptr %131, align 1, !dbg !234
  %133 = sext i8 %132 to i32, !dbg !234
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
  ], !dbg !235

134:                                              ; preds = %130
  %135 = load ptr, ptr %5, align 8, !dbg !236
  %136 = load ptr, ptr %6, align 8, !dbg !238
  call void @kputchar(ptr noundef %135, ptr noundef %136, i8 noundef signext 37), !dbg !239
  br label %590, !dbg !240

137:                                              ; preds = %130
  %138 = load ptr, ptr %5, align 8, !dbg !241
  %139 = load ptr, ptr %6, align 8, !dbg !242
  %140 = load ptr, ptr %8, align 8, !dbg !243
  %141 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 0, !dbg !243
  %142 = load i32, ptr %141, align 8, !dbg !243
  %143 = icmp ule i32 %142, 40, !dbg !243
  br i1 %143, label %144, label %149, !dbg !243

144:                                              ; preds = %137
  %145 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 3, !dbg !243
  %146 = load ptr, ptr %145, align 8, !dbg !243
  %147 = getelementptr i8, ptr %146, i32 %142, !dbg !243
  %148 = add i32 %142, 8, !dbg !243
  store i32 %148, ptr %141, align 8, !dbg !243
  br label %153, !dbg !243

149:                                              ; preds = %137
  %150 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 2, !dbg !243
  %151 = load ptr, ptr %150, align 8, !dbg !243
  %152 = getelementptr i8, ptr %151, i32 8, !dbg !243
  store ptr %152, ptr %150, align 8, !dbg !243
  br label %153, !dbg !243

153:                                              ; preds = %149, %144
  %154 = phi ptr [ %147, %144 ], [ %151, %149 ], !dbg !243
  %155 = load i32, ptr %154, align 4, !dbg !243
  %156 = trunc i32 %155 to i8, !dbg !244
  call void @kputchar(ptr noundef %138, ptr noundef %139, i8 noundef signext %156), !dbg !245
  br label %590, !dbg !246

157:                                              ; preds = %130
  %158 = load i8, ptr %12, align 1, !dbg !247
  %159 = sext i8 %158 to i32, !dbg !247
  %160 = icmp eq i32 %159, 76, !dbg !249
  br i1 %160, label %161, label %178, !dbg !250

161:                                              ; preds = %157
  %162 = load ptr, ptr %8, align 8, !dbg !251
  %163 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 0, !dbg !251
  %164 = load i32, ptr %163, align 8, !dbg !251
  %165 = icmp ule i32 %164, 40, !dbg !251
  br i1 %165, label %166, label %171, !dbg !251

166:                                              ; preds = %161
  %167 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 3, !dbg !251
  %168 = load ptr, ptr %167, align 8, !dbg !251
  %169 = getelementptr i8, ptr %168, i32 %164, !dbg !251
  %170 = add i32 %164, 8, !dbg !251
  store i32 %170, ptr %163, align 8, !dbg !251
  br label %175, !dbg !251

171:                                              ; preds = %161
  %172 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 2, !dbg !251
  %173 = load ptr, ptr %172, align 8, !dbg !251
  %174 = getelementptr i8, ptr %173, i32 8, !dbg !251
  store ptr %174, ptr %172, align 8, !dbg !251
  br label %175, !dbg !251

175:                                              ; preds = %171, %166
  %176 = phi ptr [ %169, %166 ], [ %173, %171 ], !dbg !251
  %177 = load i64, ptr %176, align 8, !dbg !251
  store i64 %177, ptr %13, align 8, !dbg !253
  br label %242, !dbg !254

178:                                              ; preds = %157
  %179 = load i8, ptr %12, align 1, !dbg !255
  %180 = sext i8 %179 to i32, !dbg !255
  %181 = icmp eq i32 %180, 108, !dbg !257
  br i1 %181, label %182, label %199, !dbg !258

182:                                              ; preds = %178
  %183 = load ptr, ptr %8, align 8, !dbg !259
  %184 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 0, !dbg !259
  %185 = load i32, ptr %184, align 8, !dbg !259
  %186 = icmp ule i32 %185, 40, !dbg !259
  br i1 %186, label %187, label %192, !dbg !259

187:                                              ; preds = %182
  %188 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 3, !dbg !259
  %189 = load ptr, ptr %188, align 8, !dbg !259
  %190 = getelementptr i8, ptr %189, i32 %185, !dbg !259
  %191 = add i32 %185, 8, !dbg !259
  store i32 %191, ptr %184, align 8, !dbg !259
  br label %196, !dbg !259

192:                                              ; preds = %182
  %193 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 2, !dbg !259
  %194 = load ptr, ptr %193, align 8, !dbg !259
  %195 = getelementptr i8, ptr %194, i32 8, !dbg !259
  store ptr %195, ptr %193, align 8, !dbg !259
  br label %196, !dbg !259

196:                                              ; preds = %192, %187
  %197 = phi ptr [ %190, %187 ], [ %194, %192 ], !dbg !259
  %198 = load i64, ptr %197, align 8, !dbg !259
  store i64 %198, ptr %13, align 8, !dbg !261
  br label %241, !dbg !262

199:                                              ; preds = %178
  %200 = load i8, ptr %12, align 1, !dbg !263
  %201 = sext i8 %200 to i32, !dbg !263
  %202 = icmp eq i32 %201, 104, !dbg !265
  br i1 %202, label %203, label %222, !dbg !266

203:                                              ; preds = %199
  %204 = load ptr, ptr %8, align 8, !dbg !267
  %205 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 0, !dbg !267
  %206 = load i32, ptr %205, align 8, !dbg !267
  %207 = icmp ule i32 %206, 40, !dbg !267
  br i1 %207, label %208, label %213, !dbg !267

208:                                              ; preds = %203
  %209 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 3, !dbg !267
  %210 = load ptr, ptr %209, align 8, !dbg !267
  %211 = getelementptr i8, ptr %210, i32 %206, !dbg !267
  %212 = add i32 %206, 8, !dbg !267
  store i32 %212, ptr %205, align 8, !dbg !267
  br label %217, !dbg !267

213:                                              ; preds = %203
  %214 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 2, !dbg !267
  %215 = load ptr, ptr %214, align 8, !dbg !267
  %216 = getelementptr i8, ptr %215, i32 8, !dbg !267
  store ptr %216, ptr %214, align 8, !dbg !267
  br label %217, !dbg !267

217:                                              ; preds = %213, %208
  %218 = phi ptr [ %211, %208 ], [ %215, %213 ], !dbg !267
  %219 = load i32, ptr %218, align 4, !dbg !267
  %220 = trunc i32 %219 to i16, !dbg !269
  %221 = zext i16 %220 to i64, !dbg !269
  store i64 %221, ptr %13, align 8, !dbg !270
  br label %240, !dbg !271

222:                                              ; preds = %199
  %223 = load ptr, ptr %8, align 8, !dbg !272
  %224 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 0, !dbg !272
  %225 = load i32, ptr %224, align 8, !dbg !272
  %226 = icmp ule i32 %225, 40, !dbg !272
  br i1 %226, label %227, label %232, !dbg !272

227:                                              ; preds = %222
  %228 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 3, !dbg !272
  %229 = load ptr, ptr %228, align 8, !dbg !272
  %230 = getelementptr i8, ptr %229, i32 %225, !dbg !272
  %231 = add i32 %225, 8, !dbg !272
  store i32 %231, ptr %224, align 8, !dbg !272
  br label %236, !dbg !272

232:                                              ; preds = %222
  %233 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 2, !dbg !272
  %234 = load ptr, ptr %233, align 8, !dbg !272
  %235 = getelementptr i8, ptr %234, i32 8, !dbg !272
  store ptr %235, ptr %233, align 8, !dbg !272
  br label %236, !dbg !272

236:                                              ; preds = %232, %227
  %237 = phi ptr [ %230, %227 ], [ %234, %232 ], !dbg !272
  %238 = load i32, ptr %237, align 4, !dbg !272
  %239 = zext i32 %238 to i64, !dbg !272
  store i64 %239, ptr %13, align 8, !dbg !274
  br label %240

240:                                              ; preds = %236, %217
  br label %241

241:                                              ; preds = %240, %196
  br label %242

242:                                              ; preds = %241, %175
  %243 = load ptr, ptr %5, align 8, !dbg !275
  %244 = load ptr, ptr %6, align 8, !dbg !276
  %245 = load i8, ptr %9, align 1, !dbg !277
  %246 = load i32, ptr %10, align 4, !dbg !278
  %247 = sext i32 %246 to i64, !dbg !278
  %248 = load i32, ptr %11, align 4, !dbg !279
  %249 = sext i32 %248 to i64, !dbg !279
  %250 = load i64, ptr %13, align 8, !dbg !280
  call void @kprint(ptr noundef %243, ptr noundef %244, i8 noundef signext %245, i64 noundef %247, i64 noundef %249, i32 noundef 0, i64 noundef %250, i32 noundef 10, i32 noundef 0), !dbg !281
  br label %590, !dbg !282

251:                                              ; preds = %130
  %252 = load i8, ptr %12, align 1, !dbg !283
  %253 = sext i8 %252 to i32, !dbg !283
  %254 = icmp eq i32 %253, 76, !dbg !285
  br i1 %254, label %255, label %272, !dbg !286

255:                                              ; preds = %251
  %256 = load ptr, ptr %8, align 8, !dbg !287
  %257 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 0, !dbg !287
  %258 = load i32, ptr %257, align 8, !dbg !287
  %259 = icmp ule i32 %258, 40, !dbg !287
  br i1 %259, label %260, label %265, !dbg !287

260:                                              ; preds = %255
  %261 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 3, !dbg !287
  %262 = load ptr, ptr %261, align 8, !dbg !287
  %263 = getelementptr i8, ptr %262, i32 %258, !dbg !287
  %264 = add i32 %258, 8, !dbg !287
  store i32 %264, ptr %257, align 8, !dbg !287
  br label %269, !dbg !287

265:                                              ; preds = %255
  %266 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 2, !dbg !287
  %267 = load ptr, ptr %266, align 8, !dbg !287
  %268 = getelementptr i8, ptr %267, i32 8, !dbg !287
  store ptr %268, ptr %266, align 8, !dbg !287
  br label %269, !dbg !287

269:                                              ; preds = %265, %260
  %270 = phi ptr [ %263, %260 ], [ %267, %265 ], !dbg !287
  %271 = load i64, ptr %270, align 8, !dbg !287
  store i64 %271, ptr %13, align 8, !dbg !289
  br label %336, !dbg !290

272:                                              ; preds = %251
  %273 = load i8, ptr %12, align 1, !dbg !291
  %274 = sext i8 %273 to i32, !dbg !291
  %275 = icmp eq i32 %274, 108, !dbg !293
  br i1 %275, label %276, label %293, !dbg !294

276:                                              ; preds = %272
  %277 = load ptr, ptr %8, align 8, !dbg !295
  %278 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 0, !dbg !295
  %279 = load i32, ptr %278, align 8, !dbg !295
  %280 = icmp ule i32 %279, 40, !dbg !295
  br i1 %280, label %281, label %286, !dbg !295

281:                                              ; preds = %276
  %282 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 3, !dbg !295
  %283 = load ptr, ptr %282, align 8, !dbg !295
  %284 = getelementptr i8, ptr %283, i32 %279, !dbg !295
  %285 = add i32 %279, 8, !dbg !295
  store i32 %285, ptr %278, align 8, !dbg !295
  br label %290, !dbg !295

286:                                              ; preds = %276
  %287 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 2, !dbg !295
  %288 = load ptr, ptr %287, align 8, !dbg !295
  %289 = getelementptr i8, ptr %288, i32 8, !dbg !295
  store ptr %289, ptr %287, align 8, !dbg !295
  br label %290, !dbg !295

290:                                              ; preds = %286, %281
  %291 = phi ptr [ %284, %281 ], [ %288, %286 ], !dbg !295
  %292 = load i64, ptr %291, align 8, !dbg !295
  store i64 %292, ptr %13, align 8, !dbg !297
  br label %335, !dbg !298

293:                                              ; preds = %272
  %294 = load i8, ptr %12, align 1, !dbg !299
  %295 = sext i8 %294 to i32, !dbg !299
  %296 = icmp eq i32 %295, 104, !dbg !301
  br i1 %296, label %297, label %316, !dbg !302

297:                                              ; preds = %293
  %298 = load ptr, ptr %8, align 8, !dbg !303
  %299 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 0, !dbg !303
  %300 = load i32, ptr %299, align 8, !dbg !303
  %301 = icmp ule i32 %300, 40, !dbg !303
  br i1 %301, label %302, label %307, !dbg !303

302:                                              ; preds = %297
  %303 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 3, !dbg !303
  %304 = load ptr, ptr %303, align 8, !dbg !303
  %305 = getelementptr i8, ptr %304, i32 %300, !dbg !303
  %306 = add i32 %300, 8, !dbg !303
  store i32 %306, ptr %299, align 8, !dbg !303
  br label %311, !dbg !303

307:                                              ; preds = %297
  %308 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 2, !dbg !303
  %309 = load ptr, ptr %308, align 8, !dbg !303
  %310 = getelementptr i8, ptr %309, i32 8, !dbg !303
  store ptr %310, ptr %308, align 8, !dbg !303
  br label %311, !dbg !303

311:                                              ; preds = %307, %302
  %312 = phi ptr [ %305, %302 ], [ %309, %307 ], !dbg !303
  %313 = load i32, ptr %312, align 4, !dbg !303
  %314 = trunc i32 %313 to i16, !dbg !305
  %315 = zext i16 %314 to i64, !dbg !305
  store i64 %315, ptr %13, align 8, !dbg !306
  br label %334, !dbg !307

316:                                              ; preds = %293
  %317 = load ptr, ptr %8, align 8, !dbg !308
  %318 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 0, !dbg !308
  %319 = load i32, ptr %318, align 8, !dbg !308
  %320 = icmp ule i32 %319, 40, !dbg !308
  br i1 %320, label %321, label %326, !dbg !308

321:                                              ; preds = %316
  %322 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 3, !dbg !308
  %323 = load ptr, ptr %322, align 8, !dbg !308
  %324 = getelementptr i8, ptr %323, i32 %319, !dbg !308
  %325 = add i32 %319, 8, !dbg !308
  store i32 %325, ptr %318, align 8, !dbg !308
  br label %330, !dbg !308

326:                                              ; preds = %316
  %327 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 2, !dbg !308
  %328 = load ptr, ptr %327, align 8, !dbg !308
  %329 = getelementptr i8, ptr %328, i32 8, !dbg !308
  store ptr %329, ptr %327, align 8, !dbg !308
  br label %330, !dbg !308

330:                                              ; preds = %326, %321
  %331 = phi ptr [ %324, %321 ], [ %328, %326 ], !dbg !308
  %332 = load i32, ptr %331, align 4, !dbg !308
  %333 = zext i32 %332 to i64, !dbg !308
  store i64 %333, ptr %13, align 8, !dbg !310
  br label %334

334:                                              ; preds = %330, %311
  br label %335

335:                                              ; preds = %334, %290
  br label %336

336:                                              ; preds = %335, %269
  %337 = load ptr, ptr %5, align 8, !dbg !311
  %338 = load ptr, ptr %6, align 8, !dbg !312
  %339 = load i8, ptr %9, align 1, !dbg !313
  %340 = load i32, ptr %10, align 4, !dbg !314
  %341 = sext i32 %340 to i64, !dbg !314
  %342 = load i32, ptr %11, align 4, !dbg !315
  %343 = sext i32 %342 to i64, !dbg !315
  %344 = load i64, ptr %13, align 8, !dbg !316
  call void @kprint(ptr noundef %337, ptr noundef %338, i8 noundef signext %339, i64 noundef %341, i64 noundef %343, i32 noundef 0, i64 noundef %344, i32 noundef 8, i32 noundef 0), !dbg !317
  br label %590, !dbg !318

345:                                              ; preds = %130, %130
  %346 = load i8, ptr %12, align 1, !dbg !319
  %347 = sext i8 %346 to i32, !dbg !319
  %348 = icmp eq i32 %347, 76, !dbg !321
  br i1 %348, label %349, label %366, !dbg !322

349:                                              ; preds = %345
  %350 = load ptr, ptr %8, align 8, !dbg !323
  %351 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 0, !dbg !323
  %352 = load i32, ptr %351, align 8, !dbg !323
  %353 = icmp ule i32 %352, 40, !dbg !323
  br i1 %353, label %354, label %359, !dbg !323

354:                                              ; preds = %349
  %355 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 3, !dbg !323
  %356 = load ptr, ptr %355, align 8, !dbg !323
  %357 = getelementptr i8, ptr %356, i32 %352, !dbg !323
  %358 = add i32 %352, 8, !dbg !323
  store i32 %358, ptr %351, align 8, !dbg !323
  br label %363, !dbg !323

359:                                              ; preds = %349
  %360 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 2, !dbg !323
  %361 = load ptr, ptr %360, align 8, !dbg !323
  %362 = getelementptr i8, ptr %361, i32 8, !dbg !323
  store ptr %362, ptr %360, align 8, !dbg !323
  br label %363, !dbg !323

363:                                              ; preds = %359, %354
  %364 = phi ptr [ %357, %354 ], [ %361, %359 ], !dbg !323
  %365 = load i64, ptr %364, align 8, !dbg !323
  store i64 %365, ptr %13, align 8, !dbg !325
  br label %430, !dbg !326

366:                                              ; preds = %345
  %367 = load i8, ptr %12, align 1, !dbg !327
  %368 = sext i8 %367 to i32, !dbg !327
  %369 = icmp eq i32 %368, 108, !dbg !329
  br i1 %369, label %370, label %387, !dbg !330

370:                                              ; preds = %366
  %371 = load ptr, ptr %8, align 8, !dbg !331
  %372 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 0, !dbg !331
  %373 = load i32, ptr %372, align 8, !dbg !331
  %374 = icmp ule i32 %373, 40, !dbg !331
  br i1 %374, label %375, label %380, !dbg !331

375:                                              ; preds = %370
  %376 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 3, !dbg !331
  %377 = load ptr, ptr %376, align 8, !dbg !331
  %378 = getelementptr i8, ptr %377, i32 %373, !dbg !331
  %379 = add i32 %373, 8, !dbg !331
  store i32 %379, ptr %372, align 8, !dbg !331
  br label %384, !dbg !331

380:                                              ; preds = %370
  %381 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 2, !dbg !331
  %382 = load ptr, ptr %381, align 8, !dbg !331
  %383 = getelementptr i8, ptr %382, i32 8, !dbg !331
  store ptr %383, ptr %381, align 8, !dbg !331
  br label %384, !dbg !331

384:                                              ; preds = %380, %375
  %385 = phi ptr [ %378, %375 ], [ %382, %380 ], !dbg !331
  %386 = load i64, ptr %385, align 8, !dbg !331
  store i64 %386, ptr %13, align 8, !dbg !333
  br label %429, !dbg !334

387:                                              ; preds = %366
  %388 = load i8, ptr %12, align 1, !dbg !335
  %389 = sext i8 %388 to i32, !dbg !335
  %390 = icmp eq i32 %389, 104, !dbg !337
  br i1 %390, label %391, label %410, !dbg !338

391:                                              ; preds = %387
  %392 = load ptr, ptr %8, align 8, !dbg !339
  %393 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 0, !dbg !339
  %394 = load i32, ptr %393, align 8, !dbg !339
  %395 = icmp ule i32 %394, 40, !dbg !339
  br i1 %395, label %396, label %401, !dbg !339

396:                                              ; preds = %391
  %397 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 3, !dbg !339
  %398 = load ptr, ptr %397, align 8, !dbg !339
  %399 = getelementptr i8, ptr %398, i32 %394, !dbg !339
  %400 = add i32 %394, 8, !dbg !339
  store i32 %400, ptr %393, align 8, !dbg !339
  br label %405, !dbg !339

401:                                              ; preds = %391
  %402 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 2, !dbg !339
  %403 = load ptr, ptr %402, align 8, !dbg !339
  %404 = getelementptr i8, ptr %403, i32 8, !dbg !339
  store ptr %404, ptr %402, align 8, !dbg !339
  br label %405, !dbg !339

405:                                              ; preds = %401, %396
  %406 = phi ptr [ %399, %396 ], [ %403, %401 ], !dbg !339
  %407 = load i32, ptr %406, align 4, !dbg !339
  %408 = trunc i32 %407 to i16, !dbg !341
  %409 = zext i16 %408 to i64, !dbg !341
  store i64 %409, ptr %13, align 8, !dbg !342
  br label %428, !dbg !343

410:                                              ; preds = %387
  %411 = load ptr, ptr %8, align 8, !dbg !344
  %412 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 0, !dbg !344
  %413 = load i32, ptr %412, align 8, !dbg !344
  %414 = icmp ule i32 %413, 40, !dbg !344
  br i1 %414, label %415, label %420, !dbg !344

415:                                              ; preds = %410
  %416 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 3, !dbg !344
  %417 = load ptr, ptr %416, align 8, !dbg !344
  %418 = getelementptr i8, ptr %417, i32 %413, !dbg !344
  %419 = add i32 %413, 8, !dbg !344
  store i32 %419, ptr %412, align 8, !dbg !344
  br label %424, !dbg !344

420:                                              ; preds = %410
  %421 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 2, !dbg !344
  %422 = load ptr, ptr %421, align 8, !dbg !344
  %423 = getelementptr i8, ptr %422, i32 8, !dbg !344
  store ptr %423, ptr %421, align 8, !dbg !344
  br label %424, !dbg !344

424:                                              ; preds = %420, %415
  %425 = phi ptr [ %418, %415 ], [ %422, %420 ], !dbg !344
  %426 = load i32, ptr %425, align 4, !dbg !344
  %427 = zext i32 %426 to i64, !dbg !344
  store i64 %427, ptr %13, align 8, !dbg !346
  br label %428

428:                                              ; preds = %424, %405
  br label %429

429:                                              ; preds = %428, %384
  br label %430

430:                                              ; preds = %429, %363
  %431 = load ptr, ptr %5, align 8, !dbg !347
  %432 = load ptr, ptr %6, align 8, !dbg !348
  %433 = load i8, ptr %9, align 1, !dbg !349
  %434 = load i32, ptr %10, align 4, !dbg !350
  %435 = sext i32 %434 to i64, !dbg !350
  %436 = load i32, ptr %11, align 4, !dbg !351
  %437 = sext i32 %436 to i64, !dbg !351
  %438 = load i64, ptr %13, align 8, !dbg !352
  %439 = load ptr, ptr %7, align 8, !dbg !353
  %440 = load i8, ptr %439, align 1, !dbg !354
  %441 = sext i8 %440 to i32, !dbg !354
  %442 = icmp eq i32 %441, 88, !dbg !355
  %443 = zext i1 %442 to i32, !dbg !355
  call void @kprint(ptr noundef %431, ptr noundef %432, i8 noundef signext %433, i64 noundef %435, i64 noundef %437, i32 noundef 0, i64 noundef %438, i32 noundef 16, i32 noundef %443), !dbg !356
  br label %590, !dbg !357

444:                                              ; preds = %130, %130
  %445 = load i8, ptr %12, align 1, !dbg !358
  %446 = sext i8 %445 to i32, !dbg !358
  %447 = icmp eq i32 %446, 76, !dbg !360
  br i1 %447, label %448, label %465, !dbg !361

448:                                              ; preds = %444
  %449 = load ptr, ptr %8, align 8, !dbg !362
  %450 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 0, !dbg !362
  %451 = load i32, ptr %450, align 8, !dbg !362
  %452 = icmp ule i32 %451, 40, !dbg !362
  br i1 %452, label %453, label %458, !dbg !362

453:                                              ; preds = %448
  %454 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 3, !dbg !362
  %455 = load ptr, ptr %454, align 8, !dbg !362
  %456 = getelementptr i8, ptr %455, i32 %451, !dbg !362
  %457 = add i32 %451, 8, !dbg !362
  store i32 %457, ptr %450, align 8, !dbg !362
  br label %462, !dbg !362

458:                                              ; preds = %448
  %459 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 2, !dbg !362
  %460 = load ptr, ptr %459, align 8, !dbg !362
  %461 = getelementptr i8, ptr %460, i32 8, !dbg !362
  store ptr %461, ptr %459, align 8, !dbg !362
  br label %462, !dbg !362

462:                                              ; preds = %458, %453
  %463 = phi ptr [ %456, %453 ], [ %460, %458 ], !dbg !362
  %464 = load i64, ptr %463, align 8, !dbg !362
  store i64 %464, ptr %13, align 8, !dbg !364
  br label %529, !dbg !365

465:                                              ; preds = %444
  %466 = load i8, ptr %12, align 1, !dbg !366
  %467 = sext i8 %466 to i32, !dbg !366
  %468 = icmp eq i32 %467, 108, !dbg !368
  br i1 %468, label %469, label %486, !dbg !369

469:                                              ; preds = %465
  %470 = load ptr, ptr %8, align 8, !dbg !370
  %471 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 0, !dbg !370
  %472 = load i32, ptr %471, align 8, !dbg !370
  %473 = icmp ule i32 %472, 40, !dbg !370
  br i1 %473, label %474, label %479, !dbg !370

474:                                              ; preds = %469
  %475 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 3, !dbg !370
  %476 = load ptr, ptr %475, align 8, !dbg !370
  %477 = getelementptr i8, ptr %476, i32 %472, !dbg !370
  %478 = add i32 %472, 8, !dbg !370
  store i32 %478, ptr %471, align 8, !dbg !370
  br label %483, !dbg !370

479:                                              ; preds = %469
  %480 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 2, !dbg !370
  %481 = load ptr, ptr %480, align 8, !dbg !370
  %482 = getelementptr i8, ptr %481, i32 8, !dbg !370
  store ptr %482, ptr %480, align 8, !dbg !370
  br label %483, !dbg !370

483:                                              ; preds = %479, %474
  %484 = phi ptr [ %477, %474 ], [ %481, %479 ], !dbg !370
  %485 = load i64, ptr %484, align 8, !dbg !370
  store i64 %485, ptr %13, align 8, !dbg !372
  br label %528, !dbg !373

486:                                              ; preds = %465
  %487 = load i8, ptr %12, align 1, !dbg !374
  %488 = sext i8 %487 to i32, !dbg !374
  %489 = icmp eq i32 %488, 104, !dbg !376
  br i1 %489, label %490, label %509, !dbg !377

490:                                              ; preds = %486
  %491 = load ptr, ptr %8, align 8, !dbg !378
  %492 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 0, !dbg !378
  %493 = load i32, ptr %492, align 8, !dbg !378
  %494 = icmp ule i32 %493, 40, !dbg !378
  br i1 %494, label %495, label %500, !dbg !378

495:                                              ; preds = %490
  %496 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 3, !dbg !378
  %497 = load ptr, ptr %496, align 8, !dbg !378
  %498 = getelementptr i8, ptr %497, i32 %493, !dbg !378
  %499 = add i32 %493, 8, !dbg !378
  store i32 %499, ptr %492, align 8, !dbg !378
  br label %504, !dbg !378

500:                                              ; preds = %490
  %501 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 2, !dbg !378
  %502 = load ptr, ptr %501, align 8, !dbg !378
  %503 = getelementptr i8, ptr %502, i32 8, !dbg !378
  store ptr %503, ptr %501, align 8, !dbg !378
  br label %504, !dbg !378

504:                                              ; preds = %500, %495
  %505 = phi ptr [ %498, %495 ], [ %502, %500 ], !dbg !378
  %506 = load i32, ptr %505, align 4, !dbg !378
  %507 = trunc i32 %506 to i16, !dbg !380
  %508 = sext i16 %507 to i64, !dbg !380
  store i64 %508, ptr %13, align 8, !dbg !381
  br label %527, !dbg !382

509:                                              ; preds = %486
  %510 = load ptr, ptr %8, align 8, !dbg !383
  %511 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 0, !dbg !383
  %512 = load i32, ptr %511, align 8, !dbg !383
  %513 = icmp ule i32 %512, 40, !dbg !383
  br i1 %513, label %514, label %519, !dbg !383

514:                                              ; preds = %509
  %515 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 3, !dbg !383
  %516 = load ptr, ptr %515, align 8, !dbg !383
  %517 = getelementptr i8, ptr %516, i32 %512, !dbg !383
  %518 = add i32 %512, 8, !dbg !383
  store i32 %518, ptr %511, align 8, !dbg !383
  br label %523, !dbg !383

519:                                              ; preds = %509
  %520 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 2, !dbg !383
  %521 = load ptr, ptr %520, align 8, !dbg !383
  %522 = getelementptr i8, ptr %521, i32 8, !dbg !383
  store ptr %522, ptr %520, align 8, !dbg !383
  br label %523, !dbg !383

523:                                              ; preds = %519, %514
  %524 = phi ptr [ %517, %514 ], [ %521, %519 ], !dbg !383
  %525 = load i32, ptr %524, align 4, !dbg !383
  %526 = sext i32 %525 to i64, !dbg !383
  store i64 %526, ptr %13, align 8, !dbg !385
  br label %527

527:                                              ; preds = %523, %504
  br label %528

528:                                              ; preds = %527, %483
  br label %529

529:                                              ; preds = %528, %462
  %530 = load ptr, ptr %5, align 8, !dbg !386
  %531 = load ptr, ptr %6, align 8, !dbg !387
  %532 = load i8, ptr %9, align 1, !dbg !388
  %533 = load i32, ptr %10, align 4, !dbg !389
  %534 = sext i32 %533 to i64, !dbg !389
  %535 = load i32, ptr %11, align 4, !dbg !390
  %536 = sext i32 %535 to i64, !dbg !390
  %537 = load i64, ptr %13, align 8, !dbg !391
  call void @kprint(ptr noundef %530, ptr noundef %531, i8 noundef signext %532, i64 noundef %534, i64 noundef %536, i32 noundef 1, i64 noundef %537, i32 noundef 10, i32 noundef 0), !dbg !392
  br label %590, !dbg !393

538:                                              ; preds = %130
  %539 = load ptr, ptr %8, align 8, !dbg !394
  %540 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 0, !dbg !394
  %541 = load i32, ptr %540, align 8, !dbg !394
  %542 = icmp ule i32 %541, 40, !dbg !394
  br i1 %542, label %543, label %548, !dbg !394

543:                                              ; preds = %538
  %544 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 3, !dbg !394
  %545 = load ptr, ptr %544, align 8, !dbg !394
  %546 = getelementptr i8, ptr %545, i32 %541, !dbg !394
  %547 = add i32 %541, 8, !dbg !394
  store i32 %547, ptr %540, align 8, !dbg !394
  br label %552, !dbg !394

548:                                              ; preds = %538
  %549 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 2, !dbg !394
  %550 = load ptr, ptr %549, align 8, !dbg !394
  %551 = getelementptr i8, ptr %550, i32 8, !dbg !394
  store ptr %551, ptr %549, align 8, !dbg !394
  br label %552, !dbg !394

552:                                              ; preds = %548, %543
  %553 = phi ptr [ %546, %543 ], [ %550, %548 ], !dbg !394
  %554 = load ptr, ptr %553, align 8, !dbg !394
  store ptr %554, ptr %14, align 8, !dbg !395
  %555 = load ptr, ptr %5, align 8, !dbg !396
  %556 = load ptr, ptr %6, align 8, !dbg !397
  %557 = load i32, ptr %10, align 4, !dbg !398
  %558 = sext i32 %557 to i64, !dbg !398
  %559 = load ptr, ptr %14, align 8, !dbg !399
  %560 = ptrtoint ptr %559 to i64, !dbg !400
  call void @kprint(ptr noundef %555, ptr noundef %556, i8 noundef signext 48, i64 noundef %558, i64 noundef 16, i32 noundef 0, i64 noundef %560, i32 noundef 16, i32 noundef 0), !dbg !401
  br label %590, !dbg !402

561:                                              ; preds = %130
  %562 = load ptr, ptr %8, align 8, !dbg !403
  %563 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 0, !dbg !403
  %564 = load i32, ptr %563, align 8, !dbg !403
  %565 = icmp ule i32 %564, 40, !dbg !403
  br i1 %565, label %566, label %571, !dbg !403

566:                                              ; preds = %561
  %567 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 3, !dbg !403
  %568 = load ptr, ptr %567, align 8, !dbg !403
  %569 = getelementptr i8, ptr %568, i32 %564, !dbg !403
  %570 = add i32 %564, 8, !dbg !403
  store i32 %570, ptr %563, align 8, !dbg !403
  br label %575, !dbg !403

571:                                              ; preds = %561
  %572 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 2, !dbg !403
  %573 = load ptr, ptr %572, align 8, !dbg !403
  %574 = getelementptr i8, ptr %573, i32 8, !dbg !403
  store ptr %574, ptr %572, align 8, !dbg !403
  br label %575, !dbg !403

575:                                              ; preds = %571, %566
  %576 = phi ptr [ %569, %566 ], [ %573, %571 ], !dbg !403
  %577 = load ptr, ptr %576, align 8, !dbg !403
  store ptr %577, ptr %14, align 8, !dbg !404
  %578 = load ptr, ptr %5, align 8, !dbg !405
  %579 = load ptr, ptr %6, align 8, !dbg !406
  %580 = load i8, ptr %9, align 1, !dbg !407
  %581 = load i32, ptr %10, align 4, !dbg !408
  %582 = load ptr, ptr %14, align 8, !dbg !409
  call void @kprints(ptr noundef %578, ptr noundef %579, i8 noundef signext %580, i32 noundef %581, ptr noundef %582), !dbg !410
  br label %590, !dbg !411

583:                                              ; preds = %130
  %584 = load ptr, ptr %5, align 8, !dbg !412
  %585 = load ptr, ptr %6, align 8, !dbg !413
  call void @kputchar(ptr noundef %584, ptr noundef %585, i8 noundef signext 37), !dbg !414
  %586 = load ptr, ptr %5, align 8, !dbg !415
  %587 = load ptr, ptr %6, align 8, !dbg !416
  %588 = load ptr, ptr %7, align 8, !dbg !417
  %589 = load i8, ptr %588, align 1, !dbg !418
  call void @kputchar(ptr noundef %586, ptr noundef %587, i8 noundef signext %589), !dbg !419
  br label %590, !dbg !420

590:                                              ; preds = %583, %575, %552, %529, %430, %336, %242, %153, %134
  %591 = load i32, ptr %11, align 4, !dbg !421
  br label %592

592:                                              ; preds = %590, %25
  br label %593, !dbg !422

593:                                              ; preds = %592
  %594 = load ptr, ptr %7, align 8, !dbg !423
  %595 = getelementptr inbounds i8, ptr %594, i32 1, !dbg !423
  store ptr %595, ptr %7, align 8, !dbg !423
  br label %15, !dbg !424, !llvm.loop !425

596:                                              ; preds = %15
  ret i32 0, !dbg !427
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @write(ptr noundef %0, i8 noundef signext %1) #0 !dbg !428 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !429, metadata !DIExpression()), !dbg !430
  store i8 %1, ptr %4, align 1
  call void @llvm.dbg.declare(metadata ptr %4, metadata !431, metadata !DIExpression()), !dbg !432
  %5 = load ptr, ptr %3, align 8, !dbg !433
  %6 = load i8, ptr %4, align 1, !dbg !434
  %7 = sext i8 %6 to i32, !dbg !434
  %8 = call i32 @putchar(i32 noundef %7), !dbg !435
  ret void, !dbg !436
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !437 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !441, metadata !DIExpression()), !dbg !442
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !443, metadata !DIExpression()), !dbg !444
  %6 = load i32, ptr %4, align 4, !dbg !445
  %7 = load ptr, ptr %5, align 8, !dbg !446
  call void (ptr, ...) @kprintf(ptr noundef @.str, ptr noundef @.str.1, i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5, i32 noundef 6, i32 noundef 7, i32 noundef 8, i32 noundef 9, i32 noundef 10), !dbg !447
  ret i32 0, !dbg !448
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @kprint(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i64 noundef %3, i64 noundef %4, i32 noundef %5, i64 noundef %6, i32 noundef %7, i32 noundef %8) #0 !dbg !449 {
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
  call void @llvm.dbg.declare(metadata ptr %10, metadata !454, metadata !DIExpression()), !dbg !455
  store ptr %1, ptr %11, align 8
  call void @llvm.dbg.declare(metadata ptr %11, metadata !456, metadata !DIExpression()), !dbg !457
  store i8 %2, ptr %12, align 1
  call void @llvm.dbg.declare(metadata ptr %12, metadata !458, metadata !DIExpression()), !dbg !459
  store i64 %3, ptr %13, align 8
  call void @llvm.dbg.declare(metadata ptr %13, metadata !460, metadata !DIExpression()), !dbg !461
  store i64 %4, ptr %14, align 8
  call void @llvm.dbg.declare(metadata ptr %14, metadata !462, metadata !DIExpression()), !dbg !463
  store i32 %5, ptr %15, align 4
  call void @llvm.dbg.declare(metadata ptr %15, metadata !464, metadata !DIExpression()), !dbg !465
  store i64 %6, ptr %16, align 8
  call void @llvm.dbg.declare(metadata ptr %16, metadata !466, metadata !DIExpression()), !dbg !467
  store i32 %7, ptr %17, align 4
  call void @llvm.dbg.declare(metadata ptr %17, metadata !468, metadata !DIExpression()), !dbg !469
  store i32 %8, ptr %18, align 4
  call void @llvm.dbg.declare(metadata ptr %18, metadata !470, metadata !DIExpression()), !dbg !471
  call void @llvm.dbg.declare(metadata ptr %19, metadata !472, metadata !DIExpression()), !dbg !473
  call void @llvm.dbg.declare(metadata ptr %20, metadata !474, metadata !DIExpression()), !dbg !478
  call void @llvm.dbg.declare(metadata ptr %21, metadata !479, metadata !DIExpression()), !dbg !480
  %22 = load i64, ptr %13, align 8, !dbg !481
  %23 = load i32, ptr %15, align 4, !dbg !482
  %24 = icmp ne i32 %23, 0, !dbg !482
  br i1 %24, label %25, label %63, !dbg !484

25:                                               ; preds = %9
  %26 = load i64, ptr %16, align 8, !dbg !485
  %27 = icmp slt i64 %26, 0, !dbg !488
  br i1 %27, label %28, label %37, !dbg !489

28:                                               ; preds = %25
  store i8 45, ptr %19, align 1, !dbg !490
  %29 = load i64, ptr %16, align 8, !dbg !492
  %30 = sub nsw i64 0, %29, !dbg !493
  store i64 %30, ptr %16, align 8, !dbg !494
  %31 = load i64, ptr %13, align 8, !dbg !495
  %32 = icmp ult i64 0, %31, !dbg !497
  br i1 %32, label %33, label %36, !dbg !498

33:                                               ; preds = %28
  %34 = load i64, ptr %13, align 8, !dbg !499
  %35 = add i64 %34, -1, !dbg !499
  store i64 %35, ptr %13, align 8, !dbg !499
  br label %36, !dbg !501

36:                                               ; preds = %33, %28
  br label %62, !dbg !502

37:                                               ; preds = %25
  %38 = load i8, ptr %12, align 1, !dbg !503
  %39 = sext i8 %38 to i32, !dbg !503
  %40 = icmp eq i32 %39, 43, !dbg !505
  br i1 %40, label %41, label %48, !dbg !506

41:                                               ; preds = %37
  store i8 43, ptr %19, align 1, !dbg !507
  %42 = load i64, ptr %13, align 8, !dbg !509
  %43 = icmp ult i64 0, %42, !dbg !511
  br i1 %43, label %44, label %47, !dbg !512

44:                                               ; preds = %41
  %45 = load i64, ptr %13, align 8, !dbg !513
  %46 = add i64 %45, -1, !dbg !513
  store i64 %46, ptr %13, align 8, !dbg !513
  br label %47, !dbg !515

47:                                               ; preds = %44, %41
  br label %61, !dbg !516

48:                                               ; preds = %37
  %49 = load i8, ptr %12, align 1, !dbg !517
  %50 = sext i8 %49 to i32, !dbg !517
  %51 = icmp eq i32 %50, 32, !dbg !519
  br i1 %51, label %52, label %59, !dbg !520

52:                                               ; preds = %48
  store i8 32, ptr %19, align 1, !dbg !521
  %53 = load i64, ptr %13, align 8, !dbg !523
  %54 = icmp ult i64 0, %53, !dbg !525
  br i1 %54, label %55, label %58, !dbg !526

55:                                               ; preds = %52
  %56 = load i64, ptr %13, align 8, !dbg !527
  %57 = add i64 %56, -1, !dbg !527
  store i64 %57, ptr %13, align 8, !dbg !527
  br label %58, !dbg !529

58:                                               ; preds = %55, %52
  br label %60, !dbg !530

59:                                               ; preds = %48
  store i8 0, ptr %19, align 1, !dbg !531
  br label %60

60:                                               ; preds = %59, %58
  br label %61

61:                                               ; preds = %60, %47
  br label %62

62:                                               ; preds = %61, %36
  br label %64, !dbg !533

63:                                               ; preds = %9
  store i8 0, ptr %19, align 1, !dbg !534
  br label %64

64:                                               ; preds = %63, %62
  %65 = load i64, ptr %16, align 8, !dbg !536
  %66 = icmp eq i64 %65, 0, !dbg !538
  br i1 %66, label %67, label %70, !dbg !539

67:                                               ; preds = %64
  %68 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !540
  %69 = call ptr @strcpy(ptr noundef %68, ptr noundef @.str.2) #6, !dbg !542
  br label %76, !dbg !543

70:                                               ; preds = %64
  %71 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !544
  %72 = load i64, ptr %16, align 8, !dbg !546
  %73 = load i32, ptr %17, align 4, !dbg !547
  %74 = load i32, ptr %18, align 4, !dbg !548
  %75 = call ptr @do_print(ptr noundef %71, i64 noundef %72, i32 noundef %73, i32 noundef %74), !dbg !549
  br label %76

76:                                               ; preds = %70, %67
  %77 = load i64, ptr %14, align 8, !dbg !550
  %78 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !552
  %79 = call i64 @strlen(ptr noundef %78) #7, !dbg !553
  %80 = icmp ult i64 %77, %79, !dbg !554
  br i1 %80, label %81, label %84, !dbg !555

81:                                               ; preds = %76
  %82 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !556
  %83 = call i64 @strlen(ptr noundef %82) #7, !dbg !558
  store i64 %83, ptr %14, align 8, !dbg !559
  br label %84, !dbg !560

84:                                               ; preds = %81, %76
  %85 = load i64, ptr %13, align 8, !dbg !561
  %86 = load i64, ptr %14, align 8, !dbg !563
  %87 = icmp ult i64 %85, %86, !dbg !564
  br i1 %87, label %88, label %90, !dbg !565

88:                                               ; preds = %84
  %89 = load i64, ptr %14, align 8, !dbg !566
  store i64 %89, ptr %13, align 8, !dbg !568
  br label %90, !dbg !569

90:                                               ; preds = %88, %84
  %91 = load i8, ptr %12, align 1, !dbg !570
  %92 = sext i8 %91 to i32, !dbg !570
  %93 = icmp ne i32 %92, 45, !dbg !572
  br i1 %93, label %94, label %141, !dbg !573

94:                                               ; preds = %90
  %95 = load i8, ptr %12, align 1, !dbg !574
  %96 = sext i8 %95 to i32, !dbg !574
  %97 = icmp eq i32 %96, 48, !dbg !577
  br i1 %97, label %98, label %119, !dbg !578

98:                                               ; preds = %94
  store i64 0, ptr %21, align 8, !dbg !579
  br label %99, !dbg !582

99:                                               ; preds = %108, %98
  %100 = load i64, ptr %21, align 8, !dbg !583
  %101 = load i64, ptr %13, align 8, !dbg !585
  %102 = load i64, ptr %14, align 8, !dbg !586
  %103 = sub i64 %101, %102, !dbg !587
  %104 = icmp ult i64 %100, %103, !dbg !588
  br i1 %104, label %105, label %111, !dbg !589

105:                                              ; preds = %99
  %106 = load ptr, ptr %10, align 8, !dbg !590
  %107 = load ptr, ptr %11, align 8, !dbg !592
  call void @kputchar(ptr noundef %106, ptr noundef %107, i8 noundef signext 48), !dbg !593
  br label %108, !dbg !594

108:                                              ; preds = %105
  %109 = load i64, ptr %21, align 8, !dbg !595
  %110 = add i64 %109, 1, !dbg !595
  store i64 %110, ptr %21, align 8, !dbg !595
  br label %99, !dbg !596, !llvm.loop !597

111:                                              ; preds = %99
  %112 = load i8, ptr %19, align 1, !dbg !599
  %113 = icmp ne i8 %112, 0, !dbg !599
  br i1 %113, label %114, label %118, !dbg !601

114:                                              ; preds = %111
  %115 = load ptr, ptr %10, align 8, !dbg !602
  %116 = load ptr, ptr %11, align 8, !dbg !604
  %117 = load i8, ptr %19, align 1, !dbg !605
  call void @kputchar(ptr noundef %115, ptr noundef %116, i8 noundef signext %117), !dbg !606
  br label %118, !dbg !607

118:                                              ; preds = %114, %111
  br label %140, !dbg !608

119:                                              ; preds = %94
  %120 = load i8, ptr %19, align 1, !dbg !609
  %121 = icmp ne i8 %120, 0, !dbg !609
  br i1 %121, label %122, label %126, !dbg !612

122:                                              ; preds = %119
  %123 = load ptr, ptr %10, align 8, !dbg !613
  %124 = load ptr, ptr %11, align 8, !dbg !615
  %125 = load i8, ptr %19, align 1, !dbg !616
  call void @kputchar(ptr noundef %123, ptr noundef %124, i8 noundef signext %125), !dbg !617
  br label %126, !dbg !618

126:                                              ; preds = %122, %119
  store i64 0, ptr %21, align 8, !dbg !619
  br label %127, !dbg !621

127:                                              ; preds = %136, %126
  %128 = load i64, ptr %21, align 8, !dbg !622
  %129 = load i64, ptr %13, align 8, !dbg !624
  %130 = load i64, ptr %14, align 8, !dbg !625
  %131 = sub i64 %129, %130, !dbg !626
  %132 = icmp ult i64 %128, %131, !dbg !627
  br i1 %132, label %133, label %139, !dbg !628

133:                                              ; preds = %127
  %134 = load ptr, ptr %10, align 8, !dbg !629
  %135 = load ptr, ptr %11, align 8, !dbg !631
  call void @kputchar(ptr noundef %134, ptr noundef %135, i8 noundef signext 32), !dbg !632
  br label %136, !dbg !633

136:                                              ; preds = %133
  %137 = load i64, ptr %21, align 8, !dbg !634
  %138 = add i64 %137, 1, !dbg !634
  store i64 %138, ptr %21, align 8, !dbg !634
  br label %127, !dbg !635, !llvm.loop !636

139:                                              ; preds = %127
  br label %140

140:                                              ; preds = %139, %118
  br label %141, !dbg !638

141:                                              ; preds = %140, %90
  store i64 0, ptr %21, align 8, !dbg !639
  br label %142, !dbg !641

142:                                              ; preds = %160, %141
  %143 = load i64, ptr %21, align 8, !dbg !642
  %144 = load i64, ptr %14, align 8, !dbg !644
  %145 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !645
  %146 = call i64 @strlen(ptr noundef %145) #7, !dbg !646
  %147 = sub i64 %144, %146, !dbg !647
  %148 = icmp ult i64 %143, %147, !dbg !648
  br i1 %148, label %149, label %163, !dbg !649

149:                                              ; preds = %142
  %150 = load i8, ptr %12, align 1, !dbg !650
  %151 = sext i8 %150 to i32, !dbg !650
  %152 = icmp eq i32 %151, 48, !dbg !653
  br i1 %152, label %153, label %156, !dbg !654

153:                                              ; preds = %149
  %154 = load ptr, ptr %10, align 8, !dbg !655
  %155 = load ptr, ptr %11, align 8, !dbg !657
  call void @kputchar(ptr noundef %154, ptr noundef %155, i8 noundef signext 48), !dbg !658
  br label %159, !dbg !659

156:                                              ; preds = %149
  %157 = load ptr, ptr %10, align 8, !dbg !660
  %158 = load ptr, ptr %11, align 8, !dbg !662
  call void @kputchar(ptr noundef %157, ptr noundef %158, i8 noundef signext 32), !dbg !663
  br label %159

159:                                              ; preds = %156, %153
  br label %160, !dbg !664

160:                                              ; preds = %159
  %161 = load i64, ptr %21, align 8, !dbg !665
  %162 = add i64 %161, 1, !dbg !665
  store i64 %162, ptr %21, align 8, !dbg !665
  br label %142, !dbg !666, !llvm.loop !667

163:                                              ; preds = %142
  store i64 0, ptr %21, align 8, !dbg !669
  br label %164, !dbg !671

164:                                              ; preds = %175, %163
  %165 = load i64, ptr %21, align 8, !dbg !672
  %166 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !674
  %167 = call i64 @strlen(ptr noundef %166) #7, !dbg !675
  %168 = icmp ult i64 %165, %167, !dbg !676
  br i1 %168, label %169, label %178, !dbg !677

169:                                              ; preds = %164
  %170 = load ptr, ptr %10, align 8, !dbg !678
  %171 = load ptr, ptr %11, align 8, !dbg !680
  %172 = load i64, ptr %21, align 8, !dbg !681
  %173 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 %172, !dbg !682
  %174 = load i8, ptr %173, align 1, !dbg !682
  call void @kputchar(ptr noundef %170, ptr noundef %171, i8 noundef signext %174), !dbg !683
  br label %175, !dbg !684

175:                                              ; preds = %169
  %176 = load i64, ptr %21, align 8, !dbg !685
  %177 = add i64 %176, 1, !dbg !685
  store i64 %177, ptr %21, align 8, !dbg !685
  br label %164, !dbg !686, !llvm.loop !687

178:                                              ; preds = %164
  %179 = load i8, ptr %12, align 1, !dbg !689
  %180 = sext i8 %179 to i32, !dbg !689
  %181 = icmp eq i32 %180, 45, !dbg !691
  br i1 %181, label %182, label %197, !dbg !692

182:                                              ; preds = %178
  store i64 0, ptr %21, align 8, !dbg !693
  br label %183, !dbg !696

183:                                              ; preds = %193, %182
  %184 = load i64, ptr %21, align 8, !dbg !697
  %185 = load i64, ptr %13, align 8, !dbg !699
  %186 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !700
  %187 = call i64 @strlen(ptr noundef %186) #7, !dbg !701
  %188 = sub i64 %185, %187, !dbg !702
  %189 = icmp ult i64 %184, %188, !dbg !703
  br i1 %189, label %190, label %196, !dbg !704

190:                                              ; preds = %183
  %191 = load ptr, ptr %10, align 8, !dbg !705
  %192 = load ptr, ptr %11, align 8, !dbg !707
  call void @kputchar(ptr noundef %191, ptr noundef %192, i8 noundef signext 32), !dbg !708
  br label %193, !dbg !709

193:                                              ; preds = %190
  %194 = load i64, ptr %21, align 8, !dbg !710
  %195 = add i64 %194, 1, !dbg !710
  store i64 %195, ptr %21, align 8, !dbg !710
  br label %183, !dbg !711, !llvm.loop !712

196:                                              ; preds = %183
  br label %197, !dbg !714

197:                                              ; preds = %196, %178
  ret void, !dbg !715
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @kprints(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i32 noundef %3, ptr noundef %4) #0 !dbg !716 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !719, metadata !DIExpression()), !dbg !720
  store ptr %1, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !721, metadata !DIExpression()), !dbg !722
  store i8 %2, ptr %8, align 1
  call void @llvm.dbg.declare(metadata ptr %8, metadata !723, metadata !DIExpression()), !dbg !724
  store i32 %3, ptr %9, align 4
  call void @llvm.dbg.declare(metadata ptr %9, metadata !725, metadata !DIExpression()), !dbg !726
  store ptr %4, ptr %10, align 8
  call void @llvm.dbg.declare(metadata ptr %10, metadata !727, metadata !DIExpression()), !dbg !728
  call void @llvm.dbg.declare(metadata ptr %11, metadata !729, metadata !DIExpression()), !dbg !730
  %14 = load i32, ptr %9, align 4, !dbg !731
  %15 = sext i32 %14 to i64, !dbg !731
  %16 = load ptr, ptr %10, align 8, !dbg !732
  %17 = call i64 @strlen(ptr noundef %16) #7, !dbg !733
  %18 = sub i64 %15, %17, !dbg !734
  %19 = trunc i64 %18 to i32, !dbg !731
  store i32 %19, ptr %11, align 4, !dbg !730
  %20 = load i32, ptr %11, align 4, !dbg !735
  %21 = icmp slt i32 %20, 0, !dbg !737
  br i1 %21, label %22, label %23, !dbg !738

22:                                               ; preds = %5
  store i32 0, ptr %11, align 4, !dbg !739
  br label %23, !dbg !741

23:                                               ; preds = %22, %5
  %24 = load i8, ptr %8, align 1, !dbg !742
  %25 = sext i8 %24 to i32, !dbg !742
  %26 = icmp eq i32 %25, 43, !dbg !744
  br i1 %26, label %31, label %27, !dbg !745

27:                                               ; preds = %23
  %28 = load i8, ptr %8, align 1, !dbg !746
  %29 = sext i8 %28 to i32, !dbg !746
  %30 = icmp eq i32 %29, 0, !dbg !747
  br i1 %30, label %31, label %43, !dbg !748

31:                                               ; preds = %27, %23
  call void @llvm.dbg.declare(metadata ptr %12, metadata !749, metadata !DIExpression()), !dbg !752
  store i32 0, ptr %12, align 4, !dbg !752
  br label %32, !dbg !753

32:                                               ; preds = %39, %31
  %33 = load i32, ptr %12, align 4, !dbg !754
  %34 = load i32, ptr %11, align 4, !dbg !756
  %35 = icmp slt i32 %33, %34, !dbg !757
  br i1 %35, label %36, label %42, !dbg !758

36:                                               ; preds = %32
  %37 = load ptr, ptr %6, align 8, !dbg !759
  %38 = load ptr, ptr %7, align 8, !dbg !761
  call void @kputchar(ptr noundef %37, ptr noundef %38, i8 noundef signext 32), !dbg !762
  br label %39, !dbg !763

39:                                               ; preds = %36
  %40 = load i32, ptr %12, align 4, !dbg !764
  %41 = add nsw i32 %40, 1, !dbg !764
  store i32 %41, ptr %12, align 4, !dbg !764
  br label %32, !dbg !765, !llvm.loop !766

42:                                               ; preds = %32
  br label %43, !dbg !768

43:                                               ; preds = %42, %27
  br label %44, !dbg !769

44:                                               ; preds = %54, %43
  %45 = load ptr, ptr %10, align 8, !dbg !770
  %46 = load i8, ptr %45, align 1, !dbg !773
  %47 = sext i8 %46 to i32, !dbg !773
  %48 = icmp ne i32 %47, 0, !dbg !774
  br i1 %48, label %49, label %57, !dbg !775

49:                                               ; preds = %44
  %50 = load ptr, ptr %6, align 8, !dbg !776
  %51 = load ptr, ptr %7, align 8, !dbg !778
  %52 = load ptr, ptr %10, align 8, !dbg !779
  %53 = load i8, ptr %52, align 1, !dbg !780
  call void @kputchar(ptr noundef %50, ptr noundef %51, i8 noundef signext %53), !dbg !781
  br label %54, !dbg !782

54:                                               ; preds = %49
  %55 = load ptr, ptr %10, align 8, !dbg !783
  %56 = getelementptr inbounds i8, ptr %55, i32 1, !dbg !783
  store ptr %56, ptr %10, align 8, !dbg !783
  br label %44, !dbg !784, !llvm.loop !785

57:                                               ; preds = %44
  %58 = load i8, ptr %8, align 1, !dbg !787
  %59 = sext i8 %58 to i32, !dbg !787
  %60 = icmp eq i32 %59, 45, !dbg !789
  br i1 %60, label %61, label %73, !dbg !790

61:                                               ; preds = %57
  call void @llvm.dbg.declare(metadata ptr %13, metadata !791, metadata !DIExpression()), !dbg !794
  store i32 0, ptr %13, align 4, !dbg !794
  br label %62, !dbg !795

62:                                               ; preds = %69, %61
  %63 = load i32, ptr %13, align 4, !dbg !796
  %64 = load i32, ptr %11, align 4, !dbg !798
  %65 = icmp slt i32 %63, %64, !dbg !799
  br i1 %65, label %66, label %72, !dbg !800

66:                                               ; preds = %62
  %67 = load ptr, ptr %6, align 8, !dbg !801
  %68 = load ptr, ptr %7, align 8, !dbg !803
  call void @kputchar(ptr noundef %67, ptr noundef %68, i8 noundef signext 32), !dbg !804
  br label %69, !dbg !805

69:                                               ; preds = %66
  %70 = load i32, ptr %13, align 4, !dbg !806
  %71 = add nsw i32 %70, 1, !dbg !806
  store i32 %71, ptr %13, align 4, !dbg !806
  br label %62, !dbg !807, !llvm.loop !808

72:                                               ; preds = %62
  br label %73, !dbg !810

73:                                               ; preds = %72, %57
  ret void, !dbg !811
}

; Function Attrs: nounwind
declare ptr @strcpy(ptr noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @do_print(ptr noundef %0, i64 noundef %1, i32 noundef %2, i32 noundef %3) #0 !dbg !19 {
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !812, metadata !DIExpression()), !dbg !813
  store i64 %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !814, metadata !DIExpression()), !dbg !815
  store i32 %2, ptr %7, align 4
  call void @llvm.dbg.declare(metadata ptr %7, metadata !816, metadata !DIExpression()), !dbg !817
  store i32 %3, ptr %8, align 4
  call void @llvm.dbg.declare(metadata ptr %8, metadata !818, metadata !DIExpression()), !dbg !819
  %9 = load i64, ptr %6, align 8, !dbg !820
  %10 = icmp ne i64 %9, 0, !dbg !822
  br i1 %10, label %11, label %41, !dbg !823

11:                                               ; preds = %4
  %12 = load ptr, ptr %5, align 8, !dbg !824
  %13 = load i64, ptr %6, align 8, !dbg !826
  %14 = load i32, ptr %7, align 4, !dbg !827
  %15 = zext i32 %14 to i64, !dbg !827
  %16 = udiv i64 %13, %15, !dbg !828
  %17 = load i32, ptr %7, align 4, !dbg !829
  %18 = load i32, ptr %8, align 4, !dbg !830
  %19 = call ptr @do_print(ptr noundef %12, i64 noundef %16, i32 noundef %17, i32 noundef %18), !dbg !831
  store ptr %19, ptr %5, align 8, !dbg !832
  %20 = load i32, ptr %8, align 4, !dbg !833
  %21 = icmp ne i32 %20, 0, !dbg !833
  br i1 %21, label %22, label %31, !dbg !835

22:                                               ; preds = %11
  %23 = load i64, ptr %6, align 8, !dbg !836
  %24 = load i32, ptr %7, align 4, !dbg !838
  %25 = zext i32 %24 to i64, !dbg !838
  %26 = urem i64 %23, %25, !dbg !839
  %27 = getelementptr inbounds [17 x i8], ptr @do_print.DIGIT_UPPER, i64 0, i64 %26, !dbg !840
  %28 = load i8, ptr %27, align 1, !dbg !840
  %29 = load ptr, ptr %5, align 8, !dbg !841
  %30 = getelementptr inbounds i8, ptr %29, i32 1, !dbg !841
  store ptr %30, ptr %5, align 8, !dbg !841
  store i8 %28, ptr %29, align 1, !dbg !842
  br label %40, !dbg !843

31:                                               ; preds = %11
  %32 = load i64, ptr %6, align 8, !dbg !844
  %33 = load i32, ptr %7, align 4, !dbg !846
  %34 = zext i32 %33 to i64, !dbg !846
  %35 = urem i64 %32, %34, !dbg !847
  %36 = getelementptr inbounds [17 x i8], ptr @do_print.DIGIT, i64 0, i64 %35, !dbg !848
  %37 = load i8, ptr %36, align 1, !dbg !848
  %38 = load ptr, ptr %5, align 8, !dbg !849
  %39 = getelementptr inbounds i8, ptr %38, i32 1, !dbg !849
  store ptr %39, ptr %5, align 8, !dbg !849
  store i8 %37, ptr %38, align 1, !dbg !850
  br label %40

40:                                               ; preds = %31, %22
  br label %41, !dbg !851

41:                                               ; preds = %40, %4
  %42 = load ptr, ptr %5, align 8, !dbg !852
  store i8 0, ptr %42, align 1, !dbg !853
  %43 = load ptr, ptr %5, align 8, !dbg !854
  ret ptr %43, !dbg !855
}

; Function Attrs: nounwind willreturn memory(read)
declare i64 @strlen(ptr noundef) #4

declare i32 @putchar(i32 noundef) #5

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }
attributes #3 = { nounwind "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nounwind willreturn memory(read) "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { "frame-pointer"="all" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { nounwind }
attributes #7 = { nounwind willreturn memory(read) }

!llvm.dbg.cu = !{!26}
!llvm.module.flags = !{!40, !41, !42, !43, !44, !45, !46}
!llvm.ident = !{!47}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 311, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "jitty_printf/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "ea5621a1036a3115a1637fcd4bd9c13e")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 448, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 56)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 311, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 96, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 12)
!12 = !DIGlobalVariableExpression(var: !13, expr: !DIExpression())
!13 = distinct !DIGlobalVariable(scope: null, file: !2, line: 62, type: !14, isLocal: true, isDefinition: true)
!14 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 16, elements: !15)
!15 = !{!16}
!16 = !DISubrange(count: 2)
!17 = !DIGlobalVariableExpression(var: !18, expr: !DIExpression())
!18 = distinct !DIGlobalVariable(name: "DIGIT", scope: !19, file: !2, line: 11, type: !35, isLocal: true, isDefinition: true)
!19 = distinct !DISubprogram(name: "do_print", scope: !2, file: !2, line: 10, type: !20, scopeLine: 10, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!20 = !DISubroutineType(types: !21)
!21 = !{!22, !22, !23, !24, !25}
!22 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!23 = !DIBasicType(name: "unsigned long long", size: 64, encoding: DW_ATE_unsigned)
!24 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !27, globals: !32, splitDebugInlining: false, nameTableKind: None)
!27 = !{!28, !4, !29, !30, !31, !23, !24}
!28 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!29 = !DIBasicType(name: "unsigned short", size: 16, encoding: DW_ATE_unsigned)
!30 = !DIBasicType(name: "short", size: 16, encoding: DW_ATE_signed)
!31 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!32 = !{!0, !7, !12, !17, !33}
!33 = !DIGlobalVariableExpression(var: !34, expr: !DIExpression())
!34 = distinct !DIGlobalVariable(name: "DIGIT_UPPER", scope: !19, file: !2, line: 12, type: !35, isLocal: true, isDefinition: true)
!35 = !DICompositeType(tag: DW_TAG_array_type, baseType: !36, size: 136, elements: !37)
!36 = !DIDerivedType(tag: DW_TAG_const_type, baseType: !4)
!37 = !{!38}
!38 = !DISubrange(count: 17)
!39 = !{}
!40 = !{i32 7, !"Dwarf Version", i32 5}
!41 = !{i32 2, !"Debug Info Version", i32 3}
!42 = !{i32 1, !"wchar_size", i32 4}
!43 = !{i32 8, !"PIC Level", i32 2}
!44 = !{i32 7, !"PIE Level", i32 2}
!45 = !{i32 7, !"uwtable", i32 2}
!46 = !{i32 7, !"frame-pointer", i32 2}
!47 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!48 = distinct !DISubprogram(name: "kputchar", scope: !2, file: !2, line: 6, type: !49, scopeLine: 6, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!49 = !DISubroutineType(types: !50)
!50 = !{null, !51, !28, !4}
!51 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !52, size: 64)
!52 = !DISubroutineType(types: !53)
!53 = !{null, !28, !4}
!54 = !DILocalVariable(name: "out", arg: 1, scope: !48, file: !2, line: 6, type: !51)
!55 = !DILocation(line: 6, column: 22, scope: !48)
!56 = !DILocalVariable(name: "state", arg: 2, scope: !48, file: !2, line: 6, type: !28)
!57 = !DILocation(line: 6, column: 55, scope: !48)
!58 = !DILocalVariable(name: "c", arg: 3, scope: !48, file: !2, line: 6, type: !4)
!59 = !DILocation(line: 6, column: 67, scope: !48)
!60 = !DILocation(line: 7, column: 2, scope: !48)
!61 = !DILocation(line: 7, column: 6, scope: !48)
!62 = !DILocation(line: 7, column: 13, scope: !48)
!63 = !DILocation(line: 8, column: 1, scope: !48)
!64 = distinct !DISubprogram(name: "kprintf", scope: !2, file: !2, line: 298, type: !65, scopeLine: 298, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!65 = !DISubroutineType(types: !66)
!66 = !{null, !67, null}
!67 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !36, size: 64)
!68 = !DILocalVariable(name: "fmt", arg: 1, scope: !64, file: !2, line: 298, type: !67)
!69 = !DILocation(line: 298, column: 26, scope: !64)
!70 = !DILocalVariable(name: "args", scope: !64, file: !2, line: 299, type: !71)
!71 = !DIDerivedType(tag: DW_TAG_typedef, name: "va_list", file: !72, line: 57, baseType: !73)
!72 = !DIFile(filename: "/usr/include/stdio.h", directory: "", checksumkind: CSK_MD5, checksum: "1737dfad03570987edca7e059644f741")
!73 = !DIDerivedType(tag: DW_TAG_typedef, name: "__gnuc_va_list", file: !74, line: 12, baseType: !75)
!74 = !DIFile(filename: "./include/__stdarg___gnuc_va_list.h", directory: "", checksumkind: CSK_MD5, checksum: "edb3f2eab991638e4dc94f6e55e3530f")
!75 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !2, baseType: !76)
!76 = !DICompositeType(tag: DW_TAG_array_type, baseType: !77, size: 192, elements: !83)
!77 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !78)
!78 = !{!79, !80, !81, !82}
!79 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !77, file: !2, line: 299, baseType: !24, size: 32)
!80 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !77, file: !2, line: 299, baseType: !24, size: 32, offset: 32)
!81 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !77, file: !2, line: 299, baseType: !28, size: 64, offset: 64)
!82 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !77, file: !2, line: 299, baseType: !28, size: 64, offset: 128)
!83 = !{!84}
!84 = !DISubrange(count: 1)
!85 = !DILocation(line: 299, column: 10, scope: !64)
!86 = !DILocation(line: 301, column: 2, scope: !64)
!87 = !DILocation(line: 303, column: 26, scope: !64)
!88 = !DILocation(line: 303, column: 31, scope: !64)
!89 = !DILocation(line: 303, column: 2, scope: !64)
!90 = !DILocation(line: 305, column: 2, scope: !64)
!91 = !DILocation(line: 306, column: 1, scope: !64)
!92 = distinct !DISubprogram(name: "do_vprintf", scope: !2, file: !2, line: 139, type: !93, scopeLine: 139, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!93 = !DISubroutineType(types: !94)
!94 = !{!25, !51, !28, !67, !95}
!95 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !77, size: 64)
!96 = !DILocalVariable(name: "func", arg: 1, scope: !92, file: !2, line: 139, type: !51)
!97 = !DILocation(line: 139, column: 30, scope: !92)
!98 = !DILocalVariable(name: "state", arg: 2, scope: !92, file: !2, line: 139, type: !28)
!99 = !DILocation(line: 139, column: 64, scope: !92)
!100 = !DILocalVariable(name: "fmt", arg: 3, scope: !92, file: !2, line: 139, type: !67)
!101 = !DILocation(line: 139, column: 83, scope: !92)
!102 = !DILocalVariable(name: "args", arg: 4, scope: !92, file: !2, line: 139, type: !95)
!103 = !DILocation(line: 139, column: 96, scope: !92)
!104 = !DILocalVariable(name: "flag", scope: !92, file: !2, line: 140, type: !4)
!105 = !DILocation(line: 140, column: 7, scope: !92)
!106 = !DILocalVariable(name: "width", scope: !92, file: !2, line: 141, type: !25)
!107 = !DILocation(line: 141, column: 6, scope: !92)
!108 = !DILocalVariable(name: "precision", scope: !92, file: !2, line: 142, type: !25)
!109 = !DILocation(line: 142, column: 6, scope: !92)
!110 = !DILocalVariable(name: "modifier", scope: !92, file: !2, line: 143, type: !4)
!111 = !DILocation(line: 143, column: 7, scope: !92)
!112 = !DILocalVariable(name: "val", scope: !92, file: !2, line: 144, type: !113)
!113 = !DIBasicType(name: "long long", size: 64, encoding: DW_ATE_signed)
!114 = !DILocation(line: 144, column: 12, scope: !92)
!115 = !DILocalVariable(name: "p", scope: !92, file: !2, line: 145, type: !67)
!116 = !DILocation(line: 145, column: 14, scope: !92)
!117 = !DILocation(line: 147, column: 2, scope: !92)
!118 = !DILocation(line: 147, column: 11, scope: !119)
!119 = distinct !DILexicalBlock(scope: !120, file: !2, line: 147, column: 2)
!120 = distinct !DILexicalBlock(scope: !92, file: !2, line: 147, column: 2)
!121 = !DILocation(line: 147, column: 10, scope: !119)
!122 = !DILocation(line: 147, column: 15, scope: !119)
!123 = !DILocation(line: 147, column: 2, scope: !120)
!124 = !DILocation(line: 148, column: 8, scope: !125)
!125 = distinct !DILexicalBlock(scope: !126, file: !2, line: 148, column: 7)
!126 = distinct !DILexicalBlock(scope: !119, file: !2, line: 147, column: 31)
!127 = !DILocation(line: 148, column: 7, scope: !125)
!128 = !DILocation(line: 148, column: 12, scope: !125)
!129 = !DILocation(line: 148, column: 7, scope: !126)
!130 = !DILocation(line: 149, column: 13, scope: !131)
!131 = distinct !DILexicalBlock(scope: !125, file: !2, line: 148, column: 20)
!132 = !DILocation(line: 149, column: 19, scope: !131)
!133 = !DILocation(line: 149, column: 27, scope: !131)
!134 = !DILocation(line: 149, column: 26, scope: !131)
!135 = !DILocation(line: 149, column: 4, scope: !131)
!136 = !DILocation(line: 151, column: 3, scope: !131)
!137 = !DILocation(line: 153, column: 7, scope: !138)
!138 = distinct !DILexicalBlock(scope: !125, file: !2, line: 151, column: 10)
!139 = !DILocation(line: 156, column: 13, scope: !138)
!140 = !DILocation(line: 156, column: 12, scope: !138)
!141 = !DILocation(line: 156, column: 4, scope: !138)
!142 = !DILocation(line: 161, column: 13, scope: !143)
!143 = distinct !DILexicalBlock(scope: !138, file: !2, line: 156, column: 18)
!144 = !DILocation(line: 161, column: 12, scope: !143)
!145 = !DILocation(line: 161, column: 10, scope: !143)
!146 = !DILocation(line: 162, column: 8, scope: !143)
!147 = !DILocation(line: 163, column: 5, scope: !143)
!148 = !DILocation(line: 165, column: 10, scope: !143)
!149 = !DILocation(line: 166, column: 5, scope: !143)
!150 = !DILocation(line: 170, column: 16, scope: !151)
!151 = distinct !DILexicalBlock(scope: !138, file: !2, line: 170, column: 8)
!152 = !DILocation(line: 170, column: 15, scope: !151)
!153 = !DILocation(line: 170, column: 12, scope: !151)
!154 = !DILocation(line: 170, column: 20, scope: !151)
!155 = !DILocation(line: 170, column: 24, scope: !151)
!156 = !DILocation(line: 170, column: 23, scope: !151)
!157 = !DILocation(line: 170, column: 28, scope: !151)
!158 = !DILocation(line: 170, column: 8, scope: !138)
!159 = !DILocation(line: 171, column: 11, scope: !160)
!160 = distinct !DILexicalBlock(scope: !151, file: !2, line: 170, column: 36)
!161 = !DILocation(line: 172, column: 5, scope: !160)
!162 = !DILocation(line: 172, column: 20, scope: !160)
!163 = !DILocation(line: 172, column: 19, scope: !160)
!164 = !DILocation(line: 172, column: 16, scope: !160)
!165 = !DILocation(line: 172, column: 24, scope: !160)
!166 = !DILocation(line: 172, column: 28, scope: !160)
!167 = !DILocation(line: 172, column: 27, scope: !160)
!168 = !DILocation(line: 172, column: 32, scope: !160)
!169 = !DILocation(line: 0, scope: !160)
!170 = !DILocation(line: 173, column: 12, scope: !171)
!171 = distinct !DILexicalBlock(scope: !160, file: !2, line: 172, column: 40)
!172 = !DILocation(line: 174, column: 16, scope: !171)
!173 = !DILocation(line: 174, column: 15, scope: !171)
!174 = !DILocation(line: 174, column: 20, scope: !171)
!175 = !DILocation(line: 174, column: 12, scope: !171)
!176 = !DILocation(line: 175, column: 9, scope: !171)
!177 = distinct !{!177, !161, !178, !179}
!178 = !DILocation(line: 176, column: 5, scope: !160)
!179 = !{!"llvm.loop.mustprogress"}
!180 = !DILocation(line: 178, column: 4, scope: !160)
!181 = !DILocation(line: 179, column: 11, scope: !182)
!182 = distinct !DILexicalBlock(scope: !151, file: !2, line: 178, column: 11)
!183 = !DILocation(line: 183, column: 9, scope: !184)
!184 = distinct !DILexicalBlock(scope: !138, file: !2, line: 183, column: 8)
!185 = !DILocation(line: 183, column: 8, scope: !184)
!186 = !DILocation(line: 183, column: 13, scope: !184)
!187 = !DILocation(line: 183, column: 8, scope: !138)
!188 = !DILocation(line: 184, column: 8, scope: !189)
!189 = distinct !DILexicalBlock(scope: !184, file: !2, line: 183, column: 21)
!190 = !DILocation(line: 185, column: 15, scope: !189)
!191 = !DILocation(line: 186, column: 5, scope: !189)
!192 = !DILocation(line: 186, column: 20, scope: !189)
!193 = !DILocation(line: 186, column: 19, scope: !189)
!194 = !DILocation(line: 186, column: 16, scope: !189)
!195 = !DILocation(line: 186, column: 24, scope: !189)
!196 = !DILocation(line: 186, column: 28, scope: !189)
!197 = !DILocation(line: 186, column: 27, scope: !189)
!198 = !DILocation(line: 186, column: 32, scope: !189)
!199 = !DILocation(line: 0, scope: !189)
!200 = !DILocation(line: 187, column: 16, scope: !201)
!201 = distinct !DILexicalBlock(scope: !189, file: !2, line: 186, column: 40)
!202 = !DILocation(line: 188, column: 20, scope: !201)
!203 = !DILocation(line: 188, column: 19, scope: !201)
!204 = !DILocation(line: 188, column: 24, scope: !201)
!205 = !DILocation(line: 188, column: 16, scope: !201)
!206 = !DILocation(line: 189, column: 9, scope: !201)
!207 = distinct !{!207, !191, !208, !179}
!208 = !DILocation(line: 190, column: 5, scope: !189)
!209 = !DILocation(line: 192, column: 4, scope: !189)
!210 = !DILocation(line: 193, column: 15, scope: !211)
!211 = distinct !DILexicalBlock(scope: !184, file: !2, line: 192, column: 11)
!212 = !DILocation(line: 197, column: 13, scope: !138)
!213 = !DILocation(line: 197, column: 12, scope: !138)
!214 = !DILocation(line: 197, column: 4, scope: !138)
!215 = !DILocation(line: 199, column: 14, scope: !216)
!216 = distinct !DILexicalBlock(scope: !138, file: !2, line: 197, column: 18)
!217 = !DILocation(line: 200, column: 8, scope: !216)
!218 = !DILocation(line: 201, column: 5, scope: !216)
!219 = !DILocation(line: 204, column: 14, scope: !216)
!220 = !DILocation(line: 205, column: 8, scope: !216)
!221 = !DILocation(line: 206, column: 10, scope: !222)
!222 = distinct !DILexicalBlock(scope: !216, file: !2, line: 206, column: 9)
!223 = !DILocation(line: 206, column: 9, scope: !222)
!224 = !DILocation(line: 206, column: 14, scope: !222)
!225 = !DILocation(line: 206, column: 9, scope: !216)
!226 = !DILocation(line: 207, column: 15, scope: !227)
!227 = distinct !DILexicalBlock(scope: !222, file: !2, line: 206, column: 22)
!228 = !DILocation(line: 208, column: 9, scope: !227)
!229 = !DILocation(line: 209, column: 5, scope: !227)
!230 = !DILocation(line: 210, column: 5, scope: !216)
!231 = !DILocation(line: 212, column: 14, scope: !216)
!232 = !DILocation(line: 213, column: 5, scope: !216)
!233 = !DILocation(line: 216, column: 13, scope: !138)
!234 = !DILocation(line: 216, column: 12, scope: !138)
!235 = !DILocation(line: 216, column: 4, scope: !138)
!236 = !DILocation(line: 218, column: 14, scope: !237)
!237 = distinct !DILexicalBlock(scope: !138, file: !2, line: 216, column: 18)
!238 = !DILocation(line: 218, column: 20, scope: !237)
!239 = !DILocation(line: 218, column: 5, scope: !237)
!240 = !DILocation(line: 219, column: 5, scope: !237)
!241 = !DILocation(line: 221, column: 14, scope: !237)
!242 = !DILocation(line: 221, column: 20, scope: !237)
!243 = !DILocation(line: 221, column: 34, scope: !237)
!244 = !DILocation(line: 221, column: 27, scope: !237)
!245 = !DILocation(line: 221, column: 5, scope: !237)
!246 = !DILocation(line: 222, column: 5, scope: !237)
!247 = !DILocation(line: 224, column: 9, scope: !248)
!248 = distinct !DILexicalBlock(scope: !237, file: !2, line: 224, column: 9)
!249 = !DILocation(line: 224, column: 18, scope: !248)
!250 = !DILocation(line: 224, column: 9, scope: !237)
!251 = !DILocation(line: 225, column: 12, scope: !252)
!252 = distinct !DILexicalBlock(scope: !248, file: !2, line: 224, column: 26)
!253 = !DILocation(line: 225, column: 10, scope: !252)
!254 = !DILocation(line: 226, column: 5, scope: !252)
!255 = !DILocation(line: 226, column: 16, scope: !256)
!256 = distinct !DILexicalBlock(scope: !248, file: !2, line: 226, column: 16)
!257 = !DILocation(line: 226, column: 25, scope: !256)
!258 = !DILocation(line: 226, column: 16, scope: !248)
!259 = !DILocation(line: 227, column: 12, scope: !260)
!260 = distinct !DILexicalBlock(scope: !256, file: !2, line: 226, column: 33)
!261 = !DILocation(line: 227, column: 10, scope: !260)
!262 = !DILocation(line: 228, column: 5, scope: !260)
!263 = !DILocation(line: 228, column: 16, scope: !264)
!264 = distinct !DILexicalBlock(scope: !256, file: !2, line: 228, column: 16)
!265 = !DILocation(line: 228, column: 25, scope: !264)
!266 = !DILocation(line: 228, column: 16, scope: !256)
!267 = !DILocation(line: 229, column: 29, scope: !268)
!268 = distinct !DILexicalBlock(scope: !264, file: !2, line: 228, column: 33)
!269 = !DILocation(line: 229, column: 12, scope: !268)
!270 = !DILocation(line: 229, column: 10, scope: !268)
!271 = !DILocation(line: 230, column: 5, scope: !268)
!272 = !DILocation(line: 231, column: 12, scope: !273)
!273 = distinct !DILexicalBlock(scope: !264, file: !2, line: 230, column: 12)
!274 = !DILocation(line: 231, column: 10, scope: !273)
!275 = !DILocation(line: 233, column: 12, scope: !237)
!276 = !DILocation(line: 233, column: 18, scope: !237)
!277 = !DILocation(line: 233, column: 25, scope: !237)
!278 = !DILocation(line: 233, column: 31, scope: !237)
!279 = !DILocation(line: 233, column: 38, scope: !237)
!280 = !DILocation(line: 233, column: 52, scope: !237)
!281 = !DILocation(line: 233, column: 5, scope: !237)
!282 = !DILocation(line: 234, column: 5, scope: !237)
!283 = !DILocation(line: 236, column: 9, scope: !284)
!284 = distinct !DILexicalBlock(scope: !237, file: !2, line: 236, column: 9)
!285 = !DILocation(line: 236, column: 18, scope: !284)
!286 = !DILocation(line: 236, column: 9, scope: !237)
!287 = !DILocation(line: 237, column: 12, scope: !288)
!288 = distinct !DILexicalBlock(scope: !284, file: !2, line: 236, column: 26)
!289 = !DILocation(line: 237, column: 10, scope: !288)
!290 = !DILocation(line: 238, column: 5, scope: !288)
!291 = !DILocation(line: 238, column: 16, scope: !292)
!292 = distinct !DILexicalBlock(scope: !284, file: !2, line: 238, column: 16)
!293 = !DILocation(line: 238, column: 25, scope: !292)
!294 = !DILocation(line: 238, column: 16, scope: !284)
!295 = !DILocation(line: 239, column: 12, scope: !296)
!296 = distinct !DILexicalBlock(scope: !292, file: !2, line: 238, column: 33)
!297 = !DILocation(line: 239, column: 10, scope: !296)
!298 = !DILocation(line: 240, column: 5, scope: !296)
!299 = !DILocation(line: 240, column: 16, scope: !300)
!300 = distinct !DILexicalBlock(scope: !292, file: !2, line: 240, column: 16)
!301 = !DILocation(line: 240, column: 25, scope: !300)
!302 = !DILocation(line: 240, column: 16, scope: !292)
!303 = !DILocation(line: 241, column: 29, scope: !304)
!304 = distinct !DILexicalBlock(scope: !300, file: !2, line: 240, column: 33)
!305 = !DILocation(line: 241, column: 12, scope: !304)
!306 = !DILocation(line: 241, column: 10, scope: !304)
!307 = !DILocation(line: 242, column: 5, scope: !304)
!308 = !DILocation(line: 243, column: 12, scope: !309)
!309 = distinct !DILexicalBlock(scope: !300, file: !2, line: 242, column: 12)
!310 = !DILocation(line: 243, column: 10, scope: !309)
!311 = !DILocation(line: 245, column: 12, scope: !237)
!312 = !DILocation(line: 245, column: 18, scope: !237)
!313 = !DILocation(line: 245, column: 25, scope: !237)
!314 = !DILocation(line: 245, column: 31, scope: !237)
!315 = !DILocation(line: 245, column: 38, scope: !237)
!316 = !DILocation(line: 245, column: 52, scope: !237)
!317 = !DILocation(line: 245, column: 5, scope: !237)
!318 = !DILocation(line: 246, column: 5, scope: !237)
!319 = !DILocation(line: 249, column: 9, scope: !320)
!320 = distinct !DILexicalBlock(scope: !237, file: !2, line: 249, column: 9)
!321 = !DILocation(line: 249, column: 18, scope: !320)
!322 = !DILocation(line: 249, column: 9, scope: !237)
!323 = !DILocation(line: 250, column: 12, scope: !324)
!324 = distinct !DILexicalBlock(scope: !320, file: !2, line: 249, column: 26)
!325 = !DILocation(line: 250, column: 10, scope: !324)
!326 = !DILocation(line: 251, column: 5, scope: !324)
!327 = !DILocation(line: 251, column: 16, scope: !328)
!328 = distinct !DILexicalBlock(scope: !320, file: !2, line: 251, column: 16)
!329 = !DILocation(line: 251, column: 25, scope: !328)
!330 = !DILocation(line: 251, column: 16, scope: !320)
!331 = !DILocation(line: 252, column: 12, scope: !332)
!332 = distinct !DILexicalBlock(scope: !328, file: !2, line: 251, column: 33)
!333 = !DILocation(line: 252, column: 10, scope: !332)
!334 = !DILocation(line: 253, column: 5, scope: !332)
!335 = !DILocation(line: 253, column: 16, scope: !336)
!336 = distinct !DILexicalBlock(scope: !328, file: !2, line: 253, column: 16)
!337 = !DILocation(line: 253, column: 25, scope: !336)
!338 = !DILocation(line: 253, column: 16, scope: !328)
!339 = !DILocation(line: 254, column: 29, scope: !340)
!340 = distinct !DILexicalBlock(scope: !336, file: !2, line: 253, column: 33)
!341 = !DILocation(line: 254, column: 12, scope: !340)
!342 = !DILocation(line: 254, column: 10, scope: !340)
!343 = !DILocation(line: 255, column: 5, scope: !340)
!344 = !DILocation(line: 256, column: 12, scope: !345)
!345 = distinct !DILexicalBlock(scope: !336, file: !2, line: 255, column: 12)
!346 = !DILocation(line: 256, column: 10, scope: !345)
!347 = !DILocation(line: 258, column: 12, scope: !237)
!348 = !DILocation(line: 258, column: 18, scope: !237)
!349 = !DILocation(line: 258, column: 25, scope: !237)
!350 = !DILocation(line: 258, column: 31, scope: !237)
!351 = !DILocation(line: 258, column: 38, scope: !237)
!352 = !DILocation(line: 258, column: 52, scope: !237)
!353 = !DILocation(line: 258, column: 62, scope: !237)
!354 = !DILocation(line: 258, column: 61, scope: !237)
!355 = !DILocation(line: 258, column: 66, scope: !237)
!356 = !DILocation(line: 258, column: 5, scope: !237)
!357 = !DILocation(line: 259, column: 5, scope: !237)
!358 = !DILocation(line: 262, column: 9, scope: !359)
!359 = distinct !DILexicalBlock(scope: !237, file: !2, line: 262, column: 9)
!360 = !DILocation(line: 262, column: 18, scope: !359)
!361 = !DILocation(line: 262, column: 9, scope: !237)
!362 = !DILocation(line: 263, column: 12, scope: !363)
!363 = distinct !DILexicalBlock(scope: !359, file: !2, line: 262, column: 26)
!364 = !DILocation(line: 263, column: 10, scope: !363)
!365 = !DILocation(line: 264, column: 5, scope: !363)
!366 = !DILocation(line: 264, column: 16, scope: !367)
!367 = distinct !DILexicalBlock(scope: !359, file: !2, line: 264, column: 16)
!368 = !DILocation(line: 264, column: 25, scope: !367)
!369 = !DILocation(line: 264, column: 16, scope: !359)
!370 = !DILocation(line: 265, column: 12, scope: !371)
!371 = distinct !DILexicalBlock(scope: !367, file: !2, line: 264, column: 33)
!372 = !DILocation(line: 265, column: 10, scope: !371)
!373 = !DILocation(line: 266, column: 5, scope: !371)
!374 = !DILocation(line: 266, column: 16, scope: !375)
!375 = distinct !DILexicalBlock(scope: !367, file: !2, line: 266, column: 16)
!376 = !DILocation(line: 266, column: 25, scope: !375)
!377 = !DILocation(line: 266, column: 16, scope: !367)
!378 = !DILocation(line: 267, column: 24, scope: !379)
!379 = distinct !DILexicalBlock(scope: !375, file: !2, line: 266, column: 33)
!380 = !DILocation(line: 267, column: 12, scope: !379)
!381 = !DILocation(line: 267, column: 10, scope: !379)
!382 = !DILocation(line: 268, column: 5, scope: !379)
!383 = !DILocation(line: 269, column: 12, scope: !384)
!384 = distinct !DILexicalBlock(scope: !375, file: !2, line: 268, column: 12)
!385 = !DILocation(line: 269, column: 10, scope: !384)
!386 = !DILocation(line: 271, column: 12, scope: !237)
!387 = !DILocation(line: 271, column: 18, scope: !237)
!388 = !DILocation(line: 271, column: 25, scope: !237)
!389 = !DILocation(line: 271, column: 31, scope: !237)
!390 = !DILocation(line: 271, column: 38, scope: !237)
!391 = !DILocation(line: 271, column: 52, scope: !237)
!392 = !DILocation(line: 271, column: 5, scope: !237)
!393 = !DILocation(line: 272, column: 5, scope: !237)
!394 = !DILocation(line: 274, column: 9, scope: !237)
!395 = !DILocation(line: 274, column: 7, scope: !237)
!396 = !DILocation(line: 275, column: 12, scope: !237)
!397 = !DILocation(line: 275, column: 18, scope: !237)
!398 = !DILocation(line: 275, column: 30, scope: !237)
!399 = !DILocation(line: 275, column: 74, scope: !237)
!400 = !DILocation(line: 275, column: 58, scope: !237)
!401 = !DILocation(line: 275, column: 5, scope: !237)
!402 = !DILocation(line: 276, column: 5, scope: !237)
!403 = !DILocation(line: 278, column: 9, scope: !237)
!404 = !DILocation(line: 278, column: 7, scope: !237)
!405 = !DILocation(line: 279, column: 13, scope: !237)
!406 = !DILocation(line: 279, column: 19, scope: !237)
!407 = !DILocation(line: 279, column: 26, scope: !237)
!408 = !DILocation(line: 279, column: 32, scope: !237)
!409 = !DILocation(line: 279, column: 39, scope: !237)
!410 = !DILocation(line: 279, column: 5, scope: !237)
!411 = !DILocation(line: 280, column: 5, scope: !237)
!412 = !DILocation(line: 282, column: 14, scope: !237)
!413 = !DILocation(line: 282, column: 20, scope: !237)
!414 = !DILocation(line: 282, column: 5, scope: !237)
!415 = !DILocation(line: 283, column: 14, scope: !237)
!416 = !DILocation(line: 283, column: 20, scope: !237)
!417 = !DILocation(line: 283, column: 28, scope: !237)
!418 = !DILocation(line: 283, column: 27, scope: !237)
!419 = !DILocation(line: 283, column: 5, scope: !237)
!420 = !DILocation(line: 284, column: 5, scope: !237)
!421 = !DILocation(line: 286, column: 11, scope: !138)
!422 = !DILocation(line: 288, column: 2, scope: !126)
!423 = !DILocation(line: 147, column: 27, scope: !119)
!424 = !DILocation(line: 147, column: 2, scope: !119)
!425 = distinct !{!425, !123, !426, !179}
!426 = !DILocation(line: 288, column: 2, scope: !120)
!427 = !DILocation(line: 290, column: 2, scope: !92)
!428 = distinct !DISubprogram(name: "write", scope: !2, file: !2, line: 293, type: !52, scopeLine: 293, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!429 = !DILocalVariable(name: "state", arg: 1, scope: !428, file: !2, line: 293, type: !28)
!430 = !DILocation(line: 293, column: 25, scope: !428)
!431 = !DILocalVariable(name: "c", arg: 2, scope: !428, file: !2, line: 293, type: !4)
!432 = !DILocation(line: 293, column: 37, scope: !428)
!433 = !DILocation(line: 294, column: 9, scope: !428)
!434 = !DILocation(line: 295, column: 10, scope: !428)
!435 = !DILocation(line: 295, column: 2, scope: !428)
!436 = !DILocation(line: 296, column: 1, scope: !428)
!437 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 308, type: !438, scopeLine: 308, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!438 = !DISubroutineType(types: !439)
!439 = !{!25, !25, !440}
!440 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !22, size: 64)
!441 = !DILocalVariable(name: "argc", arg: 1, scope: !437, file: !2, line: 308, type: !25)
!442 = !DILocation(line: 308, column: 14, scope: !437)
!443 = !DILocalVariable(name: "argv", arg: 2, scope: !437, file: !2, line: 308, type: !440)
!444 = !DILocation(line: 308, column: 26, scope: !437)
!445 = !DILocation(line: 309, column: 9, scope: !437)
!446 = !DILocation(line: 310, column: 9, scope: !437)
!447 = !DILocation(line: 311, column: 2, scope: !437)
!448 = !DILocation(line: 312, column: 2, scope: !437)
!449 = distinct !DISubprogram(name: "kprint", scope: !2, file: !2, line: 28, type: !450, scopeLine: 28, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!450 = !DISubroutineType(types: !451)
!451 = !{null, !51, !28, !4, !452, !452, !25, !113, !25, !25}
!452 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !453, line: 18, baseType: !31)
!453 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!454 = !DILocalVariable(name: "out", arg: 1, scope: !449, file: !2, line: 28, type: !51)
!455 = !DILocation(line: 28, column: 27, scope: !449)
!456 = !DILocalVariable(name: "state", arg: 2, scope: !449, file: !2, line: 28, type: !28)
!457 = !DILocation(line: 28, column: 60, scope: !449)
!458 = !DILocalVariable(name: "flag", arg: 3, scope: !449, file: !2, line: 28, type: !4)
!459 = !DILocation(line: 28, column: 72, scope: !449)
!460 = !DILocalVariable(name: "width", arg: 4, scope: !449, file: !2, line: 28, type: !452)
!461 = !DILocation(line: 28, column: 85, scope: !449)
!462 = !DILocalVariable(name: "precision", arg: 5, scope: !449, file: !2, line: 28, type: !452)
!463 = !DILocation(line: 28, column: 99, scope: !449)
!464 = !DILocalVariable(name: "sign", arg: 6, scope: !449, file: !2, line: 28, type: !25)
!465 = !DILocation(line: 28, column: 114, scope: !449)
!466 = !DILocalVariable(name: "val", arg: 7, scope: !449, file: !2, line: 28, type: !113)
!467 = !DILocation(line: 28, column: 130, scope: !449)
!468 = !DILocalVariable(name: "base", arg: 8, scope: !449, file: !2, line: 28, type: !25)
!469 = !DILocation(line: 28, column: 139, scope: !449)
!470 = !DILocalVariable(name: "uppercasedigits", arg: 9, scope: !449, file: !2, line: 28, type: !25)
!471 = !DILocation(line: 28, column: 149, scope: !449)
!472 = !DILocalVariable(name: "extra", scope: !449, file: !2, line: 29, type: !4)
!473 = !DILocation(line: 29, column: 7, scope: !449)
!474 = !DILocalVariable(name: "buf", scope: !449, file: !2, line: 30, type: !475)
!475 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 520, elements: !476)
!476 = !{!477}
!477 = !DISubrange(count: 65)
!478 = !DILocation(line: 30, column: 7, scope: !449)
!479 = !DILocalVariable(name: "i", scope: !449, file: !2, line: 31, type: !452)
!480 = !DILocation(line: 31, column: 9, scope: !449)
!481 = !DILocation(line: 33, column: 9, scope: !449)
!482 = !DILocation(line: 36, column: 6, scope: !483)
!483 = distinct !DILexicalBlock(scope: !449, file: !2, line: 36, column: 6)
!484 = !DILocation(line: 36, column: 6, scope: !449)
!485 = !DILocation(line: 37, column: 7, scope: !486)
!486 = distinct !DILexicalBlock(scope: !487, file: !2, line: 37, column: 7)
!487 = distinct !DILexicalBlock(scope: !483, file: !2, line: 36, column: 12)
!488 = !DILocation(line: 37, column: 11, scope: !486)
!489 = !DILocation(line: 37, column: 7, scope: !487)
!490 = !DILocation(line: 38, column: 10, scope: !491)
!491 = distinct !DILexicalBlock(scope: !486, file: !2, line: 37, column: 16)
!492 = !DILocation(line: 39, column: 11, scope: !491)
!493 = !DILocation(line: 39, column: 10, scope: !491)
!494 = !DILocation(line: 39, column: 8, scope: !491)
!495 = !DILocation(line: 40, column: 12, scope: !496)
!496 = distinct !DILexicalBlock(scope: !491, file: !2, line: 40, column: 8)
!497 = !DILocation(line: 40, column: 10, scope: !496)
!498 = !DILocation(line: 40, column: 8, scope: !491)
!499 = !DILocation(line: 41, column: 10, scope: !500)
!500 = distinct !DILexicalBlock(scope: !496, file: !2, line: 40, column: 19)
!501 = !DILocation(line: 42, column: 4, scope: !500)
!502 = !DILocation(line: 43, column: 3, scope: !491)
!503 = !DILocation(line: 43, column: 14, scope: !504)
!504 = distinct !DILexicalBlock(scope: !486, file: !2, line: 43, column: 14)
!505 = !DILocation(line: 43, column: 19, scope: !504)
!506 = !DILocation(line: 43, column: 14, scope: !486)
!507 = !DILocation(line: 44, column: 10, scope: !508)
!508 = distinct !DILexicalBlock(scope: !504, file: !2, line: 43, column: 27)
!509 = !DILocation(line: 45, column: 12, scope: !510)
!510 = distinct !DILexicalBlock(scope: !508, file: !2, line: 45, column: 8)
!511 = !DILocation(line: 45, column: 10, scope: !510)
!512 = !DILocation(line: 45, column: 8, scope: !508)
!513 = !DILocation(line: 46, column: 10, scope: !514)
!514 = distinct !DILexicalBlock(scope: !510, file: !2, line: 45, column: 19)
!515 = !DILocation(line: 47, column: 4, scope: !514)
!516 = !DILocation(line: 48, column: 3, scope: !508)
!517 = !DILocation(line: 48, column: 14, scope: !518)
!518 = distinct !DILexicalBlock(scope: !504, file: !2, line: 48, column: 14)
!519 = !DILocation(line: 48, column: 19, scope: !518)
!520 = !DILocation(line: 48, column: 14, scope: !504)
!521 = !DILocation(line: 49, column: 10, scope: !522)
!522 = distinct !DILexicalBlock(scope: !518, file: !2, line: 48, column: 27)
!523 = !DILocation(line: 50, column: 12, scope: !524)
!524 = distinct !DILexicalBlock(scope: !522, file: !2, line: 50, column: 8)
!525 = !DILocation(line: 50, column: 10, scope: !524)
!526 = !DILocation(line: 50, column: 8, scope: !522)
!527 = !DILocation(line: 51, column: 10, scope: !528)
!528 = distinct !DILexicalBlock(scope: !524, file: !2, line: 50, column: 19)
!529 = !DILocation(line: 52, column: 4, scope: !528)
!530 = !DILocation(line: 53, column: 3, scope: !522)
!531 = !DILocation(line: 54, column: 10, scope: !532)
!532 = distinct !DILexicalBlock(scope: !518, file: !2, line: 53, column: 10)
!533 = !DILocation(line: 56, column: 2, scope: !487)
!534 = !DILocation(line: 57, column: 9, scope: !535)
!535 = distinct !DILexicalBlock(scope: !483, file: !2, line: 56, column: 9)
!536 = !DILocation(line: 61, column: 6, scope: !537)
!537 = distinct !DILexicalBlock(scope: !449, file: !2, line: 61, column: 6)
!538 = !DILocation(line: 61, column: 10, scope: !537)
!539 = !DILocation(line: 61, column: 6, scope: !449)
!540 = !DILocation(line: 62, column: 10, scope: !541)
!541 = distinct !DILexicalBlock(scope: !537, file: !2, line: 61, column: 16)
!542 = !DILocation(line: 62, column: 3, scope: !541)
!543 = !DILocation(line: 63, column: 2, scope: !541)
!544 = !DILocation(line: 64, column: 12, scope: !545)
!545 = distinct !DILexicalBlock(scope: !537, file: !2, line: 63, column: 9)
!546 = !DILocation(line: 64, column: 38, scope: !545)
!547 = !DILocation(line: 64, column: 58, scope: !545)
!548 = !DILocation(line: 64, column: 64, scope: !545)
!549 = !DILocation(line: 64, column: 3, scope: !545)
!550 = !DILocation(line: 68, column: 6, scope: !551)
!551 = distinct !DILexicalBlock(scope: !449, file: !2, line: 68, column: 6)
!552 = !DILocation(line: 68, column: 25, scope: !551)
!553 = !DILocation(line: 68, column: 18, scope: !551)
!554 = !DILocation(line: 68, column: 16, scope: !551)
!555 = !DILocation(line: 68, column: 6, scope: !449)
!556 = !DILocation(line: 69, column: 22, scope: !557)
!557 = distinct !DILexicalBlock(scope: !551, file: !2, line: 68, column: 31)
!558 = !DILocation(line: 69, column: 15, scope: !557)
!559 = !DILocation(line: 69, column: 13, scope: !557)
!560 = !DILocation(line: 70, column: 2, scope: !557)
!561 = !DILocation(line: 71, column: 6, scope: !562)
!562 = distinct !DILexicalBlock(scope: !449, file: !2, line: 71, column: 6)
!563 = !DILocation(line: 71, column: 14, scope: !562)
!564 = !DILocation(line: 71, column: 12, scope: !562)
!565 = !DILocation(line: 71, column: 6, scope: !449)
!566 = !DILocation(line: 72, column: 11, scope: !567)
!567 = distinct !DILexicalBlock(scope: !562, file: !2, line: 71, column: 25)
!568 = !DILocation(line: 72, column: 9, scope: !567)
!569 = !DILocation(line: 73, column: 2, scope: !567)
!570 = !DILocation(line: 75, column: 6, scope: !571)
!571 = distinct !DILexicalBlock(scope: !449, file: !2, line: 75, column: 6)
!572 = !DILocation(line: 75, column: 11, scope: !571)
!573 = !DILocation(line: 75, column: 6, scope: !449)
!574 = !DILocation(line: 76, column: 7, scope: !575)
!575 = distinct !DILexicalBlock(scope: !576, file: !2, line: 76, column: 7)
!576 = distinct !DILexicalBlock(scope: !571, file: !2, line: 75, column: 19)
!577 = !DILocation(line: 76, column: 12, scope: !575)
!578 = !DILocation(line: 76, column: 7, scope: !576)
!579 = !DILocation(line: 78, column: 11, scope: !580)
!580 = distinct !DILexicalBlock(scope: !581, file: !2, line: 78, column: 4)
!581 = distinct !DILexicalBlock(scope: !575, file: !2, line: 76, column: 20)
!582 = !DILocation(line: 78, column: 9, scope: !580)
!583 = !DILocation(line: 78, column: 16, scope: !584)
!584 = distinct !DILexicalBlock(scope: !580, file: !2, line: 78, column: 4)
!585 = !DILocation(line: 78, column: 20, scope: !584)
!586 = !DILocation(line: 78, column: 28, scope: !584)
!587 = !DILocation(line: 78, column: 26, scope: !584)
!588 = !DILocation(line: 78, column: 18, scope: !584)
!589 = !DILocation(line: 78, column: 4, scope: !580)
!590 = !DILocation(line: 79, column: 14, scope: !591)
!591 = distinct !DILexicalBlock(scope: !584, file: !2, line: 78, column: 44)
!592 = !DILocation(line: 79, column: 19, scope: !591)
!593 = !DILocation(line: 79, column: 5, scope: !591)
!594 = !DILocation(line: 80, column: 4, scope: !591)
!595 = !DILocation(line: 78, column: 40, scope: !584)
!596 = !DILocation(line: 78, column: 4, scope: !584)
!597 = distinct !{!597, !589, !598, !179}
!598 = !DILocation(line: 80, column: 4, scope: !580)
!599 = !DILocation(line: 81, column: 8, scope: !600)
!600 = distinct !DILexicalBlock(scope: !581, file: !2, line: 81, column: 8)
!601 = !DILocation(line: 81, column: 8, scope: !581)
!602 = !DILocation(line: 83, column: 14, scope: !603)
!603 = distinct !DILexicalBlock(scope: !600, file: !2, line: 81, column: 15)
!604 = !DILocation(line: 83, column: 19, scope: !603)
!605 = !DILocation(line: 83, column: 26, scope: !603)
!606 = !DILocation(line: 83, column: 5, scope: !603)
!607 = !DILocation(line: 84, column: 4, scope: !603)
!608 = !DILocation(line: 85, column: 3, scope: !581)
!609 = !DILocation(line: 86, column: 8, scope: !610)
!610 = distinct !DILexicalBlock(scope: !611, file: !2, line: 86, column: 8)
!611 = distinct !DILexicalBlock(scope: !575, file: !2, line: 85, column: 10)
!612 = !DILocation(line: 86, column: 8, scope: !611)
!613 = !DILocation(line: 88, column: 14, scope: !614)
!614 = distinct !DILexicalBlock(scope: !610, file: !2, line: 86, column: 15)
!615 = !DILocation(line: 88, column: 19, scope: !614)
!616 = !DILocation(line: 88, column: 26, scope: !614)
!617 = !DILocation(line: 88, column: 5, scope: !614)
!618 = !DILocation(line: 89, column: 4, scope: !614)
!619 = !DILocation(line: 91, column: 11, scope: !620)
!620 = distinct !DILexicalBlock(scope: !611, file: !2, line: 91, column: 4)
!621 = !DILocation(line: 91, column: 9, scope: !620)
!622 = !DILocation(line: 91, column: 16, scope: !623)
!623 = distinct !DILexicalBlock(scope: !620, file: !2, line: 91, column: 4)
!624 = !DILocation(line: 91, column: 20, scope: !623)
!625 = !DILocation(line: 91, column: 28, scope: !623)
!626 = !DILocation(line: 91, column: 26, scope: !623)
!627 = !DILocation(line: 91, column: 18, scope: !623)
!628 = !DILocation(line: 91, column: 4, scope: !620)
!629 = !DILocation(line: 92, column: 14, scope: !630)
!630 = distinct !DILexicalBlock(scope: !623, file: !2, line: 91, column: 44)
!631 = !DILocation(line: 92, column: 19, scope: !630)
!632 = !DILocation(line: 92, column: 5, scope: !630)
!633 = !DILocation(line: 93, column: 4, scope: !630)
!634 = !DILocation(line: 91, column: 40, scope: !623)
!635 = !DILocation(line: 91, column: 4, scope: !623)
!636 = distinct !{!636, !628, !637, !179}
!637 = !DILocation(line: 93, column: 4, scope: !620)
!638 = !DILocation(line: 95, column: 2, scope: !576)
!639 = !DILocation(line: 97, column: 9, scope: !640)
!640 = distinct !DILexicalBlock(scope: !449, file: !2, line: 97, column: 2)
!641 = !DILocation(line: 97, column: 7, scope: !640)
!642 = !DILocation(line: 97, column: 14, scope: !643)
!643 = distinct !DILexicalBlock(scope: !640, file: !2, line: 97, column: 2)
!644 = !DILocation(line: 97, column: 18, scope: !643)
!645 = !DILocation(line: 97, column: 37, scope: !643)
!646 = !DILocation(line: 97, column: 30, scope: !643)
!647 = !DILocation(line: 97, column: 28, scope: !643)
!648 = !DILocation(line: 97, column: 16, scope: !643)
!649 = !DILocation(line: 97, column: 2, scope: !640)
!650 = !DILocation(line: 98, column: 7, scope: !651)
!651 = distinct !DILexicalBlock(scope: !652, file: !2, line: 98, column: 7)
!652 = distinct !DILexicalBlock(scope: !643, file: !2, line: 97, column: 48)
!653 = !DILocation(line: 98, column: 12, scope: !651)
!654 = !DILocation(line: 98, column: 7, scope: !652)
!655 = !DILocation(line: 99, column: 13, scope: !656)
!656 = distinct !DILexicalBlock(scope: !651, file: !2, line: 98, column: 20)
!657 = !DILocation(line: 99, column: 18, scope: !656)
!658 = !DILocation(line: 99, column: 4, scope: !656)
!659 = !DILocation(line: 100, column: 3, scope: !656)
!660 = !DILocation(line: 101, column: 13, scope: !661)
!661 = distinct !DILexicalBlock(scope: !651, file: !2, line: 100, column: 10)
!662 = !DILocation(line: 101, column: 18, scope: !661)
!663 = !DILocation(line: 101, column: 4, scope: !661)
!664 = !DILocation(line: 103, column: 2, scope: !652)
!665 = !DILocation(line: 97, column: 44, scope: !643)
!666 = !DILocation(line: 97, column: 2, scope: !643)
!667 = distinct !{!667, !649, !668, !179}
!668 = !DILocation(line: 103, column: 2, scope: !640)
!669 = !DILocation(line: 105, column: 9, scope: !670)
!670 = distinct !DILexicalBlock(scope: !449, file: !2, line: 105, column: 2)
!671 = !DILocation(line: 105, column: 7, scope: !670)
!672 = !DILocation(line: 105, column: 14, scope: !673)
!673 = distinct !DILexicalBlock(scope: !670, file: !2, line: 105, column: 2)
!674 = !DILocation(line: 105, column: 25, scope: !673)
!675 = !DILocation(line: 105, column: 18, scope: !673)
!676 = !DILocation(line: 105, column: 16, scope: !673)
!677 = !DILocation(line: 105, column: 2, scope: !670)
!678 = !DILocation(line: 106, column: 12, scope: !679)
!679 = distinct !DILexicalBlock(scope: !673, file: !2, line: 105, column: 36)
!680 = !DILocation(line: 106, column: 17, scope: !679)
!681 = !DILocation(line: 106, column: 28, scope: !679)
!682 = !DILocation(line: 106, column: 24, scope: !679)
!683 = !DILocation(line: 106, column: 3, scope: !679)
!684 = !DILocation(line: 107, column: 2, scope: !679)
!685 = !DILocation(line: 105, column: 32, scope: !673)
!686 = !DILocation(line: 105, column: 2, scope: !673)
!687 = distinct !{!687, !677, !688, !179}
!688 = !DILocation(line: 107, column: 2, scope: !670)
!689 = !DILocation(line: 108, column: 6, scope: !690)
!690 = distinct !DILexicalBlock(scope: !449, file: !2, line: 108, column: 6)
!691 = !DILocation(line: 108, column: 11, scope: !690)
!692 = !DILocation(line: 108, column: 6, scope: !449)
!693 = !DILocation(line: 110, column: 10, scope: !694)
!694 = distinct !DILexicalBlock(scope: !695, file: !2, line: 110, column: 3)
!695 = distinct !DILexicalBlock(scope: !690, file: !2, line: 108, column: 19)
!696 = !DILocation(line: 110, column: 8, scope: !694)
!697 = !DILocation(line: 110, column: 15, scope: !698)
!698 = distinct !DILexicalBlock(scope: !694, file: !2, line: 110, column: 3)
!699 = !DILocation(line: 110, column: 19, scope: !698)
!700 = !DILocation(line: 110, column: 34, scope: !698)
!701 = !DILocation(line: 110, column: 27, scope: !698)
!702 = !DILocation(line: 110, column: 25, scope: !698)
!703 = !DILocation(line: 110, column: 17, scope: !698)
!704 = !DILocation(line: 110, column: 3, scope: !694)
!705 = !DILocation(line: 111, column: 13, scope: !706)
!706 = distinct !DILexicalBlock(scope: !698, file: !2, line: 110, column: 45)
!707 = !DILocation(line: 111, column: 18, scope: !706)
!708 = !DILocation(line: 111, column: 4, scope: !706)
!709 = !DILocation(line: 112, column: 3, scope: !706)
!710 = !DILocation(line: 110, column: 41, scope: !698)
!711 = !DILocation(line: 110, column: 3, scope: !698)
!712 = distinct !{!712, !704, !713, !179}
!713 = !DILocation(line: 112, column: 3, scope: !694)
!714 = !DILocation(line: 113, column: 2, scope: !695)
!715 = !DILocation(line: 114, column: 1, scope: !449)
!716 = distinct !DISubprogram(name: "kprints", scope: !2, file: !2, line: 116, type: !717, scopeLine: 116, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!717 = !DISubroutineType(types: !718)
!718 = !{null, !51, !28, !4, !25, !67}
!719 = !DILocalVariable(name: "out", arg: 1, scope: !716, file: !2, line: 116, type: !51)
!720 = !DILocation(line: 116, column: 28, scope: !716)
!721 = !DILocalVariable(name: "state", arg: 2, scope: !716, file: !2, line: 116, type: !28)
!722 = !DILocation(line: 116, column: 61, scope: !716)
!723 = !DILocalVariable(name: "flag", arg: 3, scope: !716, file: !2, line: 116, type: !4)
!724 = !DILocation(line: 116, column: 73, scope: !716)
!725 = !DILocalVariable(name: "width", arg: 4, scope: !716, file: !2, line: 116, type: !25)
!726 = !DILocation(line: 116, column: 83, scope: !716)
!727 = !DILocalVariable(name: "p", arg: 5, scope: !716, file: !2, line: 116, type: !67)
!728 = !DILocation(line: 116, column: 102, scope: !716)
!729 = !DILocalVariable(name: "pad", scope: !716, file: !2, line: 117, type: !25)
!730 = !DILocation(line: 117, column: 6, scope: !716)
!731 = !DILocation(line: 117, column: 12, scope: !716)
!732 = !DILocation(line: 117, column: 27, scope: !716)
!733 = !DILocation(line: 117, column: 20, scope: !716)
!734 = !DILocation(line: 117, column: 18, scope: !716)
!735 = !DILocation(line: 118, column: 6, scope: !736)
!736 = distinct !DILexicalBlock(scope: !716, file: !2, line: 118, column: 6)
!737 = !DILocation(line: 118, column: 10, scope: !736)
!738 = !DILocation(line: 118, column: 6, scope: !716)
!739 = !DILocation(line: 119, column: 7, scope: !740)
!740 = distinct !DILexicalBlock(scope: !736, file: !2, line: 118, column: 15)
!741 = !DILocation(line: 120, column: 2, scope: !740)
!742 = !DILocation(line: 122, column: 6, scope: !743)
!743 = distinct !DILexicalBlock(scope: !716, file: !2, line: 122, column: 6)
!744 = !DILocation(line: 122, column: 11, scope: !743)
!745 = !DILocation(line: 122, column: 18, scope: !743)
!746 = !DILocation(line: 122, column: 21, scope: !743)
!747 = !DILocation(line: 122, column: 26, scope: !743)
!748 = !DILocation(line: 122, column: 6, scope: !716)
!749 = !DILocalVariable(name: "i", scope: !750, file: !2, line: 123, type: !25)
!750 = distinct !DILexicalBlock(scope: !751, file: !2, line: 123, column: 3)
!751 = distinct !DILexicalBlock(scope: !743, file: !2, line: 122, column: 35)
!752 = !DILocation(line: 123, column: 12, scope: !750)
!753 = !DILocation(line: 123, column: 8, scope: !750)
!754 = !DILocation(line: 123, column: 19, scope: !755)
!755 = distinct !DILexicalBlock(scope: !750, file: !2, line: 123, column: 3)
!756 = !DILocation(line: 123, column: 23, scope: !755)
!757 = !DILocation(line: 123, column: 21, scope: !755)
!758 = !DILocation(line: 123, column: 3, scope: !750)
!759 = !DILocation(line: 124, column: 13, scope: !760)
!760 = distinct !DILexicalBlock(scope: !755, file: !2, line: 123, column: 33)
!761 = !DILocation(line: 124, column: 18, scope: !760)
!762 = !DILocation(line: 124, column: 4, scope: !760)
!763 = !DILocation(line: 125, column: 3, scope: !760)
!764 = !DILocation(line: 123, column: 29, scope: !755)
!765 = !DILocation(line: 123, column: 3, scope: !755)
!766 = distinct !{!766, !758, !767, !179}
!767 = !DILocation(line: 125, column: 3, scope: !750)
!768 = !DILocation(line: 126, column: 2, scope: !751)
!769 = !DILocation(line: 128, column: 2, scope: !716)
!770 = !DILocation(line: 128, column: 11, scope: !771)
!771 = distinct !DILexicalBlock(scope: !772, file: !2, line: 128, column: 2)
!772 = distinct !DILexicalBlock(scope: !716, file: !2, line: 128, column: 2)
!773 = !DILocation(line: 128, column: 10, scope: !771)
!774 = !DILocation(line: 128, column: 13, scope: !771)
!775 = !DILocation(line: 128, column: 2, scope: !772)
!776 = !DILocation(line: 129, column: 12, scope: !777)
!777 = distinct !DILexicalBlock(scope: !771, file: !2, line: 128, column: 27)
!778 = !DILocation(line: 129, column: 17, scope: !777)
!779 = !DILocation(line: 129, column: 25, scope: !777)
!780 = !DILocation(line: 129, column: 24, scope: !777)
!781 = !DILocation(line: 129, column: 3, scope: !777)
!782 = !DILocation(line: 130, column: 2, scope: !777)
!783 = !DILocation(line: 128, column: 23, scope: !771)
!784 = !DILocation(line: 128, column: 2, scope: !771)
!785 = distinct !{!785, !775, !786, !179}
!786 = !DILocation(line: 130, column: 2, scope: !772)
!787 = !DILocation(line: 132, column: 6, scope: !788)
!788 = distinct !DILexicalBlock(scope: !716, file: !2, line: 132, column: 6)
!789 = !DILocation(line: 132, column: 11, scope: !788)
!790 = !DILocation(line: 132, column: 6, scope: !716)
!791 = !DILocalVariable(name: "i", scope: !792, file: !2, line: 133, type: !25)
!792 = distinct !DILexicalBlock(scope: !793, file: !2, line: 133, column: 3)
!793 = distinct !DILexicalBlock(scope: !788, file: !2, line: 132, column: 19)
!794 = !DILocation(line: 133, column: 12, scope: !792)
!795 = !DILocation(line: 133, column: 8, scope: !792)
!796 = !DILocation(line: 133, column: 19, scope: !797)
!797 = distinct !DILexicalBlock(scope: !792, file: !2, line: 133, column: 3)
!798 = !DILocation(line: 133, column: 23, scope: !797)
!799 = !DILocation(line: 133, column: 21, scope: !797)
!800 = !DILocation(line: 133, column: 3, scope: !792)
!801 = !DILocation(line: 134, column: 13, scope: !802)
!802 = distinct !DILexicalBlock(scope: !797, file: !2, line: 133, column: 33)
!803 = !DILocation(line: 134, column: 18, scope: !802)
!804 = !DILocation(line: 134, column: 4, scope: !802)
!805 = !DILocation(line: 135, column: 3, scope: !802)
!806 = !DILocation(line: 133, column: 29, scope: !797)
!807 = !DILocation(line: 133, column: 3, scope: !797)
!808 = distinct !{!808, !800, !809, !179}
!809 = !DILocation(line: 135, column: 3, scope: !792)
!810 = !DILocation(line: 136, column: 2, scope: !793)
!811 = !DILocation(line: 137, column: 1, scope: !716)
!812 = !DILocalVariable(name: "buf", arg: 1, scope: !19, file: !2, line: 10, type: !22)
!813 = !DILocation(line: 10, column: 29, scope: !19)
!814 = !DILocalVariable(name: "val", arg: 2, scope: !19, file: !2, line: 10, type: !23)
!815 = !DILocation(line: 10, column: 53, scope: !19)
!816 = !DILocalVariable(name: "base", arg: 3, scope: !19, file: !2, line: 10, type: !24)
!817 = !DILocation(line: 10, column: 71, scope: !19)
!818 = !DILocalVariable(name: "uppercasedigits", arg: 4, scope: !19, file: !2, line: 10, type: !25)
!819 = !DILocation(line: 10, column: 81, scope: !19)
!820 = !DILocation(line: 14, column: 6, scope: !821)
!821 = distinct !DILexicalBlock(scope: !19, file: !2, line: 14, column: 6)
!822 = !DILocation(line: 14, column: 10, scope: !821)
!823 = !DILocation(line: 14, column: 6, scope: !19)
!824 = !DILocation(line: 15, column: 18, scope: !825)
!825 = distinct !DILexicalBlock(scope: !821, file: !2, line: 14, column: 16)
!826 = !DILocation(line: 15, column: 23, scope: !825)
!827 = !DILocation(line: 15, column: 29, scope: !825)
!828 = !DILocation(line: 15, column: 27, scope: !825)
!829 = !DILocation(line: 15, column: 35, scope: !825)
!830 = !DILocation(line: 15, column: 41, scope: !825)
!831 = !DILocation(line: 15, column: 9, scope: !825)
!832 = !DILocation(line: 15, column: 7, scope: !825)
!833 = !DILocation(line: 16, column: 7, scope: !834)
!834 = distinct !DILexicalBlock(scope: !825, file: !2, line: 16, column: 7)
!835 = !DILocation(line: 16, column: 7, scope: !825)
!836 = !DILocation(line: 17, column: 25, scope: !837)
!837 = distinct !DILexicalBlock(scope: !834, file: !2, line: 16, column: 24)
!838 = !DILocation(line: 17, column: 31, scope: !837)
!839 = !DILocation(line: 17, column: 29, scope: !837)
!840 = !DILocation(line: 17, column: 13, scope: !837)
!841 = !DILocation(line: 17, column: 8, scope: !837)
!842 = !DILocation(line: 17, column: 11, scope: !837)
!843 = !DILocation(line: 18, column: 3, scope: !837)
!844 = !DILocation(line: 19, column: 19, scope: !845)
!845 = distinct !DILexicalBlock(scope: !834, file: !2, line: 18, column: 10)
!846 = !DILocation(line: 19, column: 25, scope: !845)
!847 = !DILocation(line: 19, column: 23, scope: !845)
!848 = !DILocation(line: 19, column: 13, scope: !845)
!849 = !DILocation(line: 19, column: 8, scope: !845)
!850 = !DILocation(line: 19, column: 11, scope: !845)
!851 = !DILocation(line: 21, column: 2, scope: !825)
!852 = !DILocation(line: 22, column: 3, scope: !19)
!853 = !DILocation(line: 22, column: 7, scope: !19)
!854 = !DILocation(line: 24, column: 9, scope: !19)
!855 = !DILocation(line: 24, column: 2, scope: !19)
