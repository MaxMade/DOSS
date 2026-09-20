; ModuleID = 'sprintf_hello_world/test.c'
source_filename = "sprintf_hello_world/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

@.str = private unnamed_addr constant [3 x i8] c"%s\00", align 1, !dbg !0
@.str.1 = private unnamed_addr constant [13 x i8] c"Hello World!\00", align 1, !dbg !7
@.str.2 = private unnamed_addr constant [2 x i8] c"0\00", align 1, !dbg !12
@print_integer.DIGIT = internal constant [17 x i8] c"0123456789abcdef\00", align 16, !dbg !17
@print_integer.DIGIT_UPPER = internal constant [17 x i8] c"0123456789ABCDEF\00", align 16, !dbg !33

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @sprintf(ptr noundef %0, ptr noundef %1, ...) #0 !dbg !48 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca [1 x %struct.__va_list_tag], align 16
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !52, metadata !DIExpression()), !dbg !53
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !54, metadata !DIExpression()), !dbg !55
  call void @llvm.dbg.declare(metadata ptr %5, metadata !56, metadata !DIExpression()), !dbg !70
  %6 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %5, i64 0, i64 0, !dbg !71
  call void @llvm.va_start(ptr %6), !dbg !71
  %7 = load ptr, ptr %4, align 8, !dbg !72
  %8 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %5, i64 0, i64 0, !dbg !73
  %9 = call i32 @do_vprintf(ptr noundef @sout, ptr noundef %3, ptr noundef %7, ptr noundef %8), !dbg !74
  %10 = load ptr, ptr %3, align 8, !dbg !75
  store i8 0, ptr %10, align 1, !dbg !76
  %11 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %5, i64 0, i64 0, !dbg !77
  call void @llvm.va_end(ptr %11), !dbg !77
  ret i32 1, !dbg !78
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define internal i32 @do_vprintf(ptr noundef %0, ptr noundef %1, ptr noundef %2, ptr noundef %3) #0 !dbg !79 {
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
  call void @llvm.dbg.declare(metadata ptr %5, metadata !86, metadata !DIExpression()), !dbg !87
  store ptr %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !88, metadata !DIExpression()), !dbg !89
  store ptr %2, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !90, metadata !DIExpression()), !dbg !91
  store ptr %3, ptr %8, align 8
  call void @llvm.dbg.declare(metadata ptr %8, metadata !92, metadata !DIExpression()), !dbg !93
  call void @llvm.dbg.declare(metadata ptr %9, metadata !94, metadata !DIExpression()), !dbg !95
  call void @llvm.dbg.declare(metadata ptr %10, metadata !96, metadata !DIExpression()), !dbg !97
  call void @llvm.dbg.declare(metadata ptr %11, metadata !98, metadata !DIExpression()), !dbg !99
  call void @llvm.dbg.declare(metadata ptr %12, metadata !100, metadata !DIExpression()), !dbg !101
  call void @llvm.dbg.declare(metadata ptr %13, metadata !102, metadata !DIExpression()), !dbg !104
  call void @llvm.dbg.declare(metadata ptr %14, metadata !105, metadata !DIExpression()), !dbg !106
  br label %15, !dbg !107

15:                                               ; preds = %593, %4
  %16 = load ptr, ptr %7, align 8, !dbg !108
  %17 = load i8, ptr %16, align 1, !dbg !111
  %18 = sext i8 %17 to i32, !dbg !111
  %19 = icmp ne i32 %18, 0, !dbg !112
  br i1 %19, label %20, label %596, !dbg !113

20:                                               ; preds = %15
  %21 = load ptr, ptr %7, align 8, !dbg !114
  %22 = load i8, ptr %21, align 1, !dbg !117
  %23 = sext i8 %22 to i32, !dbg !117
  %24 = icmp ne i32 %23, 37, !dbg !118
  br i1 %24, label %25, label %30, !dbg !119

25:                                               ; preds = %20
  %26 = load ptr, ptr %5, align 8, !dbg !120
  %27 = load ptr, ptr %6, align 8, !dbg !122
  %28 = load ptr, ptr %7, align 8, !dbg !123
  %29 = load i8, ptr %28, align 1, !dbg !124
  call void @put_char(ptr noundef %26, ptr noundef %27, i8 noundef signext %29), !dbg !125
  br label %592, !dbg !126

30:                                               ; preds = %20
  %31 = load ptr, ptr %7, align 8, !dbg !127
  %32 = getelementptr inbounds i8, ptr %31, i32 1, !dbg !127
  store ptr %32, ptr %7, align 8, !dbg !127
  %33 = load ptr, ptr %7, align 8, !dbg !129
  %34 = load i8, ptr %33, align 1, !dbg !130
  %35 = sext i8 %34 to i32, !dbg !130
  switch i32 %35, label %41 [
    i32 45, label %36
    i32 43, label %36
    i32 32, label %36
    i32 48, label %36
  ], !dbg !131

36:                                               ; preds = %30, %30, %30, %30
  %37 = load ptr, ptr %7, align 8, !dbg !132
  %38 = load i8, ptr %37, align 1, !dbg !134
  store i8 %38, ptr %9, align 1, !dbg !135
  %39 = load ptr, ptr %7, align 8, !dbg !136
  %40 = getelementptr inbounds i8, ptr %39, i32 1, !dbg !136
  store ptr %40, ptr %7, align 8, !dbg !136
  br label %42, !dbg !137

41:                                               ; preds = %30
  store i8 0, ptr %9, align 1, !dbg !138
  br label %42, !dbg !139

42:                                               ; preds = %41, %36
  %43 = load ptr, ptr %7, align 8, !dbg !140
  %44 = load i8, ptr %43, align 1, !dbg !142
  %45 = sext i8 %44 to i32, !dbg !142
  %46 = icmp sle i32 48, %45, !dbg !143
  br i1 %46, label %47, label %77, !dbg !144

47:                                               ; preds = %42
  %48 = load ptr, ptr %7, align 8, !dbg !145
  %49 = load i8, ptr %48, align 1, !dbg !146
  %50 = sext i8 %49 to i32, !dbg !146
  %51 = icmp sle i32 %50, 57, !dbg !147
  br i1 %51, label %52, label %77, !dbg !148

52:                                               ; preds = %47
  store i32 0, ptr %10, align 4, !dbg !149
  br label %53, !dbg !151

53:                                               ; preds = %65, %52
  %54 = load ptr, ptr %7, align 8, !dbg !152
  %55 = load i8, ptr %54, align 1, !dbg !153
  %56 = sext i8 %55 to i32, !dbg !153
  %57 = icmp sle i32 48, %56, !dbg !154
  br i1 %57, label %58, label %63, !dbg !155

58:                                               ; preds = %53
  %59 = load ptr, ptr %7, align 8, !dbg !156
  %60 = load i8, ptr %59, align 1, !dbg !157
  %61 = sext i8 %60 to i32, !dbg !157
  %62 = icmp sle i32 %61, 57, !dbg !158
  br label %63

63:                                               ; preds = %58, %53
  %64 = phi i1 [ false, %53 ], [ %62, %58 ], !dbg !159
  br i1 %64, label %65, label %76, !dbg !151

65:                                               ; preds = %63
  %66 = load i32, ptr %10, align 4, !dbg !160
  %67 = mul nsw i32 %66, 10, !dbg !160
  store i32 %67, ptr %10, align 4, !dbg !160
  %68 = load ptr, ptr %7, align 8, !dbg !162
  %69 = load i8, ptr %68, align 1, !dbg !163
  %70 = sext i8 %69 to i32, !dbg !163
  %71 = sub nsw i32 %70, 48, !dbg !164
  %72 = load i32, ptr %10, align 4, !dbg !165
  %73 = add nsw i32 %72, %71, !dbg !165
  store i32 %73, ptr %10, align 4, !dbg !165
  %74 = load ptr, ptr %7, align 8, !dbg !166
  %75 = getelementptr inbounds i8, ptr %74, i32 1, !dbg !166
  store ptr %75, ptr %7, align 8, !dbg !166
  br label %53, !dbg !151, !llvm.loop !167

76:                                               ; preds = %63
  br label %78, !dbg !170

77:                                               ; preds = %47, %42
  store i32 0, ptr %10, align 4, !dbg !171
  br label %78

78:                                               ; preds = %77, %76
  %79 = load ptr, ptr %7, align 8, !dbg !173
  %80 = load i8, ptr %79, align 1, !dbg !175
  %81 = sext i8 %80 to i32, !dbg !175
  %82 = icmp eq i32 %81, 46, !dbg !176
  br i1 %82, label %83, label %110, !dbg !177

83:                                               ; preds = %78
  %84 = load ptr, ptr %7, align 8, !dbg !178
  %85 = getelementptr inbounds i8, ptr %84, i32 1, !dbg !178
  store ptr %85, ptr %7, align 8, !dbg !178
  store i32 0, ptr %11, align 4, !dbg !180
  br label %86, !dbg !181

86:                                               ; preds = %98, %83
  %87 = load ptr, ptr %7, align 8, !dbg !182
  %88 = load i8, ptr %87, align 1, !dbg !183
  %89 = sext i8 %88 to i32, !dbg !183
  %90 = icmp sle i32 48, %89, !dbg !184
  br i1 %90, label %91, label %96, !dbg !185

91:                                               ; preds = %86
  %92 = load ptr, ptr %7, align 8, !dbg !186
  %93 = load i8, ptr %92, align 1, !dbg !187
  %94 = sext i8 %93 to i32, !dbg !187
  %95 = icmp sle i32 %94, 57, !dbg !188
  br label %96

96:                                               ; preds = %91, %86
  %97 = phi i1 [ false, %86 ], [ %95, %91 ], !dbg !189
  br i1 %97, label %98, label %109, !dbg !181

98:                                               ; preds = %96
  %99 = load i32, ptr %11, align 4, !dbg !190
  %100 = mul nsw i32 %99, 10, !dbg !190
  store i32 %100, ptr %11, align 4, !dbg !190
  %101 = load ptr, ptr %7, align 8, !dbg !192
  %102 = load i8, ptr %101, align 1, !dbg !193
  %103 = sext i8 %102 to i32, !dbg !193
  %104 = sub nsw i32 %103, 48, !dbg !194
  %105 = load i32, ptr %11, align 4, !dbg !195
  %106 = add nsw i32 %105, %104, !dbg !195
  store i32 %106, ptr %11, align 4, !dbg !195
  %107 = load ptr, ptr %7, align 8, !dbg !196
  %108 = getelementptr inbounds i8, ptr %107, i32 1, !dbg !196
  store ptr %108, ptr %7, align 8, !dbg !196
  br label %86, !dbg !181, !llvm.loop !197

109:                                              ; preds = %96
  br label %111, !dbg !199

110:                                              ; preds = %78
  store i32 1, ptr %11, align 4, !dbg !200
  br label %111

111:                                              ; preds = %110, %109
  %112 = load ptr, ptr %7, align 8, !dbg !202
  %113 = load i8, ptr %112, align 1, !dbg !203
  %114 = sext i8 %113 to i32, !dbg !203
  switch i32 %114, label %129 [
    i32 104, label %115
    i32 108, label %118
    i32 122, label %118
  ], !dbg !204

115:                                              ; preds = %111
  store i8 104, ptr %12, align 1, !dbg !205
  %116 = load ptr, ptr %7, align 8, !dbg !207
  %117 = getelementptr inbounds i8, ptr %116, i32 1, !dbg !207
  store ptr %117, ptr %7, align 8, !dbg !207
  br label %130, !dbg !208

118:                                              ; preds = %111, %111
  store i8 108, ptr %12, align 1, !dbg !209
  %119 = load ptr, ptr %7, align 8, !dbg !210
  %120 = getelementptr inbounds i8, ptr %119, i32 1, !dbg !210
  store ptr %120, ptr %7, align 8, !dbg !210
  %121 = load ptr, ptr %7, align 8, !dbg !211
  %122 = load i8, ptr %121, align 1, !dbg !213
  %123 = sext i8 %122 to i32, !dbg !213
  %124 = icmp eq i32 %123, 108, !dbg !214
  br i1 %124, label %125, label %128, !dbg !215

125:                                              ; preds = %118
  store i8 76, ptr %12, align 1, !dbg !216
  %126 = load ptr, ptr %7, align 8, !dbg !218
  %127 = getelementptr inbounds i8, ptr %126, i32 1, !dbg !218
  store ptr %127, ptr %7, align 8, !dbg !218
  br label %128, !dbg !219

128:                                              ; preds = %125, %118
  br label %130, !dbg !220

129:                                              ; preds = %111
  store i8 0, ptr %12, align 1, !dbg !221
  br label %130, !dbg !222

130:                                              ; preds = %129, %128, %115
  %131 = load ptr, ptr %7, align 8, !dbg !223
  %132 = load i8, ptr %131, align 1, !dbg !224
  %133 = sext i8 %132 to i32, !dbg !224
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
  ], !dbg !225

134:                                              ; preds = %130
  %135 = load ptr, ptr %5, align 8, !dbg !226
  %136 = load ptr, ptr %6, align 8, !dbg !228
  call void @put_char(ptr noundef %135, ptr noundef %136, i8 noundef signext 37), !dbg !229
  br label %590, !dbg !230

137:                                              ; preds = %130
  %138 = load ptr, ptr %5, align 8, !dbg !231
  %139 = load ptr, ptr %6, align 8, !dbg !232
  %140 = load ptr, ptr %8, align 8, !dbg !233
  %141 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 0, !dbg !233
  %142 = load i32, ptr %141, align 8, !dbg !233
  %143 = icmp ule i32 %142, 40, !dbg !233
  br i1 %143, label %144, label %149, !dbg !233

144:                                              ; preds = %137
  %145 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 3, !dbg !233
  %146 = load ptr, ptr %145, align 8, !dbg !233
  %147 = getelementptr i8, ptr %146, i32 %142, !dbg !233
  %148 = add i32 %142, 8, !dbg !233
  store i32 %148, ptr %141, align 8, !dbg !233
  br label %153, !dbg !233

149:                                              ; preds = %137
  %150 = getelementptr inbounds %struct.__va_list_tag, ptr %140, i32 0, i32 2, !dbg !233
  %151 = load ptr, ptr %150, align 8, !dbg !233
  %152 = getelementptr i8, ptr %151, i32 8, !dbg !233
  store ptr %152, ptr %150, align 8, !dbg !233
  br label %153, !dbg !233

153:                                              ; preds = %149, %144
  %154 = phi ptr [ %147, %144 ], [ %151, %149 ], !dbg !233
  %155 = load i32, ptr %154, align 4, !dbg !233
  %156 = trunc i32 %155 to i8, !dbg !234
  call void @put_char(ptr noundef %138, ptr noundef %139, i8 noundef signext %156), !dbg !235
  br label %590, !dbg !236

157:                                              ; preds = %130
  %158 = load i8, ptr %12, align 1, !dbg !237
  %159 = sext i8 %158 to i32, !dbg !237
  %160 = icmp eq i32 %159, 76, !dbg !239
  br i1 %160, label %161, label %178, !dbg !240

161:                                              ; preds = %157
  %162 = load ptr, ptr %8, align 8, !dbg !241
  %163 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 0, !dbg !241
  %164 = load i32, ptr %163, align 8, !dbg !241
  %165 = icmp ule i32 %164, 40, !dbg !241
  br i1 %165, label %166, label %171, !dbg !241

166:                                              ; preds = %161
  %167 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 3, !dbg !241
  %168 = load ptr, ptr %167, align 8, !dbg !241
  %169 = getelementptr i8, ptr %168, i32 %164, !dbg !241
  %170 = add i32 %164, 8, !dbg !241
  store i32 %170, ptr %163, align 8, !dbg !241
  br label %175, !dbg !241

171:                                              ; preds = %161
  %172 = getelementptr inbounds %struct.__va_list_tag, ptr %162, i32 0, i32 2, !dbg !241
  %173 = load ptr, ptr %172, align 8, !dbg !241
  %174 = getelementptr i8, ptr %173, i32 8, !dbg !241
  store ptr %174, ptr %172, align 8, !dbg !241
  br label %175, !dbg !241

175:                                              ; preds = %171, %166
  %176 = phi ptr [ %169, %166 ], [ %173, %171 ], !dbg !241
  %177 = load i64, ptr %176, align 8, !dbg !241
  store i64 %177, ptr %13, align 8, !dbg !243
  br label %242, !dbg !244

178:                                              ; preds = %157
  %179 = load i8, ptr %12, align 1, !dbg !245
  %180 = sext i8 %179 to i32, !dbg !245
  %181 = icmp eq i32 %180, 108, !dbg !247
  br i1 %181, label %182, label %199, !dbg !248

182:                                              ; preds = %178
  %183 = load ptr, ptr %8, align 8, !dbg !249
  %184 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 0, !dbg !249
  %185 = load i32, ptr %184, align 8, !dbg !249
  %186 = icmp ule i32 %185, 40, !dbg !249
  br i1 %186, label %187, label %192, !dbg !249

187:                                              ; preds = %182
  %188 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 3, !dbg !249
  %189 = load ptr, ptr %188, align 8, !dbg !249
  %190 = getelementptr i8, ptr %189, i32 %185, !dbg !249
  %191 = add i32 %185, 8, !dbg !249
  store i32 %191, ptr %184, align 8, !dbg !249
  br label %196, !dbg !249

192:                                              ; preds = %182
  %193 = getelementptr inbounds %struct.__va_list_tag, ptr %183, i32 0, i32 2, !dbg !249
  %194 = load ptr, ptr %193, align 8, !dbg !249
  %195 = getelementptr i8, ptr %194, i32 8, !dbg !249
  store ptr %195, ptr %193, align 8, !dbg !249
  br label %196, !dbg !249

196:                                              ; preds = %192, %187
  %197 = phi ptr [ %190, %187 ], [ %194, %192 ], !dbg !249
  %198 = load i64, ptr %197, align 8, !dbg !249
  store i64 %198, ptr %13, align 8, !dbg !251
  br label %241, !dbg !252

199:                                              ; preds = %178
  %200 = load i8, ptr %12, align 1, !dbg !253
  %201 = sext i8 %200 to i32, !dbg !253
  %202 = icmp eq i32 %201, 104, !dbg !255
  br i1 %202, label %203, label %222, !dbg !256

203:                                              ; preds = %199
  %204 = load ptr, ptr %8, align 8, !dbg !257
  %205 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 0, !dbg !257
  %206 = load i32, ptr %205, align 8, !dbg !257
  %207 = icmp ule i32 %206, 40, !dbg !257
  br i1 %207, label %208, label %213, !dbg !257

208:                                              ; preds = %203
  %209 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 3, !dbg !257
  %210 = load ptr, ptr %209, align 8, !dbg !257
  %211 = getelementptr i8, ptr %210, i32 %206, !dbg !257
  %212 = add i32 %206, 8, !dbg !257
  store i32 %212, ptr %205, align 8, !dbg !257
  br label %217, !dbg !257

213:                                              ; preds = %203
  %214 = getelementptr inbounds %struct.__va_list_tag, ptr %204, i32 0, i32 2, !dbg !257
  %215 = load ptr, ptr %214, align 8, !dbg !257
  %216 = getelementptr i8, ptr %215, i32 8, !dbg !257
  store ptr %216, ptr %214, align 8, !dbg !257
  br label %217, !dbg !257

217:                                              ; preds = %213, %208
  %218 = phi ptr [ %211, %208 ], [ %215, %213 ], !dbg !257
  %219 = load i32, ptr %218, align 4, !dbg !257
  %220 = trunc i32 %219 to i16, !dbg !259
  %221 = zext i16 %220 to i64, !dbg !259
  store i64 %221, ptr %13, align 8, !dbg !260
  br label %240, !dbg !261

222:                                              ; preds = %199
  %223 = load ptr, ptr %8, align 8, !dbg !262
  %224 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 0, !dbg !262
  %225 = load i32, ptr %224, align 8, !dbg !262
  %226 = icmp ule i32 %225, 40, !dbg !262
  br i1 %226, label %227, label %232, !dbg !262

227:                                              ; preds = %222
  %228 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 3, !dbg !262
  %229 = load ptr, ptr %228, align 8, !dbg !262
  %230 = getelementptr i8, ptr %229, i32 %225, !dbg !262
  %231 = add i32 %225, 8, !dbg !262
  store i32 %231, ptr %224, align 8, !dbg !262
  br label %236, !dbg !262

232:                                              ; preds = %222
  %233 = getelementptr inbounds %struct.__va_list_tag, ptr %223, i32 0, i32 2, !dbg !262
  %234 = load ptr, ptr %233, align 8, !dbg !262
  %235 = getelementptr i8, ptr %234, i32 8, !dbg !262
  store ptr %235, ptr %233, align 8, !dbg !262
  br label %236, !dbg !262

236:                                              ; preds = %232, %227
  %237 = phi ptr [ %230, %227 ], [ %234, %232 ], !dbg !262
  %238 = load i32, ptr %237, align 4, !dbg !262
  %239 = zext i32 %238 to i64, !dbg !262
  store i64 %239, ptr %13, align 8, !dbg !264
  br label %240

240:                                              ; preds = %236, %217
  br label %241

241:                                              ; preds = %240, %196
  br label %242

242:                                              ; preds = %241, %175
  %243 = load ptr, ptr %5, align 8, !dbg !265
  %244 = load ptr, ptr %6, align 8, !dbg !266
  %245 = load i8, ptr %9, align 1, !dbg !267
  %246 = load i32, ptr %10, align 4, !dbg !268
  %247 = sext i32 %246 to i64, !dbg !268
  %248 = load i32, ptr %11, align 4, !dbg !269
  %249 = sext i32 %248 to i64, !dbg !269
  %250 = load i64, ptr %13, align 8, !dbg !270
  call void @print_formated_integer(ptr noundef %243, ptr noundef %244, i8 noundef signext %245, i64 noundef %247, i64 noundef %249, i32 noundef 0, i64 noundef %250, i32 noundef 10, i32 noundef 0), !dbg !271
  br label %590, !dbg !272

251:                                              ; preds = %130
  %252 = load i8, ptr %12, align 1, !dbg !273
  %253 = sext i8 %252 to i32, !dbg !273
  %254 = icmp eq i32 %253, 76, !dbg !275
  br i1 %254, label %255, label %272, !dbg !276

255:                                              ; preds = %251
  %256 = load ptr, ptr %8, align 8, !dbg !277
  %257 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 0, !dbg !277
  %258 = load i32, ptr %257, align 8, !dbg !277
  %259 = icmp ule i32 %258, 40, !dbg !277
  br i1 %259, label %260, label %265, !dbg !277

260:                                              ; preds = %255
  %261 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 3, !dbg !277
  %262 = load ptr, ptr %261, align 8, !dbg !277
  %263 = getelementptr i8, ptr %262, i32 %258, !dbg !277
  %264 = add i32 %258, 8, !dbg !277
  store i32 %264, ptr %257, align 8, !dbg !277
  br label %269, !dbg !277

265:                                              ; preds = %255
  %266 = getelementptr inbounds %struct.__va_list_tag, ptr %256, i32 0, i32 2, !dbg !277
  %267 = load ptr, ptr %266, align 8, !dbg !277
  %268 = getelementptr i8, ptr %267, i32 8, !dbg !277
  store ptr %268, ptr %266, align 8, !dbg !277
  br label %269, !dbg !277

269:                                              ; preds = %265, %260
  %270 = phi ptr [ %263, %260 ], [ %267, %265 ], !dbg !277
  %271 = load i64, ptr %270, align 8, !dbg !277
  store i64 %271, ptr %13, align 8, !dbg !279
  br label %336, !dbg !280

272:                                              ; preds = %251
  %273 = load i8, ptr %12, align 1, !dbg !281
  %274 = sext i8 %273 to i32, !dbg !281
  %275 = icmp eq i32 %274, 108, !dbg !283
  br i1 %275, label %276, label %293, !dbg !284

276:                                              ; preds = %272
  %277 = load ptr, ptr %8, align 8, !dbg !285
  %278 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 0, !dbg !285
  %279 = load i32, ptr %278, align 8, !dbg !285
  %280 = icmp ule i32 %279, 40, !dbg !285
  br i1 %280, label %281, label %286, !dbg !285

281:                                              ; preds = %276
  %282 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 3, !dbg !285
  %283 = load ptr, ptr %282, align 8, !dbg !285
  %284 = getelementptr i8, ptr %283, i32 %279, !dbg !285
  %285 = add i32 %279, 8, !dbg !285
  store i32 %285, ptr %278, align 8, !dbg !285
  br label %290, !dbg !285

286:                                              ; preds = %276
  %287 = getelementptr inbounds %struct.__va_list_tag, ptr %277, i32 0, i32 2, !dbg !285
  %288 = load ptr, ptr %287, align 8, !dbg !285
  %289 = getelementptr i8, ptr %288, i32 8, !dbg !285
  store ptr %289, ptr %287, align 8, !dbg !285
  br label %290, !dbg !285

290:                                              ; preds = %286, %281
  %291 = phi ptr [ %284, %281 ], [ %288, %286 ], !dbg !285
  %292 = load i64, ptr %291, align 8, !dbg !285
  store i64 %292, ptr %13, align 8, !dbg !287
  br label %335, !dbg !288

293:                                              ; preds = %272
  %294 = load i8, ptr %12, align 1, !dbg !289
  %295 = sext i8 %294 to i32, !dbg !289
  %296 = icmp eq i32 %295, 104, !dbg !291
  br i1 %296, label %297, label %316, !dbg !292

297:                                              ; preds = %293
  %298 = load ptr, ptr %8, align 8, !dbg !293
  %299 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 0, !dbg !293
  %300 = load i32, ptr %299, align 8, !dbg !293
  %301 = icmp ule i32 %300, 40, !dbg !293
  br i1 %301, label %302, label %307, !dbg !293

302:                                              ; preds = %297
  %303 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 3, !dbg !293
  %304 = load ptr, ptr %303, align 8, !dbg !293
  %305 = getelementptr i8, ptr %304, i32 %300, !dbg !293
  %306 = add i32 %300, 8, !dbg !293
  store i32 %306, ptr %299, align 8, !dbg !293
  br label %311, !dbg !293

307:                                              ; preds = %297
  %308 = getelementptr inbounds %struct.__va_list_tag, ptr %298, i32 0, i32 2, !dbg !293
  %309 = load ptr, ptr %308, align 8, !dbg !293
  %310 = getelementptr i8, ptr %309, i32 8, !dbg !293
  store ptr %310, ptr %308, align 8, !dbg !293
  br label %311, !dbg !293

311:                                              ; preds = %307, %302
  %312 = phi ptr [ %305, %302 ], [ %309, %307 ], !dbg !293
  %313 = load i32, ptr %312, align 4, !dbg !293
  %314 = trunc i32 %313 to i16, !dbg !295
  %315 = zext i16 %314 to i64, !dbg !295
  store i64 %315, ptr %13, align 8, !dbg !296
  br label %334, !dbg !297

316:                                              ; preds = %293
  %317 = load ptr, ptr %8, align 8, !dbg !298
  %318 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 0, !dbg !298
  %319 = load i32, ptr %318, align 8, !dbg !298
  %320 = icmp ule i32 %319, 40, !dbg !298
  br i1 %320, label %321, label %326, !dbg !298

321:                                              ; preds = %316
  %322 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 3, !dbg !298
  %323 = load ptr, ptr %322, align 8, !dbg !298
  %324 = getelementptr i8, ptr %323, i32 %319, !dbg !298
  %325 = add i32 %319, 8, !dbg !298
  store i32 %325, ptr %318, align 8, !dbg !298
  br label %330, !dbg !298

326:                                              ; preds = %316
  %327 = getelementptr inbounds %struct.__va_list_tag, ptr %317, i32 0, i32 2, !dbg !298
  %328 = load ptr, ptr %327, align 8, !dbg !298
  %329 = getelementptr i8, ptr %328, i32 8, !dbg !298
  store ptr %329, ptr %327, align 8, !dbg !298
  br label %330, !dbg !298

330:                                              ; preds = %326, %321
  %331 = phi ptr [ %324, %321 ], [ %328, %326 ], !dbg !298
  %332 = load i32, ptr %331, align 4, !dbg !298
  %333 = zext i32 %332 to i64, !dbg !298
  store i64 %333, ptr %13, align 8, !dbg !300
  br label %334

334:                                              ; preds = %330, %311
  br label %335

335:                                              ; preds = %334, %290
  br label %336

336:                                              ; preds = %335, %269
  %337 = load ptr, ptr %5, align 8, !dbg !301
  %338 = load ptr, ptr %6, align 8, !dbg !302
  %339 = load i8, ptr %9, align 1, !dbg !303
  %340 = load i32, ptr %10, align 4, !dbg !304
  %341 = sext i32 %340 to i64, !dbg !304
  %342 = load i32, ptr %11, align 4, !dbg !305
  %343 = sext i32 %342 to i64, !dbg !305
  %344 = load i64, ptr %13, align 8, !dbg !306
  call void @print_formated_integer(ptr noundef %337, ptr noundef %338, i8 noundef signext %339, i64 noundef %341, i64 noundef %343, i32 noundef 0, i64 noundef %344, i32 noundef 8, i32 noundef 0), !dbg !307
  br label %590, !dbg !308

345:                                              ; preds = %130, %130
  %346 = load i8, ptr %12, align 1, !dbg !309
  %347 = sext i8 %346 to i32, !dbg !309
  %348 = icmp eq i32 %347, 76, !dbg !311
  br i1 %348, label %349, label %366, !dbg !312

349:                                              ; preds = %345
  %350 = load ptr, ptr %8, align 8, !dbg !313
  %351 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 0, !dbg !313
  %352 = load i32, ptr %351, align 8, !dbg !313
  %353 = icmp ule i32 %352, 40, !dbg !313
  br i1 %353, label %354, label %359, !dbg !313

354:                                              ; preds = %349
  %355 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 3, !dbg !313
  %356 = load ptr, ptr %355, align 8, !dbg !313
  %357 = getelementptr i8, ptr %356, i32 %352, !dbg !313
  %358 = add i32 %352, 8, !dbg !313
  store i32 %358, ptr %351, align 8, !dbg !313
  br label %363, !dbg !313

359:                                              ; preds = %349
  %360 = getelementptr inbounds %struct.__va_list_tag, ptr %350, i32 0, i32 2, !dbg !313
  %361 = load ptr, ptr %360, align 8, !dbg !313
  %362 = getelementptr i8, ptr %361, i32 8, !dbg !313
  store ptr %362, ptr %360, align 8, !dbg !313
  br label %363, !dbg !313

363:                                              ; preds = %359, %354
  %364 = phi ptr [ %357, %354 ], [ %361, %359 ], !dbg !313
  %365 = load i64, ptr %364, align 8, !dbg !313
  store i64 %365, ptr %13, align 8, !dbg !315
  br label %430, !dbg !316

366:                                              ; preds = %345
  %367 = load i8, ptr %12, align 1, !dbg !317
  %368 = sext i8 %367 to i32, !dbg !317
  %369 = icmp eq i32 %368, 108, !dbg !319
  br i1 %369, label %370, label %387, !dbg !320

370:                                              ; preds = %366
  %371 = load ptr, ptr %8, align 8, !dbg !321
  %372 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 0, !dbg !321
  %373 = load i32, ptr %372, align 8, !dbg !321
  %374 = icmp ule i32 %373, 40, !dbg !321
  br i1 %374, label %375, label %380, !dbg !321

375:                                              ; preds = %370
  %376 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 3, !dbg !321
  %377 = load ptr, ptr %376, align 8, !dbg !321
  %378 = getelementptr i8, ptr %377, i32 %373, !dbg !321
  %379 = add i32 %373, 8, !dbg !321
  store i32 %379, ptr %372, align 8, !dbg !321
  br label %384, !dbg !321

380:                                              ; preds = %370
  %381 = getelementptr inbounds %struct.__va_list_tag, ptr %371, i32 0, i32 2, !dbg !321
  %382 = load ptr, ptr %381, align 8, !dbg !321
  %383 = getelementptr i8, ptr %382, i32 8, !dbg !321
  store ptr %383, ptr %381, align 8, !dbg !321
  br label %384, !dbg !321

384:                                              ; preds = %380, %375
  %385 = phi ptr [ %378, %375 ], [ %382, %380 ], !dbg !321
  %386 = load i64, ptr %385, align 8, !dbg !321
  store i64 %386, ptr %13, align 8, !dbg !323
  br label %429, !dbg !324

387:                                              ; preds = %366
  %388 = load i8, ptr %12, align 1, !dbg !325
  %389 = sext i8 %388 to i32, !dbg !325
  %390 = icmp eq i32 %389, 104, !dbg !327
  br i1 %390, label %391, label %410, !dbg !328

391:                                              ; preds = %387
  %392 = load ptr, ptr %8, align 8, !dbg !329
  %393 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 0, !dbg !329
  %394 = load i32, ptr %393, align 8, !dbg !329
  %395 = icmp ule i32 %394, 40, !dbg !329
  br i1 %395, label %396, label %401, !dbg !329

396:                                              ; preds = %391
  %397 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 3, !dbg !329
  %398 = load ptr, ptr %397, align 8, !dbg !329
  %399 = getelementptr i8, ptr %398, i32 %394, !dbg !329
  %400 = add i32 %394, 8, !dbg !329
  store i32 %400, ptr %393, align 8, !dbg !329
  br label %405, !dbg !329

401:                                              ; preds = %391
  %402 = getelementptr inbounds %struct.__va_list_tag, ptr %392, i32 0, i32 2, !dbg !329
  %403 = load ptr, ptr %402, align 8, !dbg !329
  %404 = getelementptr i8, ptr %403, i32 8, !dbg !329
  store ptr %404, ptr %402, align 8, !dbg !329
  br label %405, !dbg !329

405:                                              ; preds = %401, %396
  %406 = phi ptr [ %399, %396 ], [ %403, %401 ], !dbg !329
  %407 = load i32, ptr %406, align 4, !dbg !329
  %408 = trunc i32 %407 to i16, !dbg !331
  %409 = zext i16 %408 to i64, !dbg !331
  store i64 %409, ptr %13, align 8, !dbg !332
  br label %428, !dbg !333

410:                                              ; preds = %387
  %411 = load ptr, ptr %8, align 8, !dbg !334
  %412 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 0, !dbg !334
  %413 = load i32, ptr %412, align 8, !dbg !334
  %414 = icmp ule i32 %413, 40, !dbg !334
  br i1 %414, label %415, label %420, !dbg !334

415:                                              ; preds = %410
  %416 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 3, !dbg !334
  %417 = load ptr, ptr %416, align 8, !dbg !334
  %418 = getelementptr i8, ptr %417, i32 %413, !dbg !334
  %419 = add i32 %413, 8, !dbg !334
  store i32 %419, ptr %412, align 8, !dbg !334
  br label %424, !dbg !334

420:                                              ; preds = %410
  %421 = getelementptr inbounds %struct.__va_list_tag, ptr %411, i32 0, i32 2, !dbg !334
  %422 = load ptr, ptr %421, align 8, !dbg !334
  %423 = getelementptr i8, ptr %422, i32 8, !dbg !334
  store ptr %423, ptr %421, align 8, !dbg !334
  br label %424, !dbg !334

424:                                              ; preds = %420, %415
  %425 = phi ptr [ %418, %415 ], [ %422, %420 ], !dbg !334
  %426 = load i32, ptr %425, align 4, !dbg !334
  %427 = zext i32 %426 to i64, !dbg !334
  store i64 %427, ptr %13, align 8, !dbg !336
  br label %428

428:                                              ; preds = %424, %405
  br label %429

429:                                              ; preds = %428, %384
  br label %430

430:                                              ; preds = %429, %363
  %431 = load ptr, ptr %5, align 8, !dbg !337
  %432 = load ptr, ptr %6, align 8, !dbg !338
  %433 = load i8, ptr %9, align 1, !dbg !339
  %434 = load i32, ptr %10, align 4, !dbg !340
  %435 = sext i32 %434 to i64, !dbg !340
  %436 = load i32, ptr %11, align 4, !dbg !341
  %437 = sext i32 %436 to i64, !dbg !341
  %438 = load i64, ptr %13, align 8, !dbg !342
  %439 = load ptr, ptr %7, align 8, !dbg !343
  %440 = load i8, ptr %439, align 1, !dbg !344
  %441 = sext i8 %440 to i32, !dbg !344
  %442 = icmp eq i32 %441, 88, !dbg !345
  %443 = zext i1 %442 to i32, !dbg !345
  call void @print_formated_integer(ptr noundef %431, ptr noundef %432, i8 noundef signext %433, i64 noundef %435, i64 noundef %437, i32 noundef 0, i64 noundef %438, i32 noundef 16, i32 noundef %443), !dbg !346
  br label %590, !dbg !347

444:                                              ; preds = %130, %130
  %445 = load i8, ptr %12, align 1, !dbg !348
  %446 = sext i8 %445 to i32, !dbg !348
  %447 = icmp eq i32 %446, 76, !dbg !350
  br i1 %447, label %448, label %465, !dbg !351

448:                                              ; preds = %444
  %449 = load ptr, ptr %8, align 8, !dbg !352
  %450 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 0, !dbg !352
  %451 = load i32, ptr %450, align 8, !dbg !352
  %452 = icmp ule i32 %451, 40, !dbg !352
  br i1 %452, label %453, label %458, !dbg !352

453:                                              ; preds = %448
  %454 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 3, !dbg !352
  %455 = load ptr, ptr %454, align 8, !dbg !352
  %456 = getelementptr i8, ptr %455, i32 %451, !dbg !352
  %457 = add i32 %451, 8, !dbg !352
  store i32 %457, ptr %450, align 8, !dbg !352
  br label %462, !dbg !352

458:                                              ; preds = %448
  %459 = getelementptr inbounds %struct.__va_list_tag, ptr %449, i32 0, i32 2, !dbg !352
  %460 = load ptr, ptr %459, align 8, !dbg !352
  %461 = getelementptr i8, ptr %460, i32 8, !dbg !352
  store ptr %461, ptr %459, align 8, !dbg !352
  br label %462, !dbg !352

462:                                              ; preds = %458, %453
  %463 = phi ptr [ %456, %453 ], [ %460, %458 ], !dbg !352
  %464 = load i64, ptr %463, align 8, !dbg !352
  store i64 %464, ptr %13, align 8, !dbg !354
  br label %529, !dbg !355

465:                                              ; preds = %444
  %466 = load i8, ptr %12, align 1, !dbg !356
  %467 = sext i8 %466 to i32, !dbg !356
  %468 = icmp eq i32 %467, 108, !dbg !358
  br i1 %468, label %469, label %486, !dbg !359

469:                                              ; preds = %465
  %470 = load ptr, ptr %8, align 8, !dbg !360
  %471 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 0, !dbg !360
  %472 = load i32, ptr %471, align 8, !dbg !360
  %473 = icmp ule i32 %472, 40, !dbg !360
  br i1 %473, label %474, label %479, !dbg !360

474:                                              ; preds = %469
  %475 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 3, !dbg !360
  %476 = load ptr, ptr %475, align 8, !dbg !360
  %477 = getelementptr i8, ptr %476, i32 %472, !dbg !360
  %478 = add i32 %472, 8, !dbg !360
  store i32 %478, ptr %471, align 8, !dbg !360
  br label %483, !dbg !360

479:                                              ; preds = %469
  %480 = getelementptr inbounds %struct.__va_list_tag, ptr %470, i32 0, i32 2, !dbg !360
  %481 = load ptr, ptr %480, align 8, !dbg !360
  %482 = getelementptr i8, ptr %481, i32 8, !dbg !360
  store ptr %482, ptr %480, align 8, !dbg !360
  br label %483, !dbg !360

483:                                              ; preds = %479, %474
  %484 = phi ptr [ %477, %474 ], [ %481, %479 ], !dbg !360
  %485 = load i64, ptr %484, align 8, !dbg !360
  store i64 %485, ptr %13, align 8, !dbg !362
  br label %528, !dbg !363

486:                                              ; preds = %465
  %487 = load i8, ptr %12, align 1, !dbg !364
  %488 = sext i8 %487 to i32, !dbg !364
  %489 = icmp eq i32 %488, 104, !dbg !366
  br i1 %489, label %490, label %509, !dbg !367

490:                                              ; preds = %486
  %491 = load ptr, ptr %8, align 8, !dbg !368
  %492 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 0, !dbg !368
  %493 = load i32, ptr %492, align 8, !dbg !368
  %494 = icmp ule i32 %493, 40, !dbg !368
  br i1 %494, label %495, label %500, !dbg !368

495:                                              ; preds = %490
  %496 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 3, !dbg !368
  %497 = load ptr, ptr %496, align 8, !dbg !368
  %498 = getelementptr i8, ptr %497, i32 %493, !dbg !368
  %499 = add i32 %493, 8, !dbg !368
  store i32 %499, ptr %492, align 8, !dbg !368
  br label %504, !dbg !368

500:                                              ; preds = %490
  %501 = getelementptr inbounds %struct.__va_list_tag, ptr %491, i32 0, i32 2, !dbg !368
  %502 = load ptr, ptr %501, align 8, !dbg !368
  %503 = getelementptr i8, ptr %502, i32 8, !dbg !368
  store ptr %503, ptr %501, align 8, !dbg !368
  br label %504, !dbg !368

504:                                              ; preds = %500, %495
  %505 = phi ptr [ %498, %495 ], [ %502, %500 ], !dbg !368
  %506 = load i32, ptr %505, align 4, !dbg !368
  %507 = trunc i32 %506 to i16, !dbg !370
  %508 = sext i16 %507 to i64, !dbg !370
  store i64 %508, ptr %13, align 8, !dbg !371
  br label %527, !dbg !372

509:                                              ; preds = %486
  %510 = load ptr, ptr %8, align 8, !dbg !373
  %511 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 0, !dbg !373
  %512 = load i32, ptr %511, align 8, !dbg !373
  %513 = icmp ule i32 %512, 40, !dbg !373
  br i1 %513, label %514, label %519, !dbg !373

514:                                              ; preds = %509
  %515 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 3, !dbg !373
  %516 = load ptr, ptr %515, align 8, !dbg !373
  %517 = getelementptr i8, ptr %516, i32 %512, !dbg !373
  %518 = add i32 %512, 8, !dbg !373
  store i32 %518, ptr %511, align 8, !dbg !373
  br label %523, !dbg !373

519:                                              ; preds = %509
  %520 = getelementptr inbounds %struct.__va_list_tag, ptr %510, i32 0, i32 2, !dbg !373
  %521 = load ptr, ptr %520, align 8, !dbg !373
  %522 = getelementptr i8, ptr %521, i32 8, !dbg !373
  store ptr %522, ptr %520, align 8, !dbg !373
  br label %523, !dbg !373

523:                                              ; preds = %519, %514
  %524 = phi ptr [ %517, %514 ], [ %521, %519 ], !dbg !373
  %525 = load i32, ptr %524, align 4, !dbg !373
  %526 = sext i32 %525 to i64, !dbg !373
  store i64 %526, ptr %13, align 8, !dbg !375
  br label %527

527:                                              ; preds = %523, %504
  br label %528

528:                                              ; preds = %527, %483
  br label %529

529:                                              ; preds = %528, %462
  %530 = load ptr, ptr %5, align 8, !dbg !376
  %531 = load ptr, ptr %6, align 8, !dbg !377
  %532 = load i8, ptr %9, align 1, !dbg !378
  %533 = load i32, ptr %10, align 4, !dbg !379
  %534 = sext i32 %533 to i64, !dbg !379
  %535 = load i32, ptr %11, align 4, !dbg !380
  %536 = sext i32 %535 to i64, !dbg !380
  %537 = load i64, ptr %13, align 8, !dbg !381
  call void @print_formated_integer(ptr noundef %530, ptr noundef %531, i8 noundef signext %532, i64 noundef %534, i64 noundef %536, i32 noundef 1, i64 noundef %537, i32 noundef 10, i32 noundef 0), !dbg !382
  br label %590, !dbg !383

538:                                              ; preds = %130
  %539 = load ptr, ptr %8, align 8, !dbg !384
  %540 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 0, !dbg !384
  %541 = load i32, ptr %540, align 8, !dbg !384
  %542 = icmp ule i32 %541, 40, !dbg !384
  br i1 %542, label %543, label %548, !dbg !384

543:                                              ; preds = %538
  %544 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 3, !dbg !384
  %545 = load ptr, ptr %544, align 8, !dbg !384
  %546 = getelementptr i8, ptr %545, i32 %541, !dbg !384
  %547 = add i32 %541, 8, !dbg !384
  store i32 %547, ptr %540, align 8, !dbg !384
  br label %552, !dbg !384

548:                                              ; preds = %538
  %549 = getelementptr inbounds %struct.__va_list_tag, ptr %539, i32 0, i32 2, !dbg !384
  %550 = load ptr, ptr %549, align 8, !dbg !384
  %551 = getelementptr i8, ptr %550, i32 8, !dbg !384
  store ptr %551, ptr %549, align 8, !dbg !384
  br label %552, !dbg !384

552:                                              ; preds = %548, %543
  %553 = phi ptr [ %546, %543 ], [ %550, %548 ], !dbg !384
  %554 = load ptr, ptr %553, align 8, !dbg !384
  store ptr %554, ptr %14, align 8, !dbg !385
  %555 = load ptr, ptr %5, align 8, !dbg !386
  %556 = load ptr, ptr %6, align 8, !dbg !387
  %557 = load i32, ptr %10, align 4, !dbg !388
  %558 = sext i32 %557 to i64, !dbg !388
  %559 = load ptr, ptr %14, align 8, !dbg !389
  %560 = ptrtoint ptr %559 to i64, !dbg !390
  call void @print_formated_integer(ptr noundef %555, ptr noundef %556, i8 noundef signext 48, i64 noundef %558, i64 noundef 16, i32 noundef 0, i64 noundef %560, i32 noundef 16, i32 noundef 0), !dbg !391
  br label %590, !dbg !392

561:                                              ; preds = %130
  %562 = load ptr, ptr %8, align 8, !dbg !393
  %563 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 0, !dbg !393
  %564 = load i32, ptr %563, align 8, !dbg !393
  %565 = icmp ule i32 %564, 40, !dbg !393
  br i1 %565, label %566, label %571, !dbg !393

566:                                              ; preds = %561
  %567 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 3, !dbg !393
  %568 = load ptr, ptr %567, align 8, !dbg !393
  %569 = getelementptr i8, ptr %568, i32 %564, !dbg !393
  %570 = add i32 %564, 8, !dbg !393
  store i32 %570, ptr %563, align 8, !dbg !393
  br label %575, !dbg !393

571:                                              ; preds = %561
  %572 = getelementptr inbounds %struct.__va_list_tag, ptr %562, i32 0, i32 2, !dbg !393
  %573 = load ptr, ptr %572, align 8, !dbg !393
  %574 = getelementptr i8, ptr %573, i32 8, !dbg !393
  store ptr %574, ptr %572, align 8, !dbg !393
  br label %575, !dbg !393

575:                                              ; preds = %571, %566
  %576 = phi ptr [ %569, %566 ], [ %573, %571 ], !dbg !393
  %577 = load ptr, ptr %576, align 8, !dbg !393
  store ptr %577, ptr %14, align 8, !dbg !394
  %578 = load ptr, ptr %5, align 8, !dbg !395
  %579 = load ptr, ptr %6, align 8, !dbg !396
  %580 = load i8, ptr %9, align 1, !dbg !397
  %581 = load i32, ptr %10, align 4, !dbg !398
  %582 = load ptr, ptr %14, align 8, !dbg !399
  call void @print_formated_string(ptr noundef %578, ptr noundef %579, i8 noundef signext %580, i32 noundef %581, ptr noundef %582), !dbg !400
  br label %590, !dbg !401

583:                                              ; preds = %130
  %584 = load ptr, ptr %5, align 8, !dbg !402
  %585 = load ptr, ptr %6, align 8, !dbg !403
  call void @put_char(ptr noundef %584, ptr noundef %585, i8 noundef signext 37), !dbg !404
  %586 = load ptr, ptr %5, align 8, !dbg !405
  %587 = load ptr, ptr %6, align 8, !dbg !406
  %588 = load ptr, ptr %7, align 8, !dbg !407
  %589 = load i8, ptr %588, align 1, !dbg !408
  call void @put_char(ptr noundef %586, ptr noundef %587, i8 noundef signext %589), !dbg !409
  br label %590, !dbg !410

590:                                              ; preds = %583, %575, %552, %529, %430, %336, %242, %153, %134
  %591 = load i32, ptr %11, align 4, !dbg !411
  br label %592

592:                                              ; preds = %590, %25
  br label %593, !dbg !412

593:                                              ; preds = %592
  %594 = load ptr, ptr %7, align 8, !dbg !413
  %595 = getelementptr inbounds i8, ptr %594, i32 1, !dbg !413
  store ptr %595, ptr %7, align 8, !dbg !413
  br label %15, !dbg !414, !llvm.loop !415

596:                                              ; preds = %15
  ret i32 0, !dbg !417
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @sout(ptr noundef %0, i8 noundef signext %1) #0 !dbg !418 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !419, metadata !DIExpression()), !dbg !420
  store i8 %1, ptr %4, align 1
  call void @llvm.dbg.declare(metadata ptr %4, metadata !421, metadata !DIExpression()), !dbg !422
  call void @llvm.dbg.declare(metadata ptr %5, metadata !423, metadata !DIExpression()), !dbg !424
  %6 = load ptr, ptr %3, align 8, !dbg !425
  store ptr %6, ptr %5, align 8, !dbg !424
  %7 = load i8, ptr %4, align 1, !dbg !426
  %8 = load ptr, ptr %5, align 8, !dbg !427
  %9 = load ptr, ptr %8, align 8, !dbg !428
  store i8 %7, ptr %9, align 1, !dbg !429
  %10 = load ptr, ptr %5, align 8, !dbg !430
  %11 = load ptr, ptr %10, align 8, !dbg !431
  %12 = getelementptr inbounds i8, ptr %11, i32 1, !dbg !431
  store ptr %12, ptr %10, align 8, !dbg !431
  ret void, !dbg !432
}

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !433 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca [64 x i8], align 16
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !436, metadata !DIExpression()), !dbg !437
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !438, metadata !DIExpression()), !dbg !439
  call void @llvm.dbg.declare(metadata ptr %6, metadata !440, metadata !DIExpression()), !dbg !444
  %7 = getelementptr inbounds [64 x i8], ptr %6, i64 0, i64 0, !dbg !445
  %8 = call i32 (ptr, ptr, ...) @sprintf(ptr noundef %7, ptr noundef @.str, ptr noundef @.str.1), !dbg !446
  ret i32 0, !dbg !447
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @put_char(ptr noundef %0, ptr noundef %1, i8 noundef signext %2) #0 !dbg !448 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  store ptr %0, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !451, metadata !DIExpression()), !dbg !452
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !453, metadata !DIExpression()), !dbg !454
  store i8 %2, ptr %6, align 1
  call void @llvm.dbg.declare(metadata ptr %6, metadata !455, metadata !DIExpression()), !dbg !456
  %7 = load ptr, ptr %4, align 8, !dbg !457
  %8 = load ptr, ptr %5, align 8, !dbg !458
  %9 = load i8, ptr %6, align 1, !dbg !459
  call void %7(ptr noundef %8, i8 noundef signext %9), !dbg !460
  ret void, !dbg !461
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_integer(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i64 noundef %3, i64 noundef %4, i32 noundef %5, i64 noundef %6, i32 noundef %7, i32 noundef %8) #0 !dbg !462 {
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
  call void @llvm.dbg.declare(metadata ptr %10, metadata !467, metadata !DIExpression()), !dbg !468
  store ptr %1, ptr %11, align 8
  call void @llvm.dbg.declare(metadata ptr %11, metadata !469, metadata !DIExpression()), !dbg !470
  store i8 %2, ptr %12, align 1
  call void @llvm.dbg.declare(metadata ptr %12, metadata !471, metadata !DIExpression()), !dbg !472
  store i64 %3, ptr %13, align 8
  call void @llvm.dbg.declare(metadata ptr %13, metadata !473, metadata !DIExpression()), !dbg !474
  store i64 %4, ptr %14, align 8
  call void @llvm.dbg.declare(metadata ptr %14, metadata !475, metadata !DIExpression()), !dbg !476
  store i32 %5, ptr %15, align 4
  call void @llvm.dbg.declare(metadata ptr %15, metadata !477, metadata !DIExpression()), !dbg !478
  store i64 %6, ptr %16, align 8
  call void @llvm.dbg.declare(metadata ptr %16, metadata !479, metadata !DIExpression()), !dbg !480
  store i32 %7, ptr %17, align 4
  call void @llvm.dbg.declare(metadata ptr %17, metadata !481, metadata !DIExpression()), !dbg !482
  store i32 %8, ptr %18, align 4
  call void @llvm.dbg.declare(metadata ptr %18, metadata !483, metadata !DIExpression()), !dbg !484
  call void @llvm.dbg.declare(metadata ptr %19, metadata !485, metadata !DIExpression()), !dbg !486
  call void @llvm.dbg.declare(metadata ptr %20, metadata !487, metadata !DIExpression()), !dbg !491
  call void @llvm.dbg.declare(metadata ptr %21, metadata !492, metadata !DIExpression()), !dbg !493
  %22 = load i64, ptr %13, align 8, !dbg !494
  %23 = load i32, ptr %15, align 4, !dbg !495
  %24 = icmp ne i32 %23, 0, !dbg !495
  br i1 %24, label %25, label %63, !dbg !497

25:                                               ; preds = %9
  %26 = load i64, ptr %16, align 8, !dbg !498
  %27 = icmp slt i64 %26, 0, !dbg !501
  br i1 %27, label %28, label %37, !dbg !502

28:                                               ; preds = %25
  store i8 45, ptr %19, align 1, !dbg !503
  %29 = load i64, ptr %16, align 8, !dbg !505
  %30 = sub nsw i64 0, %29, !dbg !506
  store i64 %30, ptr %16, align 8, !dbg !507
  %31 = load i64, ptr %13, align 8, !dbg !508
  %32 = icmp ugt i64 %31, 0, !dbg !510
  br i1 %32, label %33, label %36, !dbg !511

33:                                               ; preds = %28
  %34 = load i64, ptr %13, align 8, !dbg !512
  %35 = add i64 %34, -1, !dbg !512
  store i64 %35, ptr %13, align 8, !dbg !512
  br label %36, !dbg !514

36:                                               ; preds = %33, %28
  br label %62, !dbg !515

37:                                               ; preds = %25
  %38 = load i8, ptr %12, align 1, !dbg !516
  %39 = sext i8 %38 to i32, !dbg !516
  %40 = icmp eq i32 %39, 43, !dbg !518
  br i1 %40, label %41, label %48, !dbg !519

41:                                               ; preds = %37
  store i8 43, ptr %19, align 1, !dbg !520
  %42 = load i64, ptr %13, align 8, !dbg !522
  %43 = icmp ugt i64 %42, 0, !dbg !524
  br i1 %43, label %44, label %47, !dbg !525

44:                                               ; preds = %41
  %45 = load i64, ptr %13, align 8, !dbg !526
  %46 = add i64 %45, -1, !dbg !526
  store i64 %46, ptr %13, align 8, !dbg !526
  br label %47, !dbg !528

47:                                               ; preds = %44, %41
  br label %61, !dbg !529

48:                                               ; preds = %37
  %49 = load i8, ptr %12, align 1, !dbg !530
  %50 = sext i8 %49 to i32, !dbg !530
  %51 = icmp eq i32 %50, 32, !dbg !532
  br i1 %51, label %52, label %59, !dbg !533

52:                                               ; preds = %48
  store i8 32, ptr %19, align 1, !dbg !534
  %53 = load i64, ptr %13, align 8, !dbg !536
  %54 = icmp ugt i64 %53, 0, !dbg !538
  br i1 %54, label %55, label %58, !dbg !539

55:                                               ; preds = %52
  %56 = load i64, ptr %13, align 8, !dbg !540
  %57 = add i64 %56, -1, !dbg !540
  store i64 %57, ptr %13, align 8, !dbg !540
  br label %58, !dbg !542

58:                                               ; preds = %55, %52
  br label %60, !dbg !543

59:                                               ; preds = %48
  store i8 0, ptr %19, align 1, !dbg !544
  br label %60

60:                                               ; preds = %59, %58
  br label %61

61:                                               ; preds = %60, %47
  br label %62

62:                                               ; preds = %61, %36
  br label %64, !dbg !546

63:                                               ; preds = %9
  store i8 0, ptr %19, align 1, !dbg !547
  br label %64

64:                                               ; preds = %63, %62
  %65 = load i64, ptr %16, align 8, !dbg !549
  %66 = icmp eq i64 %65, 0, !dbg !551
  br i1 %66, label %67, label %70, !dbg !552

67:                                               ; preds = %64
  %68 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !553
  %69 = call ptr @strcpy(ptr noundef %68, ptr noundef @.str.2), !dbg !555
  br label %76, !dbg !556

70:                                               ; preds = %64
  %71 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !557
  %72 = load i64, ptr %16, align 8, !dbg !559
  %73 = load i32, ptr %17, align 4, !dbg !560
  %74 = load i32, ptr %18, align 4, !dbg !561
  %75 = call ptr @print_integer(ptr noundef %71, i64 noundef %72, i32 noundef %73, i32 noundef %74), !dbg !562
  br label %76

76:                                               ; preds = %70, %67
  %77 = load i64, ptr %14, align 8, !dbg !563
  %78 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !565
  %79 = call i64 @strlen(ptr noundef %78), !dbg !566
  %80 = icmp ult i64 %77, %79, !dbg !567
  br i1 %80, label %81, label %84, !dbg !568

81:                                               ; preds = %76
  %82 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !569
  %83 = call i64 @strlen(ptr noundef %82), !dbg !571
  store i64 %83, ptr %14, align 8, !dbg !572
  br label %84, !dbg !573

84:                                               ; preds = %81, %76
  %85 = load i64, ptr %13, align 8, !dbg !574
  %86 = load i64, ptr %14, align 8, !dbg !576
  %87 = icmp ult i64 %85, %86, !dbg !577
  br i1 %87, label %88, label %90, !dbg !578

88:                                               ; preds = %84
  %89 = load i64, ptr %14, align 8, !dbg !579
  store i64 %89, ptr %13, align 8, !dbg !581
  br label %90, !dbg !582

90:                                               ; preds = %88, %84
  %91 = load i8, ptr %12, align 1, !dbg !583
  %92 = sext i8 %91 to i32, !dbg !583
  %93 = icmp ne i32 %92, 45, !dbg !585
  br i1 %93, label %94, label %141, !dbg !586

94:                                               ; preds = %90
  %95 = load i8, ptr %12, align 1, !dbg !587
  %96 = sext i8 %95 to i32, !dbg !587
  %97 = icmp eq i32 %96, 48, !dbg !590
  br i1 %97, label %98, label %119, !dbg !591

98:                                               ; preds = %94
  store i64 0, ptr %21, align 8, !dbg !592
  br label %99, !dbg !595

99:                                               ; preds = %108, %98
  %100 = load i64, ptr %21, align 8, !dbg !596
  %101 = load i64, ptr %13, align 8, !dbg !598
  %102 = load i64, ptr %14, align 8, !dbg !599
  %103 = sub i64 %101, %102, !dbg !600
  %104 = icmp ult i64 %100, %103, !dbg !601
  br i1 %104, label %105, label %111, !dbg !602

105:                                              ; preds = %99
  %106 = load ptr, ptr %10, align 8, !dbg !603
  %107 = load ptr, ptr %11, align 8, !dbg !605
  call void @put_char(ptr noundef %106, ptr noundef %107, i8 noundef signext 48), !dbg !606
  br label %108, !dbg !607

108:                                              ; preds = %105
  %109 = load i64, ptr %21, align 8, !dbg !608
  %110 = add i64 %109, 1, !dbg !608
  store i64 %110, ptr %21, align 8, !dbg !608
  br label %99, !dbg !609, !llvm.loop !610

111:                                              ; preds = %99
  %112 = load i8, ptr %19, align 1, !dbg !612
  %113 = icmp ne i8 %112, 0, !dbg !612
  br i1 %113, label %114, label %118, !dbg !614

114:                                              ; preds = %111
  %115 = load ptr, ptr %10, align 8, !dbg !615
  %116 = load ptr, ptr %11, align 8, !dbg !617
  %117 = load i8, ptr %19, align 1, !dbg !618
  call void @put_char(ptr noundef %115, ptr noundef %116, i8 noundef signext %117), !dbg !619
  br label %118, !dbg !620

118:                                              ; preds = %114, %111
  br label %140, !dbg !621

119:                                              ; preds = %94
  %120 = load i8, ptr %19, align 1, !dbg !622
  %121 = icmp ne i8 %120, 0, !dbg !622
  br i1 %121, label %122, label %126, !dbg !625

122:                                              ; preds = %119
  %123 = load ptr, ptr %10, align 8, !dbg !626
  %124 = load ptr, ptr %11, align 8, !dbg !628
  %125 = load i8, ptr %19, align 1, !dbg !629
  call void @put_char(ptr noundef %123, ptr noundef %124, i8 noundef signext %125), !dbg !630
  br label %126, !dbg !631

126:                                              ; preds = %122, %119
  store i64 0, ptr %21, align 8, !dbg !632
  br label %127, !dbg !634

127:                                              ; preds = %136, %126
  %128 = load i64, ptr %21, align 8, !dbg !635
  %129 = load i64, ptr %13, align 8, !dbg !637
  %130 = load i64, ptr %14, align 8, !dbg !638
  %131 = sub i64 %129, %130, !dbg !639
  %132 = icmp ult i64 %128, %131, !dbg !640
  br i1 %132, label %133, label %139, !dbg !641

133:                                              ; preds = %127
  %134 = load ptr, ptr %10, align 8, !dbg !642
  %135 = load ptr, ptr %11, align 8, !dbg !644
  call void @put_char(ptr noundef %134, ptr noundef %135, i8 noundef signext 32), !dbg !645
  br label %136, !dbg !646

136:                                              ; preds = %133
  %137 = load i64, ptr %21, align 8, !dbg !647
  %138 = add i64 %137, 1, !dbg !647
  store i64 %138, ptr %21, align 8, !dbg !647
  br label %127, !dbg !648, !llvm.loop !649

139:                                              ; preds = %127
  br label %140

140:                                              ; preds = %139, %118
  br label %141, !dbg !651

141:                                              ; preds = %140, %90
  store i64 0, ptr %21, align 8, !dbg !652
  br label %142, !dbg !654

142:                                              ; preds = %160, %141
  %143 = load i64, ptr %21, align 8, !dbg !655
  %144 = load i64, ptr %14, align 8, !dbg !657
  %145 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !658
  %146 = call i64 @strlen(ptr noundef %145), !dbg !659
  %147 = sub i64 %144, %146, !dbg !660
  %148 = icmp ult i64 %143, %147, !dbg !661
  br i1 %148, label %149, label %163, !dbg !662

149:                                              ; preds = %142
  %150 = load i8, ptr %12, align 1, !dbg !663
  %151 = sext i8 %150 to i32, !dbg !663
  %152 = icmp eq i32 %151, 48, !dbg !666
  br i1 %152, label %153, label %156, !dbg !667

153:                                              ; preds = %149
  %154 = load ptr, ptr %10, align 8, !dbg !668
  %155 = load ptr, ptr %11, align 8, !dbg !670
  call void @put_char(ptr noundef %154, ptr noundef %155, i8 noundef signext 48), !dbg !671
  br label %159, !dbg !672

156:                                              ; preds = %149
  %157 = load ptr, ptr %10, align 8, !dbg !673
  %158 = load ptr, ptr %11, align 8, !dbg !675
  call void @put_char(ptr noundef %157, ptr noundef %158, i8 noundef signext 32), !dbg !676
  br label %159

159:                                              ; preds = %156, %153
  br label %160, !dbg !677

160:                                              ; preds = %159
  %161 = load i64, ptr %21, align 8, !dbg !678
  %162 = add i64 %161, 1, !dbg !678
  store i64 %162, ptr %21, align 8, !dbg !678
  br label %142, !dbg !679, !llvm.loop !680

163:                                              ; preds = %142
  store i64 0, ptr %21, align 8, !dbg !682
  br label %164, !dbg !684

164:                                              ; preds = %175, %163
  %165 = load i64, ptr %21, align 8, !dbg !685
  %166 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !687
  %167 = call i64 @strlen(ptr noundef %166), !dbg !688
  %168 = icmp ult i64 %165, %167, !dbg !689
  br i1 %168, label %169, label %178, !dbg !690

169:                                              ; preds = %164
  %170 = load ptr, ptr %10, align 8, !dbg !691
  %171 = load ptr, ptr %11, align 8, !dbg !693
  %172 = load i64, ptr %21, align 8, !dbg !694
  %173 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 %172, !dbg !695
  %174 = load i8, ptr %173, align 1, !dbg !695
  call void @put_char(ptr noundef %170, ptr noundef %171, i8 noundef signext %174), !dbg !696
  br label %175, !dbg !697

175:                                              ; preds = %169
  %176 = load i64, ptr %21, align 8, !dbg !698
  %177 = add i64 %176, 1, !dbg !698
  store i64 %177, ptr %21, align 8, !dbg !698
  br label %164, !dbg !699, !llvm.loop !700

178:                                              ; preds = %164
  %179 = load i8, ptr %12, align 1, !dbg !702
  %180 = sext i8 %179 to i32, !dbg !702
  %181 = icmp eq i32 %180, 45, !dbg !704
  br i1 %181, label %182, label %197, !dbg !705

182:                                              ; preds = %178
  store i64 0, ptr %21, align 8, !dbg !706
  br label %183, !dbg !709

183:                                              ; preds = %193, %182
  %184 = load i64, ptr %21, align 8, !dbg !710
  %185 = load i64, ptr %13, align 8, !dbg !712
  %186 = getelementptr inbounds [65 x i8], ptr %20, i64 0, i64 0, !dbg !713
  %187 = call i64 @strlen(ptr noundef %186), !dbg !714
  %188 = sub i64 %185, %187, !dbg !715
  %189 = icmp ult i64 %184, %188, !dbg !716
  br i1 %189, label %190, label %196, !dbg !717

190:                                              ; preds = %183
  %191 = load ptr, ptr %10, align 8, !dbg !718
  %192 = load ptr, ptr %11, align 8, !dbg !720
  call void @put_char(ptr noundef %191, ptr noundef %192, i8 noundef signext 32), !dbg !721
  br label %193, !dbg !722

193:                                              ; preds = %190
  %194 = load i64, ptr %21, align 8, !dbg !723
  %195 = add i64 %194, 1, !dbg !723
  store i64 %195, ptr %21, align 8, !dbg !723
  br label %183, !dbg !724, !llvm.loop !725

196:                                              ; preds = %183
  br label %197, !dbg !727

197:                                              ; preds = %196, %178
  ret void, !dbg !728
}

; Function Attrs: noinline nounwind optnone uwtable
define internal void @print_formated_string(ptr noundef %0, ptr noundef %1, i8 noundef signext %2, i32 noundef %3, ptr noundef %4) #0 !dbg !729 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !732, metadata !DIExpression()), !dbg !733
  store ptr %1, ptr %7, align 8
  call void @llvm.dbg.declare(metadata ptr %7, metadata !734, metadata !DIExpression()), !dbg !735
  store i8 %2, ptr %8, align 1
  call void @llvm.dbg.declare(metadata ptr %8, metadata !736, metadata !DIExpression()), !dbg !737
  store i32 %3, ptr %9, align 4
  call void @llvm.dbg.declare(metadata ptr %9, metadata !738, metadata !DIExpression()), !dbg !739
  store ptr %4, ptr %10, align 8
  call void @llvm.dbg.declare(metadata ptr %10, metadata !740, metadata !DIExpression()), !dbg !741
  call void @llvm.dbg.declare(metadata ptr %11, metadata !742, metadata !DIExpression()), !dbg !743
  %14 = load i32, ptr %9, align 4, !dbg !744
  %15 = sext i32 %14 to i64, !dbg !744
  %16 = load ptr, ptr %10, align 8, !dbg !745
  %17 = call i64 @strlen(ptr noundef %16), !dbg !746
  %18 = sub i64 %15, %17, !dbg !747
  %19 = trunc i64 %18 to i32, !dbg !744
  store i32 %19, ptr %11, align 4, !dbg !743
  %20 = load i32, ptr %11, align 4, !dbg !748
  %21 = icmp slt i32 %20, 0, !dbg !750
  br i1 %21, label %22, label %23, !dbg !751

22:                                               ; preds = %5
  store i32 0, ptr %11, align 4, !dbg !752
  br label %23, !dbg !754

23:                                               ; preds = %22, %5
  %24 = load i8, ptr %8, align 1, !dbg !755
  %25 = sext i8 %24 to i32, !dbg !755
  %26 = icmp eq i32 %25, 43, !dbg !757
  br i1 %26, label %31, label %27, !dbg !758

27:                                               ; preds = %23
  %28 = load i8, ptr %8, align 1, !dbg !759
  %29 = sext i8 %28 to i32, !dbg !759
  %30 = icmp eq i32 %29, 0, !dbg !760
  br i1 %30, label %31, label %43, !dbg !761

31:                                               ; preds = %27, %23
  call void @llvm.dbg.declare(metadata ptr %12, metadata !762, metadata !DIExpression()), !dbg !765
  store i32 0, ptr %12, align 4, !dbg !765
  br label %32, !dbg !766

32:                                               ; preds = %39, %31
  %33 = load i32, ptr %12, align 4, !dbg !767
  %34 = load i32, ptr %11, align 4, !dbg !769
  %35 = icmp slt i32 %33, %34, !dbg !770
  br i1 %35, label %36, label %42, !dbg !771

36:                                               ; preds = %32
  %37 = load ptr, ptr %6, align 8, !dbg !772
  %38 = load ptr, ptr %7, align 8, !dbg !774
  call void @put_char(ptr noundef %37, ptr noundef %38, i8 noundef signext 32), !dbg !775
  br label %39, !dbg !776

39:                                               ; preds = %36
  %40 = load i32, ptr %12, align 4, !dbg !777
  %41 = add nsw i32 %40, 1, !dbg !777
  store i32 %41, ptr %12, align 4, !dbg !777
  br label %32, !dbg !778, !llvm.loop !779

42:                                               ; preds = %32
  br label %43, !dbg !781

43:                                               ; preds = %42, %27
  br label %44, !dbg !782

44:                                               ; preds = %54, %43
  %45 = load ptr, ptr %10, align 8, !dbg !783
  %46 = load i8, ptr %45, align 1, !dbg !786
  %47 = sext i8 %46 to i32, !dbg !786
  %48 = icmp ne i32 %47, 0, !dbg !787
  br i1 %48, label %49, label %57, !dbg !788

49:                                               ; preds = %44
  %50 = load ptr, ptr %6, align 8, !dbg !789
  %51 = load ptr, ptr %7, align 8, !dbg !791
  %52 = load ptr, ptr %10, align 8, !dbg !792
  %53 = load i8, ptr %52, align 1, !dbg !793
  call void @put_char(ptr noundef %50, ptr noundef %51, i8 noundef signext %53), !dbg !794
  br label %54, !dbg !795

54:                                               ; preds = %49
  %55 = load ptr, ptr %10, align 8, !dbg !796
  %56 = getelementptr inbounds i8, ptr %55, i32 1, !dbg !796
  store ptr %56, ptr %10, align 8, !dbg !796
  br label %44, !dbg !797, !llvm.loop !798

57:                                               ; preds = %44
  %58 = load i8, ptr %8, align 1, !dbg !800
  %59 = sext i8 %58 to i32, !dbg !800
  %60 = icmp eq i32 %59, 45, !dbg !802
  br i1 %60, label %61, label %73, !dbg !803

61:                                               ; preds = %57
  call void @llvm.dbg.declare(metadata ptr %13, metadata !804, metadata !DIExpression()), !dbg !807
  store i32 0, ptr %13, align 4, !dbg !807
  br label %62, !dbg !808

62:                                               ; preds = %69, %61
  %63 = load i32, ptr %13, align 4, !dbg !809
  %64 = load i32, ptr %11, align 4, !dbg !811
  %65 = icmp slt i32 %63, %64, !dbg !812
  br i1 %65, label %66, label %72, !dbg !813

66:                                               ; preds = %62
  %67 = load ptr, ptr %6, align 8, !dbg !814
  %68 = load ptr, ptr %7, align 8, !dbg !816
  call void @put_char(ptr noundef %67, ptr noundef %68, i8 noundef signext 32), !dbg !817
  br label %69, !dbg !818

69:                                               ; preds = %66
  %70 = load i32, ptr %13, align 4, !dbg !819
  %71 = add nsw i32 %70, 1, !dbg !819
  store i32 %71, ptr %13, align 4, !dbg !819
  br label %62, !dbg !820, !llvm.loop !821

72:                                               ; preds = %62
  br label %73, !dbg !823

73:                                               ; preds = %72, %57
  ret void, !dbg !824
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @strcpy(ptr noalias noundef %0, ptr noalias noundef %1) #0 !dbg !825 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  call void @llvm.dbg.declare(metadata ptr %3, metadata !830, metadata !DIExpression()), !dbg !831
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !832, metadata !DIExpression()), !dbg !833
  call void @llvm.dbg.declare(metadata ptr %5, metadata !834, metadata !DIExpression()), !dbg !835
  %6 = load ptr, ptr %3, align 8, !dbg !836
  store ptr %6, ptr %5, align 8, !dbg !835
  br label %7, !dbg !837

7:                                                ; preds = %15, %2
  %8 = load ptr, ptr %4, align 8, !dbg !838
  %9 = load i8, ptr %8, align 1, !dbg !840
  %10 = load ptr, ptr %3, align 8, !dbg !841
  store i8 %9, ptr %10, align 1, !dbg !842
  %11 = load ptr, ptr %3, align 8, !dbg !843
  %12 = getelementptr inbounds i8, ptr %11, i32 1, !dbg !843
  store ptr %12, ptr %3, align 8, !dbg !843
  %13 = load ptr, ptr %4, align 8, !dbg !844
  %14 = getelementptr inbounds i8, ptr %13, i32 1, !dbg !844
  store ptr %14, ptr %4, align 8, !dbg !844
  br label %15, !dbg !845

15:                                               ; preds = %7
  %16 = load ptr, ptr %4, align 8, !dbg !846
  %17 = load i8, ptr %16, align 1, !dbg !847
  %18 = sext i8 %17 to i32, !dbg !847
  %19 = icmp ne i32 %18, 0, !dbg !848
  br i1 %19, label %7, label %20, !dbg !845, !llvm.loop !849

20:                                               ; preds = %15
  %21 = load ptr, ptr %5, align 8, !dbg !851
  ret ptr %21, !dbg !852
}

; Function Attrs: noinline nounwind optnone uwtable
define internal ptr @print_integer(ptr noundef %0, i64 noundef %1, i32 noundef %2, i32 noundef %3) #0 !dbg !19 {
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  store ptr %0, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !853, metadata !DIExpression()), !dbg !854
  store i64 %1, ptr %6, align 8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !855, metadata !DIExpression()), !dbg !856
  store i32 %2, ptr %7, align 4
  call void @llvm.dbg.declare(metadata ptr %7, metadata !857, metadata !DIExpression()), !dbg !858
  store i32 %3, ptr %8, align 4
  call void @llvm.dbg.declare(metadata ptr %8, metadata !859, metadata !DIExpression()), !dbg !860
  %9 = load i64, ptr %6, align 8, !dbg !861
  %10 = icmp ne i64 %9, 0, !dbg !863
  br i1 %10, label %11, label %41, !dbg !864

11:                                               ; preds = %4
  %12 = load ptr, ptr %5, align 8, !dbg !865
  %13 = load i64, ptr %6, align 8, !dbg !867
  %14 = load i32, ptr %7, align 4, !dbg !868
  %15 = zext i32 %14 to i64, !dbg !868
  %16 = udiv i64 %13, %15, !dbg !869
  %17 = load i32, ptr %7, align 4, !dbg !870
  %18 = load i32, ptr %8, align 4, !dbg !871
  %19 = call ptr @print_integer(ptr noundef %12, i64 noundef %16, i32 noundef %17, i32 noundef %18), !dbg !872
  store ptr %19, ptr %5, align 8, !dbg !873
  %20 = load i32, ptr %8, align 4, !dbg !874
  %21 = icmp ne i32 %20, 0, !dbg !874
  br i1 %21, label %22, label %31, !dbg !876

22:                                               ; preds = %11
  %23 = load i64, ptr %6, align 8, !dbg !877
  %24 = load i32, ptr %7, align 4, !dbg !879
  %25 = zext i32 %24 to i64, !dbg !879
  %26 = urem i64 %23, %25, !dbg !880
  %27 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT_UPPER, i64 0, i64 %26, !dbg !881
  %28 = load i8, ptr %27, align 1, !dbg !881
  %29 = load ptr, ptr %5, align 8, !dbg !882
  %30 = getelementptr inbounds i8, ptr %29, i32 1, !dbg !882
  store ptr %30, ptr %5, align 8, !dbg !882
  store i8 %28, ptr %29, align 1, !dbg !883
  br label %40, !dbg !884

31:                                               ; preds = %11
  %32 = load i64, ptr %6, align 8, !dbg !885
  %33 = load i32, ptr %7, align 4, !dbg !887
  %34 = zext i32 %33 to i64, !dbg !887
  %35 = urem i64 %32, %34, !dbg !888
  %36 = getelementptr inbounds [17 x i8], ptr @print_integer.DIGIT, i64 0, i64 %35, !dbg !889
  %37 = load i8, ptr %36, align 1, !dbg !889
  %38 = load ptr, ptr %5, align 8, !dbg !890
  %39 = getelementptr inbounds i8, ptr %38, i32 1, !dbg !890
  store ptr %39, ptr %5, align 8, !dbg !890
  store i8 %37, ptr %38, align 1, !dbg !891
  br label %40

40:                                               ; preds = %31, %22
  br label %41, !dbg !892

41:                                               ; preds = %40, %4
  %42 = load ptr, ptr %5, align 8, !dbg !893
  store i8 0, ptr %42, align 1, !dbg !894
  %43 = load ptr, ptr %5, align 8, !dbg !895
  ret ptr %43, !dbg !896
}

; Function Attrs: noinline nounwind optnone uwtable
define internal i64 @strlen(ptr noundef %0) #0 !dbg !897 {
  %2 = alloca ptr, align 8
  %3 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  call void @llvm.dbg.declare(metadata ptr %2, metadata !900, metadata !DIExpression()), !dbg !901
  call void @llvm.dbg.declare(metadata ptr %3, metadata !902, metadata !DIExpression()), !dbg !903
  store i64 0, ptr %3, align 8, !dbg !904
  br label %4, !dbg !905

4:                                                ; preds = %9, %1
  %5 = load ptr, ptr %2, align 8, !dbg !906
  %6 = load i8, ptr %5, align 1, !dbg !907
  %7 = sext i8 %6 to i32, !dbg !907
  %8 = icmp ne i32 %7, 0, !dbg !908
  br i1 %8, label %9, label %14, !dbg !905

9:                                                ; preds = %4
  %10 = load ptr, ptr %2, align 8, !dbg !909
  %11 = getelementptr inbounds i8, ptr %10, i32 1, !dbg !909
  store ptr %11, ptr %2, align 8, !dbg !909
  %12 = load i64, ptr %3, align 8, !dbg !911
  %13 = add i64 %12, 1, !dbg !911
  store i64 %13, ptr %3, align 8, !dbg !911
  br label %4, !dbg !905, !llvm.loop !912

14:                                               ; preds = %4
  %15 = load i64, ptr %3, align 8, !dbg !914
  ret i64 %15, !dbg !915
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }

!llvm.dbg.cu = !{!26}
!llvm.module.flags = !{!40, !41, !42, !43, !44, !45, !46}
!llvm.ident = !{!47}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(scope: null, file: !2, line: 360, type: !3, isLocal: true, isDefinition: true)
!2 = !DIFile(filename: "sprintf_hello_world/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "326fb5606f8772048bbfc30b044670dd")
!3 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 24, elements: !5)
!4 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!5 = !{!6}
!6 = !DISubrange(count: 3)
!7 = !DIGlobalVariableExpression(var: !8, expr: !DIExpression())
!8 = distinct !DIGlobalVariable(scope: null, file: !2, line: 360, type: !9, isLocal: true, isDefinition: true)
!9 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 104, elements: !10)
!10 = !{!11}
!11 = !DISubrange(count: 13)
!12 = !DIGlobalVariableExpression(var: !13, expr: !DIExpression())
!13 = distinct !DIGlobalVariable(scope: null, file: !2, line: 102, type: !14, isLocal: true, isDefinition: true)
!14 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 16, elements: !15)
!15 = !{!16}
!16 = !DISubrange(count: 2)
!17 = !DIGlobalVariableExpression(var: !18, expr: !DIExpression())
!18 = distinct !DIGlobalVariable(name: "DIGIT", scope: !19, file: !2, line: 37, type: !35, isLocal: true, isDefinition: true)
!19 = distinct !DISubprogram(name: "print_integer", scope: !2, file: !2, line: 36, type: !20, scopeLine: 36, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!20 = !DISubroutineType(types: !21)
!21 = !{!22, !22, !23, !24, !25}
!22 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !4, size: 64)
!23 = !DIBasicType(name: "unsigned long long", size: 64, encoding: DW_ATE_unsigned)
!24 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!25 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!26 = distinct !DICompileUnit(language: DW_LANG_C11, file: !2, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !27, globals: !32, splitDebugInlining: false, nameTableKind: None)
!27 = !{!4, !28, !29, !30, !23, !24, !31}
!28 = !DIBasicType(name: "unsigned short", size: 16, encoding: DW_ATE_unsigned)
!29 = !DIBasicType(name: "short", size: 16, encoding: DW_ATE_signed)
!30 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!31 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !22, size: 64)
!32 = !{!0, !7, !12, !17, !33}
!33 = !DIGlobalVariableExpression(var: !34, expr: !DIExpression())
!34 = distinct !DIGlobalVariable(name: "DIGIT_UPPER", scope: !19, file: !2, line: 38, type: !35, isLocal: true, isDefinition: true)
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
!48 = distinct !DISubprogram(name: "sprintf", scope: !2, file: !2, line: 344, type: !49, scopeLine: 344, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!49 = !DISubroutineType(types: !50)
!50 = !{!25, !22, !51, null}
!51 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !36, size: 64)
!52 = !DILocalVariable(name: "buf", arg: 1, scope: !48, file: !2, line: 344, type: !22)
!53 = !DILocation(line: 344, column: 19, scope: !48)
!54 = !DILocalVariable(name: "fmt", arg: 2, scope: !48, file: !2, line: 344, type: !51)
!55 = !DILocation(line: 344, column: 36, scope: !48)
!56 = !DILocalVariable(name: "args", scope: !48, file: !2, line: 345, type: !57)
!57 = !DIDerivedType(tag: DW_TAG_typedef, name: "va_list", file: !58, line: 12, baseType: !59)
!58 = !DIFile(filename: "./include/__stdarg_va_list.h", directory: "", checksumkind: CSK_MD5, checksum: "7bd78a282b99fcfe41a9e3c566d14f7d")
!59 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !2, baseType: !60)
!60 = !DICompositeType(tag: DW_TAG_array_type, baseType: !61, size: 192, elements: !68)
!61 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !62)
!62 = !{!63, !64, !65, !67}
!63 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !61, file: !2, line: 345, baseType: !24, size: 32)
!64 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !61, file: !2, line: 345, baseType: !24, size: 32, offset: 32)
!65 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !61, file: !2, line: 345, baseType: !66, size: 64, offset: 64)
!66 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!67 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !61, file: !2, line: 345, baseType: !66, size: 64, offset: 128)
!68 = !{!69}
!69 = !DISubrange(count: 1)
!70 = !DILocation(line: 345, column: 10, scope: !48)
!71 = !DILocation(line: 347, column: 2, scope: !48)
!72 = !DILocation(line: 349, column: 25, scope: !48)
!73 = !DILocation(line: 349, column: 30, scope: !48)
!74 = !DILocation(line: 349, column: 2, scope: !48)
!75 = !DILocation(line: 350, column: 3, scope: !48)
!76 = !DILocation(line: 350, column: 7, scope: !48)
!77 = !DILocation(line: 352, column: 2, scope: !48)
!78 = !DILocation(line: 354, column: 2, scope: !48)
!79 = distinct !DISubprogram(name: "do_vprintf", scope: !2, file: !2, line: 182, type: !80, scopeLine: 183, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!80 = !DISubroutineType(types: !81)
!81 = !{!25, !82, !66, !51, !85}
!82 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !83, size: 64)
!83 = !DISubroutineType(types: !84)
!84 = !{null, !66, !4}
!85 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !61, size: 64)
!86 = !DILocalVariable(name: "func", arg: 1, scope: !79, file: !2, line: 182, type: !82)
!87 = !DILocation(line: 182, column: 19, scope: !79)
!88 = !DILocalVariable(name: "state", arg: 2, scope: !79, file: !2, line: 182, type: !66)
!89 = !DILocation(line: 182, column: 53, scope: !79)
!90 = !DILocalVariable(name: "fmt", arg: 3, scope: !79, file: !2, line: 182, type: !51)
!91 = !DILocation(line: 182, column: 72, scope: !79)
!92 = !DILocalVariable(name: "args", arg: 4, scope: !79, file: !2, line: 182, type: !85)
!93 = !DILocation(line: 182, column: 85, scope: !79)
!94 = !DILocalVariable(name: "flag", scope: !79, file: !2, line: 184, type: !4)
!95 = !DILocation(line: 184, column: 7, scope: !79)
!96 = !DILocalVariable(name: "width", scope: !79, file: !2, line: 185, type: !25)
!97 = !DILocation(line: 185, column: 6, scope: !79)
!98 = !DILocalVariable(name: "precision", scope: !79, file: !2, line: 186, type: !25)
!99 = !DILocation(line: 186, column: 6, scope: !79)
!100 = !DILocalVariable(name: "modifier", scope: !79, file: !2, line: 187, type: !4)
!101 = !DILocation(line: 187, column: 7, scope: !79)
!102 = !DILocalVariable(name: "val", scope: !79, file: !2, line: 188, type: !103)
!103 = !DIBasicType(name: "long long", size: 64, encoding: DW_ATE_signed)
!104 = !DILocation(line: 188, column: 12, scope: !79)
!105 = !DILocalVariable(name: "p", scope: !79, file: !2, line: 189, type: !51)
!106 = !DILocation(line: 189, column: 14, scope: !79)
!107 = !DILocation(line: 191, column: 2, scope: !79)
!108 = !DILocation(line: 191, column: 11, scope: !109)
!109 = distinct !DILexicalBlock(scope: !110, file: !2, line: 191, column: 2)
!110 = distinct !DILexicalBlock(scope: !79, file: !2, line: 191, column: 2)
!111 = !DILocation(line: 191, column: 10, scope: !109)
!112 = !DILocation(line: 191, column: 15, scope: !109)
!113 = !DILocation(line: 191, column: 2, scope: !110)
!114 = !DILocation(line: 192, column: 8, scope: !115)
!115 = distinct !DILexicalBlock(scope: !116, file: !2, line: 192, column: 7)
!116 = distinct !DILexicalBlock(scope: !109, file: !2, line: 191, column: 31)
!117 = !DILocation(line: 192, column: 7, scope: !115)
!118 = !DILocation(line: 192, column: 12, scope: !115)
!119 = !DILocation(line: 192, column: 7, scope: !116)
!120 = !DILocation(line: 193, column: 13, scope: !121)
!121 = distinct !DILexicalBlock(scope: !115, file: !2, line: 192, column: 20)
!122 = !DILocation(line: 193, column: 19, scope: !121)
!123 = !DILocation(line: 193, column: 27, scope: !121)
!124 = !DILocation(line: 193, column: 26, scope: !121)
!125 = !DILocation(line: 193, column: 4, scope: !121)
!126 = !DILocation(line: 195, column: 3, scope: !121)
!127 = !DILocation(line: 197, column: 7, scope: !128)
!128 = distinct !DILexicalBlock(scope: !115, file: !2, line: 195, column: 10)
!129 = !DILocation(line: 200, column: 13, scope: !128)
!130 = !DILocation(line: 200, column: 12, scope: !128)
!131 = !DILocation(line: 200, column: 4, scope: !128)
!132 = !DILocation(line: 205, column: 13, scope: !133)
!133 = distinct !DILexicalBlock(scope: !128, file: !2, line: 200, column: 18)
!134 = !DILocation(line: 205, column: 12, scope: !133)
!135 = !DILocation(line: 205, column: 10, scope: !133)
!136 = !DILocation(line: 206, column: 8, scope: !133)
!137 = !DILocation(line: 207, column: 5, scope: !133)
!138 = !DILocation(line: 209, column: 10, scope: !133)
!139 = !DILocation(line: 210, column: 5, scope: !133)
!140 = !DILocation(line: 214, column: 16, scope: !141)
!141 = distinct !DILexicalBlock(scope: !128, file: !2, line: 214, column: 8)
!142 = !DILocation(line: 214, column: 15, scope: !141)
!143 = !DILocation(line: 214, column: 12, scope: !141)
!144 = !DILocation(line: 214, column: 20, scope: !141)
!145 = !DILocation(line: 214, column: 24, scope: !141)
!146 = !DILocation(line: 214, column: 23, scope: !141)
!147 = !DILocation(line: 214, column: 28, scope: !141)
!148 = !DILocation(line: 214, column: 8, scope: !128)
!149 = !DILocation(line: 215, column: 11, scope: !150)
!150 = distinct !DILexicalBlock(scope: !141, file: !2, line: 214, column: 36)
!151 = !DILocation(line: 216, column: 5, scope: !150)
!152 = !DILocation(line: 216, column: 20, scope: !150)
!153 = !DILocation(line: 216, column: 19, scope: !150)
!154 = !DILocation(line: 216, column: 16, scope: !150)
!155 = !DILocation(line: 216, column: 24, scope: !150)
!156 = !DILocation(line: 216, column: 28, scope: !150)
!157 = !DILocation(line: 216, column: 27, scope: !150)
!158 = !DILocation(line: 216, column: 32, scope: !150)
!159 = !DILocation(line: 0, scope: !150)
!160 = !DILocation(line: 217, column: 12, scope: !161)
!161 = distinct !DILexicalBlock(scope: !150, file: !2, line: 216, column: 40)
!162 = !DILocation(line: 218, column: 16, scope: !161)
!163 = !DILocation(line: 218, column: 15, scope: !161)
!164 = !DILocation(line: 218, column: 20, scope: !161)
!165 = !DILocation(line: 218, column: 12, scope: !161)
!166 = !DILocation(line: 219, column: 9, scope: !161)
!167 = distinct !{!167, !151, !168, !169}
!168 = !DILocation(line: 220, column: 5, scope: !150)
!169 = !{!"llvm.loop.mustprogress"}
!170 = !DILocation(line: 222, column: 4, scope: !150)
!171 = !DILocation(line: 223, column: 11, scope: !172)
!172 = distinct !DILexicalBlock(scope: !141, file: !2, line: 222, column: 11)
!173 = !DILocation(line: 227, column: 9, scope: !174)
!174 = distinct !DILexicalBlock(scope: !128, file: !2, line: 227, column: 8)
!175 = !DILocation(line: 227, column: 8, scope: !174)
!176 = !DILocation(line: 227, column: 13, scope: !174)
!177 = !DILocation(line: 227, column: 8, scope: !128)
!178 = !DILocation(line: 228, column: 8, scope: !179)
!179 = distinct !DILexicalBlock(scope: !174, file: !2, line: 227, column: 21)
!180 = !DILocation(line: 229, column: 15, scope: !179)
!181 = !DILocation(line: 230, column: 5, scope: !179)
!182 = !DILocation(line: 230, column: 20, scope: !179)
!183 = !DILocation(line: 230, column: 19, scope: !179)
!184 = !DILocation(line: 230, column: 16, scope: !179)
!185 = !DILocation(line: 230, column: 24, scope: !179)
!186 = !DILocation(line: 230, column: 28, scope: !179)
!187 = !DILocation(line: 230, column: 27, scope: !179)
!188 = !DILocation(line: 230, column: 32, scope: !179)
!189 = !DILocation(line: 0, scope: !179)
!190 = !DILocation(line: 231, column: 16, scope: !191)
!191 = distinct !DILexicalBlock(scope: !179, file: !2, line: 230, column: 40)
!192 = !DILocation(line: 232, column: 20, scope: !191)
!193 = !DILocation(line: 232, column: 19, scope: !191)
!194 = !DILocation(line: 232, column: 24, scope: !191)
!195 = !DILocation(line: 232, column: 16, scope: !191)
!196 = !DILocation(line: 233, column: 9, scope: !191)
!197 = distinct !{!197, !181, !198, !169}
!198 = !DILocation(line: 234, column: 5, scope: !179)
!199 = !DILocation(line: 236, column: 4, scope: !179)
!200 = !DILocation(line: 237, column: 15, scope: !201)
!201 = distinct !DILexicalBlock(scope: !174, file: !2, line: 236, column: 11)
!202 = !DILocation(line: 241, column: 13, scope: !128)
!203 = !DILocation(line: 241, column: 12, scope: !128)
!204 = !DILocation(line: 241, column: 4, scope: !128)
!205 = !DILocation(line: 243, column: 14, scope: !206)
!206 = distinct !DILexicalBlock(scope: !128, file: !2, line: 241, column: 18)
!207 = !DILocation(line: 244, column: 8, scope: !206)
!208 = !DILocation(line: 245, column: 5, scope: !206)
!209 = !DILocation(line: 248, column: 14, scope: !206)
!210 = !DILocation(line: 249, column: 8, scope: !206)
!211 = !DILocation(line: 250, column: 10, scope: !212)
!212 = distinct !DILexicalBlock(scope: !206, file: !2, line: 250, column: 9)
!213 = !DILocation(line: 250, column: 9, scope: !212)
!214 = !DILocation(line: 250, column: 14, scope: !212)
!215 = !DILocation(line: 250, column: 9, scope: !206)
!216 = !DILocation(line: 251, column: 15, scope: !217)
!217 = distinct !DILexicalBlock(scope: !212, file: !2, line: 250, column: 22)
!218 = !DILocation(line: 252, column: 9, scope: !217)
!219 = !DILocation(line: 253, column: 5, scope: !217)
!220 = !DILocation(line: 254, column: 5, scope: !206)
!221 = !DILocation(line: 256, column: 14, scope: !206)
!222 = !DILocation(line: 257, column: 5, scope: !206)
!223 = !DILocation(line: 260, column: 13, scope: !128)
!224 = !DILocation(line: 260, column: 12, scope: !128)
!225 = !DILocation(line: 260, column: 4, scope: !128)
!226 = !DILocation(line: 262, column: 14, scope: !227)
!227 = distinct !DILexicalBlock(scope: !128, file: !2, line: 260, column: 18)
!228 = !DILocation(line: 262, column: 20, scope: !227)
!229 = !DILocation(line: 262, column: 5, scope: !227)
!230 = !DILocation(line: 263, column: 5, scope: !227)
!231 = !DILocation(line: 265, column: 14, scope: !227)
!232 = !DILocation(line: 265, column: 20, scope: !227)
!233 = !DILocation(line: 265, column: 34, scope: !227)
!234 = !DILocation(line: 265, column: 27, scope: !227)
!235 = !DILocation(line: 265, column: 5, scope: !227)
!236 = !DILocation(line: 266, column: 5, scope: !227)
!237 = !DILocation(line: 268, column: 9, scope: !238)
!238 = distinct !DILexicalBlock(scope: !227, file: !2, line: 268, column: 9)
!239 = !DILocation(line: 268, column: 18, scope: !238)
!240 = !DILocation(line: 268, column: 9, scope: !227)
!241 = !DILocation(line: 269, column: 12, scope: !242)
!242 = distinct !DILexicalBlock(scope: !238, file: !2, line: 268, column: 26)
!243 = !DILocation(line: 269, column: 10, scope: !242)
!244 = !DILocation(line: 270, column: 5, scope: !242)
!245 = !DILocation(line: 270, column: 16, scope: !246)
!246 = distinct !DILexicalBlock(scope: !238, file: !2, line: 270, column: 16)
!247 = !DILocation(line: 270, column: 25, scope: !246)
!248 = !DILocation(line: 270, column: 16, scope: !238)
!249 = !DILocation(line: 271, column: 12, scope: !250)
!250 = distinct !DILexicalBlock(scope: !246, file: !2, line: 270, column: 33)
!251 = !DILocation(line: 271, column: 10, scope: !250)
!252 = !DILocation(line: 272, column: 5, scope: !250)
!253 = !DILocation(line: 272, column: 16, scope: !254)
!254 = distinct !DILexicalBlock(scope: !246, file: !2, line: 272, column: 16)
!255 = !DILocation(line: 272, column: 25, scope: !254)
!256 = !DILocation(line: 272, column: 16, scope: !246)
!257 = !DILocation(line: 273, column: 29, scope: !258)
!258 = distinct !DILexicalBlock(scope: !254, file: !2, line: 272, column: 33)
!259 = !DILocation(line: 273, column: 12, scope: !258)
!260 = !DILocation(line: 273, column: 10, scope: !258)
!261 = !DILocation(line: 274, column: 5, scope: !258)
!262 = !DILocation(line: 275, column: 12, scope: !263)
!263 = distinct !DILexicalBlock(scope: !254, file: !2, line: 274, column: 12)
!264 = !DILocation(line: 275, column: 10, scope: !263)
!265 = !DILocation(line: 277, column: 28, scope: !227)
!266 = !DILocation(line: 277, column: 34, scope: !227)
!267 = !DILocation(line: 277, column: 41, scope: !227)
!268 = !DILocation(line: 277, column: 47, scope: !227)
!269 = !DILocation(line: 277, column: 54, scope: !227)
!270 = !DILocation(line: 277, column: 68, scope: !227)
!271 = !DILocation(line: 277, column: 5, scope: !227)
!272 = !DILocation(line: 278, column: 5, scope: !227)
!273 = !DILocation(line: 280, column: 9, scope: !274)
!274 = distinct !DILexicalBlock(scope: !227, file: !2, line: 280, column: 9)
!275 = !DILocation(line: 280, column: 18, scope: !274)
!276 = !DILocation(line: 280, column: 9, scope: !227)
!277 = !DILocation(line: 281, column: 12, scope: !278)
!278 = distinct !DILexicalBlock(scope: !274, file: !2, line: 280, column: 26)
!279 = !DILocation(line: 281, column: 10, scope: !278)
!280 = !DILocation(line: 282, column: 5, scope: !278)
!281 = !DILocation(line: 282, column: 16, scope: !282)
!282 = distinct !DILexicalBlock(scope: !274, file: !2, line: 282, column: 16)
!283 = !DILocation(line: 282, column: 25, scope: !282)
!284 = !DILocation(line: 282, column: 16, scope: !274)
!285 = !DILocation(line: 283, column: 12, scope: !286)
!286 = distinct !DILexicalBlock(scope: !282, file: !2, line: 282, column: 33)
!287 = !DILocation(line: 283, column: 10, scope: !286)
!288 = !DILocation(line: 284, column: 5, scope: !286)
!289 = !DILocation(line: 284, column: 16, scope: !290)
!290 = distinct !DILexicalBlock(scope: !282, file: !2, line: 284, column: 16)
!291 = !DILocation(line: 284, column: 25, scope: !290)
!292 = !DILocation(line: 284, column: 16, scope: !282)
!293 = !DILocation(line: 285, column: 29, scope: !294)
!294 = distinct !DILexicalBlock(scope: !290, file: !2, line: 284, column: 33)
!295 = !DILocation(line: 285, column: 12, scope: !294)
!296 = !DILocation(line: 285, column: 10, scope: !294)
!297 = !DILocation(line: 286, column: 5, scope: !294)
!298 = !DILocation(line: 287, column: 12, scope: !299)
!299 = distinct !DILexicalBlock(scope: !290, file: !2, line: 286, column: 12)
!300 = !DILocation(line: 287, column: 10, scope: !299)
!301 = !DILocation(line: 289, column: 28, scope: !227)
!302 = !DILocation(line: 289, column: 34, scope: !227)
!303 = !DILocation(line: 289, column: 41, scope: !227)
!304 = !DILocation(line: 289, column: 47, scope: !227)
!305 = !DILocation(line: 289, column: 54, scope: !227)
!306 = !DILocation(line: 289, column: 68, scope: !227)
!307 = !DILocation(line: 289, column: 5, scope: !227)
!308 = !DILocation(line: 290, column: 5, scope: !227)
!309 = !DILocation(line: 293, column: 9, scope: !310)
!310 = distinct !DILexicalBlock(scope: !227, file: !2, line: 293, column: 9)
!311 = !DILocation(line: 293, column: 18, scope: !310)
!312 = !DILocation(line: 293, column: 9, scope: !227)
!313 = !DILocation(line: 294, column: 12, scope: !314)
!314 = distinct !DILexicalBlock(scope: !310, file: !2, line: 293, column: 26)
!315 = !DILocation(line: 294, column: 10, scope: !314)
!316 = !DILocation(line: 295, column: 5, scope: !314)
!317 = !DILocation(line: 295, column: 16, scope: !318)
!318 = distinct !DILexicalBlock(scope: !310, file: !2, line: 295, column: 16)
!319 = !DILocation(line: 295, column: 25, scope: !318)
!320 = !DILocation(line: 295, column: 16, scope: !310)
!321 = !DILocation(line: 296, column: 12, scope: !322)
!322 = distinct !DILexicalBlock(scope: !318, file: !2, line: 295, column: 33)
!323 = !DILocation(line: 296, column: 10, scope: !322)
!324 = !DILocation(line: 297, column: 5, scope: !322)
!325 = !DILocation(line: 297, column: 16, scope: !326)
!326 = distinct !DILexicalBlock(scope: !318, file: !2, line: 297, column: 16)
!327 = !DILocation(line: 297, column: 25, scope: !326)
!328 = !DILocation(line: 297, column: 16, scope: !318)
!329 = !DILocation(line: 298, column: 29, scope: !330)
!330 = distinct !DILexicalBlock(scope: !326, file: !2, line: 297, column: 33)
!331 = !DILocation(line: 298, column: 12, scope: !330)
!332 = !DILocation(line: 298, column: 10, scope: !330)
!333 = !DILocation(line: 299, column: 5, scope: !330)
!334 = !DILocation(line: 300, column: 12, scope: !335)
!335 = distinct !DILexicalBlock(scope: !326, file: !2, line: 299, column: 12)
!336 = !DILocation(line: 300, column: 10, scope: !335)
!337 = !DILocation(line: 302, column: 28, scope: !227)
!338 = !DILocation(line: 302, column: 34, scope: !227)
!339 = !DILocation(line: 302, column: 41, scope: !227)
!340 = !DILocation(line: 302, column: 47, scope: !227)
!341 = !DILocation(line: 302, column: 54, scope: !227)
!342 = !DILocation(line: 302, column: 68, scope: !227)
!343 = !DILocation(line: 302, column: 78, scope: !227)
!344 = !DILocation(line: 302, column: 77, scope: !227)
!345 = !DILocation(line: 302, column: 82, scope: !227)
!346 = !DILocation(line: 302, column: 5, scope: !227)
!347 = !DILocation(line: 303, column: 5, scope: !227)
!348 = !DILocation(line: 306, column: 9, scope: !349)
!349 = distinct !DILexicalBlock(scope: !227, file: !2, line: 306, column: 9)
!350 = !DILocation(line: 306, column: 18, scope: !349)
!351 = !DILocation(line: 306, column: 9, scope: !227)
!352 = !DILocation(line: 307, column: 12, scope: !353)
!353 = distinct !DILexicalBlock(scope: !349, file: !2, line: 306, column: 26)
!354 = !DILocation(line: 307, column: 10, scope: !353)
!355 = !DILocation(line: 308, column: 5, scope: !353)
!356 = !DILocation(line: 308, column: 16, scope: !357)
!357 = distinct !DILexicalBlock(scope: !349, file: !2, line: 308, column: 16)
!358 = !DILocation(line: 308, column: 25, scope: !357)
!359 = !DILocation(line: 308, column: 16, scope: !349)
!360 = !DILocation(line: 309, column: 12, scope: !361)
!361 = distinct !DILexicalBlock(scope: !357, file: !2, line: 308, column: 33)
!362 = !DILocation(line: 309, column: 10, scope: !361)
!363 = !DILocation(line: 310, column: 5, scope: !361)
!364 = !DILocation(line: 310, column: 16, scope: !365)
!365 = distinct !DILexicalBlock(scope: !357, file: !2, line: 310, column: 16)
!366 = !DILocation(line: 310, column: 25, scope: !365)
!367 = !DILocation(line: 310, column: 16, scope: !357)
!368 = !DILocation(line: 311, column: 24, scope: !369)
!369 = distinct !DILexicalBlock(scope: !365, file: !2, line: 310, column: 33)
!370 = !DILocation(line: 311, column: 12, scope: !369)
!371 = !DILocation(line: 311, column: 10, scope: !369)
!372 = !DILocation(line: 312, column: 5, scope: !369)
!373 = !DILocation(line: 313, column: 12, scope: !374)
!374 = distinct !DILexicalBlock(scope: !365, file: !2, line: 312, column: 12)
!375 = !DILocation(line: 313, column: 10, scope: !374)
!376 = !DILocation(line: 315, column: 28, scope: !227)
!377 = !DILocation(line: 315, column: 34, scope: !227)
!378 = !DILocation(line: 315, column: 41, scope: !227)
!379 = !DILocation(line: 315, column: 47, scope: !227)
!380 = !DILocation(line: 315, column: 54, scope: !227)
!381 = !DILocation(line: 315, column: 68, scope: !227)
!382 = !DILocation(line: 315, column: 5, scope: !227)
!383 = !DILocation(line: 316, column: 5, scope: !227)
!384 = !DILocation(line: 318, column: 9, scope: !227)
!385 = !DILocation(line: 318, column: 7, scope: !227)
!386 = !DILocation(line: 319, column: 28, scope: !227)
!387 = !DILocation(line: 319, column: 34, scope: !227)
!388 = !DILocation(line: 319, column: 46, scope: !227)
!389 = !DILocation(line: 319, column: 90, scope: !227)
!390 = !DILocation(line: 319, column: 74, scope: !227)
!391 = !DILocation(line: 319, column: 5, scope: !227)
!392 = !DILocation(line: 320, column: 5, scope: !227)
!393 = !DILocation(line: 322, column: 9, scope: !227)
!394 = !DILocation(line: 322, column: 7, scope: !227)
!395 = !DILocation(line: 323, column: 27, scope: !227)
!396 = !DILocation(line: 323, column: 33, scope: !227)
!397 = !DILocation(line: 323, column: 40, scope: !227)
!398 = !DILocation(line: 323, column: 46, scope: !227)
!399 = !DILocation(line: 323, column: 53, scope: !227)
!400 = !DILocation(line: 323, column: 5, scope: !227)
!401 = !DILocation(line: 324, column: 5, scope: !227)
!402 = !DILocation(line: 326, column: 14, scope: !227)
!403 = !DILocation(line: 326, column: 20, scope: !227)
!404 = !DILocation(line: 326, column: 5, scope: !227)
!405 = !DILocation(line: 327, column: 14, scope: !227)
!406 = !DILocation(line: 327, column: 20, scope: !227)
!407 = !DILocation(line: 327, column: 28, scope: !227)
!408 = !DILocation(line: 327, column: 27, scope: !227)
!409 = !DILocation(line: 327, column: 5, scope: !227)
!410 = !DILocation(line: 328, column: 5, scope: !227)
!411 = !DILocation(line: 330, column: 11, scope: !128)
!412 = !DILocation(line: 332, column: 2, scope: !116)
!413 = !DILocation(line: 191, column: 27, scope: !109)
!414 = !DILocation(line: 191, column: 2, scope: !109)
!415 = distinct !{!415, !113, !416, !169}
!416 = !DILocation(line: 332, column: 2, scope: !110)
!417 = !DILocation(line: 334, column: 2, scope: !79)
!418 = distinct !DISubprogram(name: "sout", scope: !2, file: !2, line: 338, type: !83, scopeLine: 338, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!419 = !DILocalVariable(name: "state", arg: 1, scope: !418, file: !2, line: 338, type: !66)
!420 = !DILocation(line: 338, column: 24, scope: !418)
!421 = !DILocalVariable(name: "c", arg: 2, scope: !418, file: !2, line: 338, type: !4)
!422 = !DILocation(line: 338, column: 36, scope: !418)
!423 = !DILocalVariable(name: "bufp", scope: !418, file: !2, line: 339, type: !31)
!424 = !DILocation(line: 339, column: 9, scope: !418)
!425 = !DILocation(line: 339, column: 26, scope: !418)
!426 = !DILocation(line: 340, column: 11, scope: !418)
!427 = !DILocation(line: 340, column: 4, scope: !418)
!428 = !DILocation(line: 340, column: 3, scope: !418)
!429 = !DILocation(line: 340, column: 9, scope: !418)
!430 = !DILocation(line: 341, column: 4, scope: !418)
!431 = !DILocation(line: 341, column: 9, scope: !418)
!432 = !DILocation(line: 342, column: 1, scope: !418)
!433 = distinct !DISubprogram(name: "main", scope: !2, file: !2, line: 357, type: !434, scopeLine: 358, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !26, retainedNodes: !39)
!434 = !DISubroutineType(types: !435)
!435 = !{!25, !25, !31}
!436 = !DILocalVariable(name: "argc", arg: 1, scope: !433, file: !2, line: 357, type: !25)
!437 = !DILocation(line: 357, column: 15, scope: !433)
!438 = !DILocalVariable(name: "argv", arg: 2, scope: !433, file: !2, line: 357, type: !31)
!439 = !DILocation(line: 357, column: 27, scope: !433)
!440 = !DILocalVariable(name: "buf", scope: !433, file: !2, line: 359, type: !441)
!441 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 512, elements: !442)
!442 = !{!443}
!443 = !DISubrange(count: 64)
!444 = !DILocation(line: 359, column: 7, scope: !433)
!445 = !DILocation(line: 360, column: 10, scope: !433)
!446 = !DILocation(line: 360, column: 2, scope: !433)
!447 = !DILocation(line: 361, column: 2, scope: !433)
!448 = distinct !DISubprogram(name: "put_char", scope: !2, file: !2, line: 53, type: !449, scopeLine: 53, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!449 = !DISubroutineType(types: !450)
!450 = !{null, !82, !66, !4}
!451 = !DILocalVariable(name: "out", arg: 1, scope: !448, file: !2, line: 53, type: !82)
!452 = !DILocation(line: 53, column: 29, scope: !448)
!453 = !DILocalVariable(name: "state", arg: 2, scope: !448, file: !2, line: 53, type: !66)
!454 = !DILocation(line: 53, column: 62, scope: !448)
!455 = !DILocalVariable(name: "c", arg: 3, scope: !448, file: !2, line: 53, type: !4)
!456 = !DILocation(line: 53, column: 74, scope: !448)
!457 = !DILocation(line: 54, column: 4, scope: !448)
!458 = !DILocation(line: 54, column: 9, scope: !448)
!459 = !DILocation(line: 54, column: 16, scope: !448)
!460 = !DILocation(line: 54, column: 2, scope: !448)
!461 = !DILocation(line: 55, column: 1, scope: !448)
!462 = distinct !DISubprogram(name: "print_formated_integer", scope: !2, file: !2, line: 57, type: !463, scopeLine: 68, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!463 = !DISubroutineType(types: !464)
!464 = !{null, !82, !66, !4, !465, !465, !25, !103, !25, !25}
!465 = !DIDerivedType(tag: DW_TAG_typedef, name: "size_t", file: !466, line: 18, baseType: !30)
!466 = !DIFile(filename: "./include/__stddef_size_t.h", directory: "", checksumkind: CSK_MD5, checksum: "2c44e821a2b1951cde2eb0fb2e656867")
!467 = !DILocalVariable(name: "out", arg: 1, scope: !462, file: !2, line: 58, type: !82)
!468 = !DILocation(line: 58, column: 9, scope: !462)
!469 = !DILocalVariable(name: "state", arg: 2, scope: !462, file: !2, line: 59, type: !66)
!470 = !DILocation(line: 59, column: 8, scope: !462)
!471 = !DILocalVariable(name: "flag", arg: 3, scope: !462, file: !2, line: 60, type: !4)
!472 = !DILocation(line: 60, column: 7, scope: !462)
!473 = !DILocalVariable(name: "width", arg: 4, scope: !462, file: !2, line: 61, type: !465)
!474 = !DILocation(line: 61, column: 9, scope: !462)
!475 = !DILocalVariable(name: "precision", arg: 5, scope: !462, file: !2, line: 62, type: !465)
!476 = !DILocation(line: 62, column: 9, scope: !462)
!477 = !DILocalVariable(name: "sign", arg: 6, scope: !462, file: !2, line: 63, type: !25)
!478 = !DILocation(line: 63, column: 6, scope: !462)
!479 = !DILocalVariable(name: "val", arg: 7, scope: !462, file: !2, line: 64, type: !103)
!480 = !DILocation(line: 64, column: 12, scope: !462)
!481 = !DILocalVariable(name: "base", arg: 8, scope: !462, file: !2, line: 65, type: !25)
!482 = !DILocation(line: 65, column: 6, scope: !462)
!483 = !DILocalVariable(name: "uppercasedigits", arg: 9, scope: !462, file: !2, line: 66, type: !25)
!484 = !DILocation(line: 66, column: 6, scope: !462)
!485 = !DILocalVariable(name: "extra", scope: !462, file: !2, line: 69, type: !4)
!486 = !DILocation(line: 69, column: 7, scope: !462)
!487 = !DILocalVariable(name: "buf", scope: !462, file: !2, line: 70, type: !488)
!488 = !DICompositeType(tag: DW_TAG_array_type, baseType: !4, size: 520, elements: !489)
!489 = !{!490}
!490 = !DISubrange(count: 65)
!491 = !DILocation(line: 70, column: 7, scope: !462)
!492 = !DILocalVariable(name: "i", scope: !462, file: !2, line: 71, type: !465)
!493 = !DILocation(line: 71, column: 9, scope: !462)
!494 = !DILocation(line: 73, column: 9, scope: !462)
!495 = !DILocation(line: 76, column: 6, scope: !496)
!496 = distinct !DILexicalBlock(scope: !462, file: !2, line: 76, column: 6)
!497 = !DILocation(line: 76, column: 6, scope: !462)
!498 = !DILocation(line: 77, column: 7, scope: !499)
!499 = distinct !DILexicalBlock(scope: !500, file: !2, line: 77, column: 7)
!500 = distinct !DILexicalBlock(scope: !496, file: !2, line: 76, column: 12)
!501 = !DILocation(line: 77, column: 11, scope: !499)
!502 = !DILocation(line: 77, column: 7, scope: !500)
!503 = !DILocation(line: 78, column: 10, scope: !504)
!504 = distinct !DILexicalBlock(scope: !499, file: !2, line: 77, column: 16)
!505 = !DILocation(line: 79, column: 11, scope: !504)
!506 = !DILocation(line: 79, column: 10, scope: !504)
!507 = !DILocation(line: 79, column: 8, scope: !504)
!508 = !DILocation(line: 80, column: 8, scope: !509)
!509 = distinct !DILexicalBlock(scope: !504, file: !2, line: 80, column: 8)
!510 = !DILocation(line: 80, column: 14, scope: !509)
!511 = !DILocation(line: 80, column: 8, scope: !504)
!512 = !DILocation(line: 81, column: 10, scope: !513)
!513 = distinct !DILexicalBlock(scope: !509, file: !2, line: 80, column: 19)
!514 = !DILocation(line: 82, column: 4, scope: !513)
!515 = !DILocation(line: 83, column: 3, scope: !504)
!516 = !DILocation(line: 83, column: 14, scope: !517)
!517 = distinct !DILexicalBlock(scope: !499, file: !2, line: 83, column: 14)
!518 = !DILocation(line: 83, column: 19, scope: !517)
!519 = !DILocation(line: 83, column: 14, scope: !499)
!520 = !DILocation(line: 84, column: 10, scope: !521)
!521 = distinct !DILexicalBlock(scope: !517, file: !2, line: 83, column: 27)
!522 = !DILocation(line: 85, column: 8, scope: !523)
!523 = distinct !DILexicalBlock(scope: !521, file: !2, line: 85, column: 8)
!524 = !DILocation(line: 85, column: 14, scope: !523)
!525 = !DILocation(line: 85, column: 8, scope: !521)
!526 = !DILocation(line: 86, column: 10, scope: !527)
!527 = distinct !DILexicalBlock(scope: !523, file: !2, line: 85, column: 19)
!528 = !DILocation(line: 87, column: 4, scope: !527)
!529 = !DILocation(line: 88, column: 3, scope: !521)
!530 = !DILocation(line: 88, column: 14, scope: !531)
!531 = distinct !DILexicalBlock(scope: !517, file: !2, line: 88, column: 14)
!532 = !DILocation(line: 88, column: 19, scope: !531)
!533 = !DILocation(line: 88, column: 14, scope: !517)
!534 = !DILocation(line: 89, column: 10, scope: !535)
!535 = distinct !DILexicalBlock(scope: !531, file: !2, line: 88, column: 27)
!536 = !DILocation(line: 90, column: 8, scope: !537)
!537 = distinct !DILexicalBlock(scope: !535, file: !2, line: 90, column: 8)
!538 = !DILocation(line: 90, column: 14, scope: !537)
!539 = !DILocation(line: 90, column: 8, scope: !535)
!540 = !DILocation(line: 91, column: 10, scope: !541)
!541 = distinct !DILexicalBlock(scope: !537, file: !2, line: 90, column: 19)
!542 = !DILocation(line: 92, column: 4, scope: !541)
!543 = !DILocation(line: 93, column: 3, scope: !535)
!544 = !DILocation(line: 94, column: 10, scope: !545)
!545 = distinct !DILexicalBlock(scope: !531, file: !2, line: 93, column: 10)
!546 = !DILocation(line: 96, column: 2, scope: !500)
!547 = !DILocation(line: 97, column: 9, scope: !548)
!548 = distinct !DILexicalBlock(scope: !496, file: !2, line: 96, column: 9)
!549 = !DILocation(line: 101, column: 6, scope: !550)
!550 = distinct !DILexicalBlock(scope: !462, file: !2, line: 101, column: 6)
!551 = !DILocation(line: 101, column: 10, scope: !550)
!552 = !DILocation(line: 101, column: 6, scope: !462)
!553 = !DILocation(line: 102, column: 10, scope: !554)
!554 = distinct !DILexicalBlock(scope: !550, file: !2, line: 101, column: 16)
!555 = !DILocation(line: 102, column: 3, scope: !554)
!556 = !DILocation(line: 103, column: 2, scope: !554)
!557 = !DILocation(line: 104, column: 17, scope: !558)
!558 = distinct !DILexicalBlock(scope: !550, file: !2, line: 103, column: 9)
!559 = !DILocation(line: 104, column: 43, scope: !558)
!560 = !DILocation(line: 104, column: 63, scope: !558)
!561 = !DILocation(line: 104, column: 69, scope: !558)
!562 = !DILocation(line: 104, column: 3, scope: !558)
!563 = !DILocation(line: 108, column: 6, scope: !564)
!564 = distinct !DILexicalBlock(scope: !462, file: !2, line: 108, column: 6)
!565 = !DILocation(line: 108, column: 25, scope: !564)
!566 = !DILocation(line: 108, column: 18, scope: !564)
!567 = !DILocation(line: 108, column: 16, scope: !564)
!568 = !DILocation(line: 108, column: 6, scope: !462)
!569 = !DILocation(line: 109, column: 22, scope: !570)
!570 = distinct !DILexicalBlock(scope: !564, file: !2, line: 108, column: 31)
!571 = !DILocation(line: 109, column: 15, scope: !570)
!572 = !DILocation(line: 109, column: 13, scope: !570)
!573 = !DILocation(line: 110, column: 2, scope: !570)
!574 = !DILocation(line: 111, column: 6, scope: !575)
!575 = distinct !DILexicalBlock(scope: !462, file: !2, line: 111, column: 6)
!576 = !DILocation(line: 111, column: 14, scope: !575)
!577 = !DILocation(line: 111, column: 12, scope: !575)
!578 = !DILocation(line: 111, column: 6, scope: !462)
!579 = !DILocation(line: 112, column: 11, scope: !580)
!580 = distinct !DILexicalBlock(scope: !575, file: !2, line: 111, column: 25)
!581 = !DILocation(line: 112, column: 9, scope: !580)
!582 = !DILocation(line: 113, column: 2, scope: !580)
!583 = !DILocation(line: 115, column: 6, scope: !584)
!584 = distinct !DILexicalBlock(scope: !462, file: !2, line: 115, column: 6)
!585 = !DILocation(line: 115, column: 11, scope: !584)
!586 = !DILocation(line: 115, column: 6, scope: !462)
!587 = !DILocation(line: 116, column: 7, scope: !588)
!588 = distinct !DILexicalBlock(scope: !589, file: !2, line: 116, column: 7)
!589 = distinct !DILexicalBlock(scope: !584, file: !2, line: 115, column: 19)
!590 = !DILocation(line: 116, column: 12, scope: !588)
!591 = !DILocation(line: 116, column: 7, scope: !589)
!592 = !DILocation(line: 118, column: 11, scope: !593)
!593 = distinct !DILexicalBlock(scope: !594, file: !2, line: 118, column: 4)
!594 = distinct !DILexicalBlock(scope: !588, file: !2, line: 116, column: 20)
!595 = !DILocation(line: 118, column: 9, scope: !593)
!596 = !DILocation(line: 118, column: 16, scope: !597)
!597 = distinct !DILexicalBlock(scope: !593, file: !2, line: 118, column: 4)
!598 = !DILocation(line: 118, column: 20, scope: !597)
!599 = !DILocation(line: 118, column: 28, scope: !597)
!600 = !DILocation(line: 118, column: 26, scope: !597)
!601 = !DILocation(line: 118, column: 18, scope: !597)
!602 = !DILocation(line: 118, column: 4, scope: !593)
!603 = !DILocation(line: 119, column: 14, scope: !604)
!604 = distinct !DILexicalBlock(scope: !597, file: !2, line: 118, column: 44)
!605 = !DILocation(line: 119, column: 19, scope: !604)
!606 = !DILocation(line: 119, column: 5, scope: !604)
!607 = !DILocation(line: 120, column: 4, scope: !604)
!608 = !DILocation(line: 118, column: 40, scope: !597)
!609 = !DILocation(line: 118, column: 4, scope: !597)
!610 = distinct !{!610, !602, !611, !169}
!611 = !DILocation(line: 120, column: 4, scope: !593)
!612 = !DILocation(line: 121, column: 8, scope: !613)
!613 = distinct !DILexicalBlock(scope: !594, file: !2, line: 121, column: 8)
!614 = !DILocation(line: 121, column: 8, scope: !594)
!615 = !DILocation(line: 123, column: 14, scope: !616)
!616 = distinct !DILexicalBlock(scope: !613, file: !2, line: 121, column: 15)
!617 = !DILocation(line: 123, column: 19, scope: !616)
!618 = !DILocation(line: 123, column: 26, scope: !616)
!619 = !DILocation(line: 123, column: 5, scope: !616)
!620 = !DILocation(line: 124, column: 4, scope: !616)
!621 = !DILocation(line: 125, column: 3, scope: !594)
!622 = !DILocation(line: 126, column: 8, scope: !623)
!623 = distinct !DILexicalBlock(scope: !624, file: !2, line: 126, column: 8)
!624 = distinct !DILexicalBlock(scope: !588, file: !2, line: 125, column: 10)
!625 = !DILocation(line: 126, column: 8, scope: !624)
!626 = !DILocation(line: 128, column: 14, scope: !627)
!627 = distinct !DILexicalBlock(scope: !623, file: !2, line: 126, column: 15)
!628 = !DILocation(line: 128, column: 19, scope: !627)
!629 = !DILocation(line: 128, column: 26, scope: !627)
!630 = !DILocation(line: 128, column: 5, scope: !627)
!631 = !DILocation(line: 129, column: 4, scope: !627)
!632 = !DILocation(line: 131, column: 11, scope: !633)
!633 = distinct !DILexicalBlock(scope: !624, file: !2, line: 131, column: 4)
!634 = !DILocation(line: 131, column: 9, scope: !633)
!635 = !DILocation(line: 131, column: 16, scope: !636)
!636 = distinct !DILexicalBlock(scope: !633, file: !2, line: 131, column: 4)
!637 = !DILocation(line: 131, column: 20, scope: !636)
!638 = !DILocation(line: 131, column: 28, scope: !636)
!639 = !DILocation(line: 131, column: 26, scope: !636)
!640 = !DILocation(line: 131, column: 18, scope: !636)
!641 = !DILocation(line: 131, column: 4, scope: !633)
!642 = !DILocation(line: 132, column: 14, scope: !643)
!643 = distinct !DILexicalBlock(scope: !636, file: !2, line: 131, column: 44)
!644 = !DILocation(line: 132, column: 19, scope: !643)
!645 = !DILocation(line: 132, column: 5, scope: !643)
!646 = !DILocation(line: 133, column: 4, scope: !643)
!647 = !DILocation(line: 131, column: 40, scope: !636)
!648 = !DILocation(line: 131, column: 4, scope: !636)
!649 = distinct !{!649, !641, !650, !169}
!650 = !DILocation(line: 133, column: 4, scope: !633)
!651 = !DILocation(line: 135, column: 2, scope: !589)
!652 = !DILocation(line: 137, column: 9, scope: !653)
!653 = distinct !DILexicalBlock(scope: !462, file: !2, line: 137, column: 2)
!654 = !DILocation(line: 137, column: 7, scope: !653)
!655 = !DILocation(line: 137, column: 14, scope: !656)
!656 = distinct !DILexicalBlock(scope: !653, file: !2, line: 137, column: 2)
!657 = !DILocation(line: 137, column: 18, scope: !656)
!658 = !DILocation(line: 137, column: 37, scope: !656)
!659 = !DILocation(line: 137, column: 30, scope: !656)
!660 = !DILocation(line: 137, column: 28, scope: !656)
!661 = !DILocation(line: 137, column: 16, scope: !656)
!662 = !DILocation(line: 137, column: 2, scope: !653)
!663 = !DILocation(line: 138, column: 7, scope: !664)
!664 = distinct !DILexicalBlock(scope: !665, file: !2, line: 138, column: 7)
!665 = distinct !DILexicalBlock(scope: !656, file: !2, line: 137, column: 48)
!666 = !DILocation(line: 138, column: 12, scope: !664)
!667 = !DILocation(line: 138, column: 7, scope: !665)
!668 = !DILocation(line: 139, column: 13, scope: !669)
!669 = distinct !DILexicalBlock(scope: !664, file: !2, line: 138, column: 20)
!670 = !DILocation(line: 139, column: 18, scope: !669)
!671 = !DILocation(line: 139, column: 4, scope: !669)
!672 = !DILocation(line: 140, column: 3, scope: !669)
!673 = !DILocation(line: 141, column: 13, scope: !674)
!674 = distinct !DILexicalBlock(scope: !664, file: !2, line: 140, column: 10)
!675 = !DILocation(line: 141, column: 18, scope: !674)
!676 = !DILocation(line: 141, column: 4, scope: !674)
!677 = !DILocation(line: 143, column: 2, scope: !665)
!678 = !DILocation(line: 137, column: 44, scope: !656)
!679 = !DILocation(line: 137, column: 2, scope: !656)
!680 = distinct !{!680, !662, !681, !169}
!681 = !DILocation(line: 143, column: 2, scope: !653)
!682 = !DILocation(line: 145, column: 9, scope: !683)
!683 = distinct !DILexicalBlock(scope: !462, file: !2, line: 145, column: 2)
!684 = !DILocation(line: 145, column: 7, scope: !683)
!685 = !DILocation(line: 145, column: 14, scope: !686)
!686 = distinct !DILexicalBlock(scope: !683, file: !2, line: 145, column: 2)
!687 = !DILocation(line: 145, column: 25, scope: !686)
!688 = !DILocation(line: 145, column: 18, scope: !686)
!689 = !DILocation(line: 145, column: 16, scope: !686)
!690 = !DILocation(line: 145, column: 2, scope: !683)
!691 = !DILocation(line: 146, column: 12, scope: !692)
!692 = distinct !DILexicalBlock(scope: !686, file: !2, line: 145, column: 36)
!693 = !DILocation(line: 146, column: 17, scope: !692)
!694 = !DILocation(line: 146, column: 28, scope: !692)
!695 = !DILocation(line: 146, column: 24, scope: !692)
!696 = !DILocation(line: 146, column: 3, scope: !692)
!697 = !DILocation(line: 147, column: 2, scope: !692)
!698 = !DILocation(line: 145, column: 32, scope: !686)
!699 = !DILocation(line: 145, column: 2, scope: !686)
!700 = distinct !{!700, !690, !701, !169}
!701 = !DILocation(line: 147, column: 2, scope: !683)
!702 = !DILocation(line: 148, column: 6, scope: !703)
!703 = distinct !DILexicalBlock(scope: !462, file: !2, line: 148, column: 6)
!704 = !DILocation(line: 148, column: 11, scope: !703)
!705 = !DILocation(line: 148, column: 6, scope: !462)
!706 = !DILocation(line: 150, column: 10, scope: !707)
!707 = distinct !DILexicalBlock(scope: !708, file: !2, line: 150, column: 3)
!708 = distinct !DILexicalBlock(scope: !703, file: !2, line: 148, column: 19)
!709 = !DILocation(line: 150, column: 8, scope: !707)
!710 = !DILocation(line: 150, column: 15, scope: !711)
!711 = distinct !DILexicalBlock(scope: !707, file: !2, line: 150, column: 3)
!712 = !DILocation(line: 150, column: 19, scope: !711)
!713 = !DILocation(line: 150, column: 34, scope: !711)
!714 = !DILocation(line: 150, column: 27, scope: !711)
!715 = !DILocation(line: 150, column: 25, scope: !711)
!716 = !DILocation(line: 150, column: 17, scope: !711)
!717 = !DILocation(line: 150, column: 3, scope: !707)
!718 = !DILocation(line: 151, column: 13, scope: !719)
!719 = distinct !DILexicalBlock(scope: !711, file: !2, line: 150, column: 45)
!720 = !DILocation(line: 151, column: 18, scope: !719)
!721 = !DILocation(line: 151, column: 4, scope: !719)
!722 = !DILocation(line: 152, column: 3, scope: !719)
!723 = !DILocation(line: 150, column: 41, scope: !711)
!724 = !DILocation(line: 150, column: 3, scope: !711)
!725 = distinct !{!725, !717, !726, !169}
!726 = !DILocation(line: 152, column: 3, scope: !707)
!727 = !DILocation(line: 153, column: 2, scope: !708)
!728 = !DILocation(line: 154, column: 1, scope: !462)
!729 = distinct !DISubprogram(name: "print_formated_string", scope: !2, file: !2, line: 157, type: !730, scopeLine: 158, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!730 = !DISubroutineType(types: !731)
!731 = !{null, !82, !66, !4, !25, !51}
!732 = !DILocalVariable(name: "out", arg: 1, scope: !729, file: !2, line: 157, type: !82)
!733 = !DILocation(line: 157, column: 30, scope: !729)
!734 = !DILocalVariable(name: "state", arg: 2, scope: !729, file: !2, line: 157, type: !66)
!735 = !DILocation(line: 157, column: 63, scope: !729)
!736 = !DILocalVariable(name: "flag", arg: 3, scope: !729, file: !2, line: 157, type: !4)
!737 = !DILocation(line: 157, column: 75, scope: !729)
!738 = !DILocalVariable(name: "width", arg: 4, scope: !729, file: !2, line: 157, type: !25)
!739 = !DILocation(line: 157, column: 85, scope: !729)
!740 = !DILocalVariable(name: "p", arg: 5, scope: !729, file: !2, line: 157, type: !51)
!741 = !DILocation(line: 157, column: 104, scope: !729)
!742 = !DILocalVariable(name: "pad", scope: !729, file: !2, line: 159, type: !25)
!743 = !DILocation(line: 159, column: 6, scope: !729)
!744 = !DILocation(line: 159, column: 12, scope: !729)
!745 = !DILocation(line: 159, column: 27, scope: !729)
!746 = !DILocation(line: 159, column: 20, scope: !729)
!747 = !DILocation(line: 159, column: 18, scope: !729)
!748 = !DILocation(line: 160, column: 6, scope: !749)
!749 = distinct !DILexicalBlock(scope: !729, file: !2, line: 160, column: 6)
!750 = !DILocation(line: 160, column: 10, scope: !749)
!751 = !DILocation(line: 160, column: 6, scope: !729)
!752 = !DILocation(line: 161, column: 7, scope: !753)
!753 = distinct !DILexicalBlock(scope: !749, file: !2, line: 160, column: 15)
!754 = !DILocation(line: 162, column: 2, scope: !753)
!755 = !DILocation(line: 164, column: 6, scope: !756)
!756 = distinct !DILexicalBlock(scope: !729, file: !2, line: 164, column: 6)
!757 = !DILocation(line: 164, column: 11, scope: !756)
!758 = !DILocation(line: 164, column: 18, scope: !756)
!759 = !DILocation(line: 164, column: 21, scope: !756)
!760 = !DILocation(line: 164, column: 26, scope: !756)
!761 = !DILocation(line: 164, column: 6, scope: !729)
!762 = !DILocalVariable(name: "i", scope: !763, file: !2, line: 165, type: !25)
!763 = distinct !DILexicalBlock(scope: !764, file: !2, line: 165, column: 3)
!764 = distinct !DILexicalBlock(scope: !756, file: !2, line: 164, column: 35)
!765 = !DILocation(line: 165, column: 12, scope: !763)
!766 = !DILocation(line: 165, column: 8, scope: !763)
!767 = !DILocation(line: 165, column: 19, scope: !768)
!768 = distinct !DILexicalBlock(scope: !763, file: !2, line: 165, column: 3)
!769 = !DILocation(line: 165, column: 23, scope: !768)
!770 = !DILocation(line: 165, column: 21, scope: !768)
!771 = !DILocation(line: 165, column: 3, scope: !763)
!772 = !DILocation(line: 166, column: 13, scope: !773)
!773 = distinct !DILexicalBlock(scope: !768, file: !2, line: 165, column: 33)
!774 = !DILocation(line: 166, column: 18, scope: !773)
!775 = !DILocation(line: 166, column: 4, scope: !773)
!776 = !DILocation(line: 167, column: 3, scope: !773)
!777 = !DILocation(line: 165, column: 29, scope: !768)
!778 = !DILocation(line: 165, column: 3, scope: !768)
!779 = distinct !{!779, !771, !780, !169}
!780 = !DILocation(line: 167, column: 3, scope: !763)
!781 = !DILocation(line: 168, column: 2, scope: !764)
!782 = !DILocation(line: 170, column: 2, scope: !729)
!783 = !DILocation(line: 170, column: 11, scope: !784)
!784 = distinct !DILexicalBlock(scope: !785, file: !2, line: 170, column: 2)
!785 = distinct !DILexicalBlock(scope: !729, file: !2, line: 170, column: 2)
!786 = !DILocation(line: 170, column: 10, scope: !784)
!787 = !DILocation(line: 170, column: 13, scope: !784)
!788 = !DILocation(line: 170, column: 2, scope: !785)
!789 = !DILocation(line: 171, column: 12, scope: !790)
!790 = distinct !DILexicalBlock(scope: !784, file: !2, line: 170, column: 27)
!791 = !DILocation(line: 171, column: 17, scope: !790)
!792 = !DILocation(line: 171, column: 25, scope: !790)
!793 = !DILocation(line: 171, column: 24, scope: !790)
!794 = !DILocation(line: 171, column: 3, scope: !790)
!795 = !DILocation(line: 172, column: 2, scope: !790)
!796 = !DILocation(line: 170, column: 23, scope: !784)
!797 = !DILocation(line: 170, column: 2, scope: !784)
!798 = distinct !{!798, !788, !799, !169}
!799 = !DILocation(line: 172, column: 2, scope: !785)
!800 = !DILocation(line: 174, column: 6, scope: !801)
!801 = distinct !DILexicalBlock(scope: !729, file: !2, line: 174, column: 6)
!802 = !DILocation(line: 174, column: 11, scope: !801)
!803 = !DILocation(line: 174, column: 6, scope: !729)
!804 = !DILocalVariable(name: "i", scope: !805, file: !2, line: 175, type: !25)
!805 = distinct !DILexicalBlock(scope: !806, file: !2, line: 175, column: 3)
!806 = distinct !DILexicalBlock(scope: !801, file: !2, line: 174, column: 19)
!807 = !DILocation(line: 175, column: 12, scope: !805)
!808 = !DILocation(line: 175, column: 8, scope: !805)
!809 = !DILocation(line: 175, column: 19, scope: !810)
!810 = distinct !DILexicalBlock(scope: !805, file: !2, line: 175, column: 3)
!811 = !DILocation(line: 175, column: 23, scope: !810)
!812 = !DILocation(line: 175, column: 21, scope: !810)
!813 = !DILocation(line: 175, column: 3, scope: !805)
!814 = !DILocation(line: 176, column: 13, scope: !815)
!815 = distinct !DILexicalBlock(scope: !810, file: !2, line: 175, column: 33)
!816 = !DILocation(line: 176, column: 18, scope: !815)
!817 = !DILocation(line: 176, column: 4, scope: !815)
!818 = !DILocation(line: 177, column: 3, scope: !815)
!819 = !DILocation(line: 175, column: 29, scope: !810)
!820 = !DILocation(line: 175, column: 3, scope: !810)
!821 = distinct !{!821, !813, !822, !169}
!822 = !DILocation(line: 177, column: 3, scope: !805)
!823 = !DILocation(line: 178, column: 2, scope: !806)
!824 = !DILocation(line: 179, column: 1, scope: !729)
!825 = distinct !DISubprogram(name: "strcpy", scope: !2, file: !2, line: 23, type: !826, scopeLine: 23, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!826 = !DISubroutineType(types: !827)
!827 = !{!22, !828, !829}
!828 = !DIDerivedType(tag: DW_TAG_restrict_type, baseType: !22)
!829 = !DIDerivedType(tag: DW_TAG_restrict_type, baseType: !51)
!830 = !DILocalVariable(name: "dst", arg: 1, scope: !825, file: !2, line: 23, type: !828)
!831 = !DILocation(line: 23, column: 36, scope: !825)
!832 = !DILocalVariable(name: "src", arg: 2, scope: !825, file: !2, line: 23, type: !829)
!833 = !DILocation(line: 23, column: 62, scope: !825)
!834 = !DILocalVariable(name: "ret", scope: !825, file: !2, line: 24, type: !22)
!835 = !DILocation(line: 24, column: 8, scope: !825)
!836 = !DILocation(line: 24, column: 14, scope: !825)
!837 = !DILocation(line: 26, column: 2, scope: !825)
!838 = !DILocation(line: 27, column: 11, scope: !839)
!839 = distinct !DILexicalBlock(scope: !825, file: !2, line: 26, column: 5)
!840 = !DILocation(line: 27, column: 10, scope: !839)
!841 = !DILocation(line: 27, column: 4, scope: !839)
!842 = !DILocation(line: 27, column: 8, scope: !839)
!843 = !DILocation(line: 28, column: 6, scope: !839)
!844 = !DILocation(line: 29, column: 6, scope: !839)
!845 = !DILocation(line: 31, column: 2, scope: !839)
!846 = !DILocation(line: 31, column: 12, scope: !825)
!847 = !DILocation(line: 31, column: 11, scope: !825)
!848 = !DILocation(line: 31, column: 16, scope: !825)
!849 = distinct !{!849, !837, !850, !169}
!850 = !DILocation(line: 31, column: 23, scope: !825)
!851 = !DILocation(line: 33, column: 9, scope: !825)
!852 = !DILocation(line: 33, column: 2, scope: !825)
!853 = !DILocalVariable(name: "buf", arg: 1, scope: !19, file: !2, line: 36, type: !22)
!854 = !DILocation(line: 36, column: 34, scope: !19)
!855 = !DILocalVariable(name: "val", arg: 2, scope: !19, file: !2, line: 36, type: !23)
!856 = !DILocation(line: 36, column: 58, scope: !19)
!857 = !DILocalVariable(name: "base", arg: 3, scope: !19, file: !2, line: 36, type: !24)
!858 = !DILocation(line: 36, column: 76, scope: !19)
!859 = !DILocalVariable(name: "uppercasedigits", arg: 4, scope: !19, file: !2, line: 36, type: !25)
!860 = !DILocation(line: 36, column: 86, scope: !19)
!861 = !DILocation(line: 40, column: 6, scope: !862)
!862 = distinct !DILexicalBlock(scope: !19, file: !2, line: 40, column: 6)
!863 = !DILocation(line: 40, column: 10, scope: !862)
!864 = !DILocation(line: 40, column: 6, scope: !19)
!865 = !DILocation(line: 41, column: 23, scope: !866)
!866 = distinct !DILexicalBlock(scope: !862, file: !2, line: 40, column: 16)
!867 = !DILocation(line: 41, column: 28, scope: !866)
!868 = !DILocation(line: 41, column: 34, scope: !866)
!869 = !DILocation(line: 41, column: 32, scope: !866)
!870 = !DILocation(line: 41, column: 40, scope: !866)
!871 = !DILocation(line: 41, column: 46, scope: !866)
!872 = !DILocation(line: 41, column: 9, scope: !866)
!873 = !DILocation(line: 41, column: 7, scope: !866)
!874 = !DILocation(line: 42, column: 7, scope: !875)
!875 = distinct !DILexicalBlock(scope: !866, file: !2, line: 42, column: 7)
!876 = !DILocation(line: 42, column: 7, scope: !866)
!877 = !DILocation(line: 43, column: 25, scope: !878)
!878 = distinct !DILexicalBlock(scope: !875, file: !2, line: 42, column: 24)
!879 = !DILocation(line: 43, column: 31, scope: !878)
!880 = !DILocation(line: 43, column: 29, scope: !878)
!881 = !DILocation(line: 43, column: 13, scope: !878)
!882 = !DILocation(line: 43, column: 8, scope: !878)
!883 = !DILocation(line: 43, column: 11, scope: !878)
!884 = !DILocation(line: 44, column: 3, scope: !878)
!885 = !DILocation(line: 45, column: 19, scope: !886)
!886 = distinct !DILexicalBlock(scope: !875, file: !2, line: 44, column: 10)
!887 = !DILocation(line: 45, column: 25, scope: !886)
!888 = !DILocation(line: 45, column: 23, scope: !886)
!889 = !DILocation(line: 45, column: 13, scope: !886)
!890 = !DILocation(line: 45, column: 8, scope: !886)
!891 = !DILocation(line: 45, column: 11, scope: !886)
!892 = !DILocation(line: 47, column: 2, scope: !866)
!893 = !DILocation(line: 48, column: 3, scope: !19)
!894 = !DILocation(line: 48, column: 7, scope: !19)
!895 = !DILocation(line: 50, column: 9, scope: !19)
!896 = !DILocation(line: 50, column: 2, scope: !19)
!897 = distinct !DISubprogram(name: "strlen", scope: !2, file: !2, line: 11, type: !898, scopeLine: 11, flags: DIFlagPrototyped, spFlags: DISPFlagLocalToUnit | DISPFlagDefinition, unit: !26, retainedNodes: !39)
!898 = !DISubroutineType(types: !899)
!899 = !{!465, !51}
!900 = !DILocalVariable(name: "s", arg: 1, scope: !897, file: !2, line: 11, type: !51)
!901 = !DILocation(line: 11, column: 34, scope: !897)
!902 = !DILocalVariable(name: "len", scope: !897, file: !2, line: 12, type: !465)
!903 = !DILocation(line: 12, column: 9, scope: !897)
!904 = !DILocation(line: 14, column: 6, scope: !897)
!905 = !DILocation(line: 15, column: 2, scope: !897)
!906 = !DILocation(line: 15, column: 10, scope: !897)
!907 = !DILocation(line: 15, column: 9, scope: !897)
!908 = !DILocation(line: 15, column: 12, scope: !897)
!909 = !DILocation(line: 16, column: 4, scope: !910)
!910 = distinct !DILexicalBlock(scope: !897, file: !2, line: 15, column: 21)
!911 = !DILocation(line: 17, column: 6, scope: !910)
!912 = distinct !{!912, !905, !913, !169}
!913 = !DILocation(line: 18, column: 2, scope: !897)
!914 = !DILocation(line: 20, column: 9, scope: !897)
!915 = !DILocation(line: 20, column: 2, scope: !897)
